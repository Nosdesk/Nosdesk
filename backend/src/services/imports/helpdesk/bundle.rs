//! The bundle: a source-neutral copy of another helpdesk's data, the contract
//! between a connector (which reads Zendesk, Freshdesk, ...) and the loader
//! (which writes Nosdesk). Connectors never write to Nosdesk; the loader never
//! talks to a source. A new source is a connector that fills a bundle.
//!
//! On disk a bundle is a directory:
//!
//! ```text
//! manifest.json   Manifest: source, scope, counts, notes
//! state.json      FetchState: how far a connector got, so a fetch resumes
//! people.jsonl    one Person per line
//! organizations.jsonl  one Organization per line (absent in older bundles)
//! tickets.jsonl   one Ticket per line, its conversation embedded
//! files/<id>      attachment bytes, named by the attachment's source id
//! ```
//!
//! A ticket carries its comments, and a comment its attachments, so the loader
//! takes tickets in batches without joining files, and a batch is
//! self-contained. (The 1.2 design kept comments in a file of their own; one
//! line per ticket is simpler to batch and resume, and the format is ours.)

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Bumped when a field changes meaning. The loader refuses a bundle it
/// doesn't know rather than misreading it.
pub const FORMAT_VERSION: u32 = 1;

pub const MANIFEST: &str = "manifest.json";
pub const STATE: &str = "state.json";
pub const PEOPLE: &str = "people.jsonl";
pub const ORGANIZATIONS: &str = "organizations.jsonl";
pub const TICKETS: &str = "tickets.jsonl";
pub const FILES: &str = "files";
pub const LOCK: &str = ".lock";

/// What a bundle's people records carry, recorded in the manifest as
/// `person_detail`. 2: `deleted` is apart from `suspended`, and
/// `limited_staff`, `custom_role`, `phone` and `organization_id` are read. A
/// bundle without the marker predates them: its people read as not deleted
/// and not limited staff whatever they were at the source.
pub const PERSON_DETAIL: u32 = 2;

/// The bundle's lock, held until dropped (closing the file releases it).
pub struct BundleLock {
    _file: File,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub format_version: u32,
    /// `zendesk`, `freshdesk`, ... The id map's `source`.
    pub source: String,
    /// The source instance, e.g. the Zendesk subdomain. The id map's
    /// `source_scope`, so two accounts imported into one workspace never
    /// share ids.
    pub source_scope: String,
    pub extracted_at: DateTime<Utc>,
    /// Records written, by kind: `people`, `tickets`, `comments`,
    /// `attachments`, `attachments_missing`.
    #[serde(default)]
    pub counts: BTreeMap<String, u64>,
    /// What the connector couldn't carry, in words, for the report
    /// ("custom field 'Region' kept as a note", "3 attachments off-host").
    #[serde(default)]
    pub notes: Vec<String>,
    /// Where people.jsonl came from, which says what it means when a
    /// ticket names someone the bundle doesn't hold. Added without a
    /// format bump (the field is new, no field changed meaning): a manifest
    /// written before it reads as None, unknown. Nothing then says the
    /// source was asked for everyone, so the loader treats an absent person
    /// as it does one an export lacked, and refuses, labelled "not in the
    /// bundle".
    #[serde(default)]
    pub people_source: Option<PeopleSource>,
    /// [`PERSON_DETAIL`] when the people records carry it; 0 for a bundle
    /// written before.
    #[serde(default)]
    pub person_detail: u32,
    /// What the bundle was read from, so a rerun given other inputs is
    /// refused rather than silently reusing this copy. None for a bundle
    /// written before this was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<InputSet>,
    /// What asking the source's API for what an export lacked came to.
    /// None when no fill ran (no credential, the fill was turned off, or
    /// the bundle came from the API itself).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<Fill>,
}

/// The files and access a bundle was read from.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct InputSet {
    /// Each export zip, in the order given. Empty for an API fetch.
    #[serde(default)]
    pub zips: Vec<InputFile>,
    /// A credential was given.
    #[serde(default)]
    pub credential: bool,
    /// The API filled what the exports lacked (a credential was given and
    /// the fill wasn't turned off).
    #[serde(default)]
    pub api_fill: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InputFile {
    pub path: String,
    pub size: u64,
    /// Lower-case hex.
    pub sha256: String,
}

impl InputSet {
    /// The set for these zips, each hashed (read once, streamed).
    pub fn of(zips: &[PathBuf], credential: bool, api_fill: bool) -> io::Result<Self> {
        use sha2::{Digest, Sha256};
        let mut files = Vec::with_capacity(zips.len());
        for path in zips {
            let mut f = File::open(path)?;
            let mut hash = Sha256::new();
            let size = io::copy(&mut f, &mut hash)?;
            files.push(InputFile {
                path: path.display().to_string(),
                size,
                sha256: hex::encode(hash.finalize()),
            });
        }
        Ok(InputSet {
            zips: files,
            credential,
            // A fill is what an export lacks: an API fetch has no fill.
            api_fill: api_fill && credential && !zips.is_empty(),
        })
    }

    /// Whether `other` reads the same data: the same zips by content (a
    /// moved file is the same file), and the same access.
    pub fn same_as(&self, other: &InputSet) -> bool {
        let key = |s: &InputSet| {
            let mut z: Vec<(u64, String)> =
                s.zips.iter().map(|f| (f.size, f.sha256.clone())).collect();
            z.sort();
            z
        };
        key(self) == key(other)
            && self.credential == other.credential
            && self.api_fill == other.api_fill
    }

    /// The zips' file names, for the plan ("tickets.zip, users.zip").
    pub fn names(&self) -> Vec<String> {
        self.zips
            .iter()
            .map(|f| {
                Path::new(&f.path)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| f.path.clone())
            })
            .collect()
    }
}

/// What the API fill fetched, and what it was asked for and didn't return.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Fill {
    /// People the tickets name that the exports lacked, asked for by id.
    #[serde(default)]
    pub people_asked: u64,
    /// Of those, the ones the source returned (deleted ones included).
    #[serde(default)]
    pub people_returned: u64,
    /// Ids asked for in a request that succeeded and not returned: gone at
    /// the source. Ids a failed request asked for are not here; they stay
    /// "not in the export".
    #[serde(default)]
    pub gone: Vec<String>,
    #[serde(default)]
    pub organizations: u64,
    /// Tickets the export sent without their conversation (over 1 MB)
    /// whose comments the fill fetched.
    #[serde(default)]
    pub conversations: u64,
    /// Of those, the ones whose comments couldn't be fetched: each keeps
    /// its description as its first comment, with a line in its note.
    #[serde(default)]
    pub conversations_failed: u64,
    /// Whether the source's answers can say who is gone: the credential is
    /// an admin's, who sees every user. When false, `gone` is empty and
    /// people the fill didn't get back stay "not in the export".
    #[serde(default)]
    pub absence_confirmed: bool,
    /// Requests that failed without stopping the fill, in words, the first
    /// [`FILL_ERRORS_KEPT`] of them. What each asked for is as the exports
    /// left it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<String>,
    /// How many requests failed without stopping the fill, all of them.
    #[serde(default)]
    pub errors_total: u64,
    /// Why the fill stopped, when it did (a refused credential, the
    /// outbound policy, a throttle past the retry budget). What it hadn't
    /// fetched by then is as the exports left it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<String>,
}

/// The manifest count of the people the export zips held themselves, not
/// counting what the API fill added. Absent from an API fetch's manifest.
pub const PEOPLE_IN_EXPORT: &str = "people_in_export";

/// Request failures a fill keeps in words; past this many, a count.
pub const FILL_ERRORS_KEPT: usize = 20;

impl Fill {
    /// Records a request that failed without stopping the fill.
    pub fn error(&mut self, why: String) {
        self.errors_total += 1;
        if self.errors.len() < FILL_ERRORS_KEPT {
            self.errors.push(why);
        }
    }
}

/// Where a bundle's people came from.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PeopleSource {
    /// A data export, which holds whatever users it was given: none at all
    /// for a tickets-only export. Someone absent is not in the export.
    Export,
    /// The source's API, asked for every user it has. Someone absent is
    /// gone at the source (deleted and purged, or merged away).
    Api,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PersonRole {
    /// Raises tickets: a customer, an employee asking IT.
    Requester,
    /// Works tickets.
    Agent,
    /// Works tickets and administers the source.
    Admin,
}

impl PersonRole {
    pub fn is_staff(self) -> bool {
        matches!(self, PersonRole::Agent | PersonRole::Admin)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Person {
    pub source_id: String,
    /// Lower-cased. None for sources that allow people without one (a
    /// Zendesk end-user known only by phone); the loader gives those a
    /// placeholder author.
    pub email: Option<String>,
    pub name: String,
    pub role: PersonRole,
    /// Suspended or deleted at the source. Still imported (their history is
    /// real), never given access.
    #[serde(default = "yes")]
    pub active: bool,
    /// Deleted at the source (often an erasure request): their history keeps
    /// their name and nothing else is stored. Read only from bundles with
    /// [`PERSON_DETAIL`]; before, deleted people read as suspended.
    #[serde(default)]
    pub deleted: bool,
    /// Staff with partial access at the source (a light agent, a chat-only
    /// agent, a contributor, another account's agent): never seated as an
    /// agent unless the operator maps them.
    #[serde(default)]
    pub limited_staff: bool,
    /// An agent on a custom role at the source, listed in the plan for the
    /// operator to check.
    #[serde(default)]
    pub custom_role: bool,
    /// The person's organisation or company at the source, by name. None
    /// when it was deleted there.
    #[serde(default)]
    pub organization: Option<String>,
    /// Their default organization's source id.
    #[serde(default)]
    pub organization_id: Option<String>,
    /// Their primary phone. None for a deleted person or a shared number.
    #[serde(default)]
    pub phone: Option<String>,
    /// Their phone is a shared one (a switchboard), so it isn't carried.
    #[serde(default)]
    pub shared_phone: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// An organization at the source, as much as the plan reports on.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Organization {
    pub source_id: String,
    pub name: String,
    /// Kept on the client the organization becomes, where they bring people
    /// in only once the workspace trusts their address. Never written to
    /// sign-in domains, never used to match an account.
    #[serde(default)]
    pub domain_names: Vec<String>,
    /// Its members saw each other's tickets at the source.
    #[serde(default)]
    pub shared_tickets: bool,
    /// Deleted at the source: nobody's organization.
    #[serde(default)]
    pub deleted: bool,
}

fn yes() -> bool {
    true
}

/// Where a ticket stands, in words every helpdesk has. The loader maps each
/// to a Nosdesk workflow state by category; the source's own status name is
/// kept on the ticket record for the report.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum StatusKind {
    /// Not yet looked at.
    New,
    /// Being worked.
    Open,
    /// Waiting on the requester.
    Pending,
    /// Waiting on someone else (a vendor, another team).
    OnHold,
    /// Answered; may still be reopened.
    Solved,
    /// Finished for good.
    Closed,
}

impl StatusKind {
    pub fn is_finished(self) -> bool {
        matches!(self, StatusKind::Solved | StatusKind::Closed)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PriorityLevel {
    Low,
    Normal,
    High,
    Urgent,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BodyFormat {
    Plain,
    /// HTML as the source rendered a message, mail included: sanitised the
    /// way an inbound email is and kept in its render tier, with the
    /// original beside it. Tables, colours and layout survive.
    Html,
    /// Markdown: read into the document tree and written as the comment
    /// editor's HTML (`docs_markdown::comment_html`).
    Markdown,
    /// HTML a helpdesk's own editor wrote, not mail: read through the
    /// document tree like Markdown, so it lands as a reply written here
    /// would.
    EditorHtml,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Body {
    pub format: BodyFormat,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Attachment {
    pub source_id: String,
    pub file_name: String,
    pub content_type: Option<String>,
    pub size: Option<u64>,
    /// True when the bytes are at `files/<source_id>`. False when the
    /// connector couldn't fetch them; `missing_reason` says why, and the
    /// loader reports it instead of failing the ticket.
    pub stored: bool,
    #[serde(default)]
    pub missing_reason: Option<String>,
    /// Where the connector fetched it from, so a resumed fetch can try a
    /// missing file again. It can carry a token: it stays in the bundle and
    /// never reaches a report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    /// The file is missing for a reason that may pass (a dropped
    /// connection, a short read), so a resumed fetch tries it again.
    #[serde(default)]
    pub retry: bool,
    /// Later runs that tried it again and failed. After
    /// [`MAX_FILE_RETRIES`] it is left missing.
    #[serde(default)]
    pub retries: u32,
}

/// Later runs that try a missing file again before it is left missing.
pub const MAX_FILE_RETRIES: u32 = 3;

impl Attachment {
    /// Missing, with a link, for a reason that may pass, and not given up on.
    pub fn retryable(&self) -> bool {
        !self.stored && self.retry && self.source_url.is_some() && self.retries < MAX_FILE_RETRIES
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Comment {
    pub source_id: String,
    /// The author's `Person::source_id`. None when the source doesn't say.
    pub author: Option<String>,
    /// False for an internal note.
    pub public: bool,
    pub body: Body,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Ticket {
    pub source_id: String,
    /// The number people quote ("#1234"). Kept as the Nosdesk number when
    /// the workspace has room for it.
    pub number: Option<i64>,
    pub subject: String,
    pub status: StatusKind,
    /// The source's own status name, for the report ("hold", "Awaiting
    /// vendor").
    pub status_label: String,
    pub priority: Option<PriorityLevel>,
    /// The source's type or category ("incident", "question").
    #[serde(default)]
    pub ticket_type: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub requester: Option<String>,
    pub assignee: Option<String>,
    /// People copied in or following.
    #[serde(default)]
    pub watchers: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// When it was solved or closed, if the source records it.
    #[serde(default)]
    pub solved_at: Option<DateTime<Utc>>,
    /// The ticket's organization's source id, for the plan's count of
    /// tickets portal sharing by domain would show to colleagues.
    #[serde(default)]
    pub organization_id: Option<String>,
    /// Source fields Nosdesk has no column for, as label → value. Written
    /// to one internal note on the ticket.
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    /// The conversation, oldest first. The first comment is the request.
    pub comments: Vec<Comment>,
}

/// How far a connector got, so an interrupted fetch picks up where it
/// stopped instead of starting over. Each source keeps its own cursor shape.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct FetchState {
    pub people_done: bool,
    /// Where people.jsonl came from, set when it is written, so a run that
    /// finishes a fetch another run started records the source that wrote
    /// the people, not its own. None in a state saved before this was
    /// recorded: the manifest then says unknown.
    #[serde(default)]
    pub people_source: Option<PeopleSource>,
    /// The [`PERSON_DETAIL`] of whoever wrote people.jsonl; 0 in a state
    /// saved before it was recorded.
    #[serde(default)]
    pub person_detail: u32,
    /// The source's cursor for people changed since the people were fetched,
    /// so the people the tickets fetched later name can be fetched too.
    #[serde(default)]
    pub people_cursor: Option<String>,
    /// The source's cursor for the next page of tickets.
    pub ticket_cursor: Option<String>,
    /// Byte length of tickets.jsonl when the cursor was saved. A resumed
    /// fetch truncates back to it, dropping a half-written page.
    pub tickets_len: u64,
    pub tickets_done: bool,
    #[serde(default)]
    pub counts: BTreeMap<String, u64>,
    #[serde(default)]
    pub notes: Vec<String>,
}

/// A bundle directory.
///
/// Every read of its files goes through one bounded reader: a JSONL record
/// longer than [`Bundle::record_bytes`] stops the read before it is held
/// ([`BoundedLines`]), a JSON document (the manifest, the fetch state) is
/// capped the same, and organisations are capped by count and bytes like
/// people. Nothing in a bundle, uploaded or fetched, is read unbounded.
#[derive(Debug, Clone)]
pub struct Bundle {
    root: PathBuf,
    record_bytes: u64,
}

/// A bound a bundle read reached, carried as the `io::Error` the read
/// returns ([`bound_of`] finds it). Its text is for the admin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BundleBound {
    /// A line of a JSONL file longer than the record bound.
    Record { file: String, line: usize, max: u64 },
    /// A JSON document longer than the record bound.
    Document { file: String, max: u64 },
    /// More organisations, or more bytes of them, than an import holds.
    Organizations { max: u64 },
}

impl std::fmt::Display for BundleBound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BundleBound::Record { file, line, max } => write!(
                f,
                "Line {line} of the bundle's {file} is longer than {max} bytes, more than an import here reads."
            ),
            BundleBound::Document { file, max } => write!(
                f,
                "The bundle's {file} is longer than {max} bytes, more than an import here reads."
            ),
            BundleBound::Organizations { max } => write!(
                f,
                "This export has more than {max} people and organisations, more than an import here takes. Contact support to move it."
            ),
        }
    }
}

impl std::error::Error for BundleBound {}

fn bound(b: BundleBound) -> io::Error {
    // Not `InvalidData`: readers skip a line of that kind and go on, and a
    // bound must stop the read.
    io::Error::new(io::ErrorKind::QuotaExceeded, b)
}

/// The bound `e` reports, when a bundle read stopped at one.
pub fn bound_of(e: &io::Error) -> Option<&BundleBound> {
    e.get_ref()?.downcast_ref()
}

impl Bundle {
    /// The bundle at `root`, read under the process's record bound
    /// ([`super::limits::max_record_bytes`], shared with the export reader).
    pub fn open(root: impl Into<PathBuf>) -> Self {
        Bundle {
            root: root.into(),
            record_bytes: super::limits::max_record_bytes(),
        }
    }

    /// The same bundle read under `record_bytes` instead.
    pub fn with_record_bytes(self, record_bytes: u64) -> Self {
        Bundle {
            record_bytes,
            ..self
        }
    }

    /// The longest record (a JSONL line, or a JSON document) a read takes.
    pub fn record_bytes(&self) -> u64 {
        self.record_bytes
    }

    /// Creates the bundle directory, or opens an existing one. A bundle is a
    /// copy of a customer's helpdesk, so its directories are created
    /// readable by their owner only, from the start.
    pub fn create(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        private_dir(&root)?;
        private_dir(&root.join(FILES))?;
        Ok(Bundle::open(root))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn file_path(&self, attachment_source_id: &str) -> PathBuf {
        self.root
            .join(FILES)
            .join(safe_file_name(attachment_source_id))
    }

    /// [`Self::file_path`] for writing: refused unless `files/` is a real
    /// directory, not a link to somewhere else.
    pub fn file_path_to_write(&self, attachment_source_id: &str) -> io::Result<PathBuf> {
        self.files_dir()?;
        Ok(self.file_path(attachment_source_id))
    }

    fn files_dir(&self) -> io::Result<PathBuf> {
        let dir = self.root.join(FILES);
        if !fs::symlink_metadata(&dir)?.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the bundle's files/ is not a directory",
            ));
        }
        Ok(dir)
    }

    /// Opens an attachment's bytes for reading, with their length. Refuses
    /// anything but a regular file inside the bundle: a link (`files/123 ->
    /// /etc/passwd` in a bundle from elsewhere) is not followed.
    pub fn open_file(&self, attachment_source_id: &str) -> io::Result<(File, u64)> {
        let path = self.files_dir()?.join(safe_file_name(attachment_source_id));
        // Checked before opening: opening a FIFO would wait for a writer.
        if !fs::symlink_metadata(&path)?.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "not a regular file in the bundle",
            ));
        }
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            // Not followed if it became a link since, and never waiting if
            // it became a FIFO: the check after opening refuses either.
            options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        let file = options.open(&path)?;
        let meta = file.metadata()?;
        let inside = fs::canonicalize(&path)?.starts_with(fs::canonicalize(&self.root)?);
        if !meta.is_file() || !inside {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "not a regular file in the bundle",
            ));
        }
        Ok((file, meta.len()))
    }

    pub fn read_manifest(&self) -> io::Result<Manifest> {
        let m: Manifest = read_json(&self.root.join(MANIFEST), self.record_bytes)?;
        if m.format_version != FORMAT_VERSION {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "bundle format {} is not the {} this server reads",
                    m.format_version, FORMAT_VERSION
                ),
            ));
        }
        Ok(m)
    }

    pub fn write_manifest(&self, manifest: &Manifest) -> io::Result<()> {
        write_json_atomic(&self.root.join(MANIFEST), manifest)
    }

    pub fn read_state(&self) -> io::Result<FetchState> {
        let path = self.root.join(STATE);
        if !path.exists() {
            return Ok(FetchState::default());
        }
        read_json(&path, self.record_bytes)
    }

    pub fn write_state(&self, state: &FetchState) -> io::Result<()> {
        write_json_atomic(&self.root.join(STATE), state)
    }

    /// Appends to people.jsonl. `fresh` starts the file over.
    pub fn people_writer(&self, fresh: bool) -> io::Result<JsonlWriter> {
        JsonlWriter::open(&self.root.join(PEOPLE), fresh, u64::MAX)
    }

    /// Appends to tickets.jsonl from `keep_len` bytes, dropping anything a
    /// previous, interrupted fetch wrote after its last checkpoint.
    pub fn tickets_writer(&self, keep_len: u64) -> io::Result<JsonlWriter> {
        JsonlWriter::open(&self.root.join(TICKETS), keep_len == 0, keep_len)
    }

    pub fn people(&self) -> io::Result<JsonlReader<Person>> {
        JsonlReader::open(&self.root.join(PEOPLE), self.record_bytes)
    }

    /// Starts organizations.jsonl over.
    pub fn organizations_writer(&self) -> io::Result<JsonlWriter> {
        JsonlWriter::open(&self.root.join(ORGANIZATIONS), true, 0)
    }

    /// The bundle's organizations; none for a bundle written before they
    /// were kept. A line that can't be read is skipped. Held in memory, so
    /// bounded as people are: past `bounds`' count, or its bytes, the read
    /// stops ([`BundleBound::Organizations`]).
    pub fn organizations(
        &self,
        bounds: &super::limits::JobLimits,
    ) -> io::Result<Vec<Organization>> {
        let path = self.root.join(ORGANIZATIONS);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let too_many = || {
            bound(BundleBound::Organizations {
                max: bounds.max_people,
            })
        };
        let mut out = Vec::new();
        let mut bytes = 0u64;
        for o in JsonlReader::<Organization>::open(&path, self.record_bytes)? {
            let o = match o {
                Ok(o) => o,
                Err(e) if e.kind() == io::ErrorKind::InvalidData => continue,
                Err(e) => return Err(e),
            };
            bytes += (o.source_id.len()
                + o.name.len()
                + o.domain_names.iter().map(String::len).sum::<usize>())
                as u64;
            out.push(o);
            if out.len() as u64 > bounds.max_people || bytes > bounds.max_people_bytes() {
                return Err(too_many());
            }
        }
        Ok(out)
    }

    pub fn tickets(&self) -> io::Result<JsonlReader<Ticket>> {
        JsonlReader::open(&self.root.join(TICKETS), self.record_bytes)
    }

    /// tickets.jsonl as raw lines, for a rewrite that passes through what it
    /// doesn't change (or can't read) untouched. Bounded as every read is.
    pub fn ticket_lines(&self) -> io::Result<BoundedLines> {
        BoundedLines::open(&self.root.join(TICKETS), self.record_bytes)
    }

    /// Whether any attachment is missing for a reason that may have passed,
    /// with a link to try again. Reads one ticket at a time.
    pub fn has_retryable_files(&self) -> io::Result<bool> {
        for t in self.tickets()?.filter_map(Result::ok) {
            let retryable = t
                .comments
                .iter()
                .any(|c| c.attachments.iter().any(Attachment::retryable));
            if retryable {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The bundle's lock, without waiting: None while another run holds it.
    /// Held for as long as the returned guard lives; a run that rewrites
    /// the bundle's files takes it first, so two runs never interleave.
    pub fn try_lock(&self) -> io::Result<Option<BundleLock>> {
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.root.join(LOCK))?;
        match file.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => return Ok(None),
            Err(fs::TryLockError::Error(e)) => return Err(e),
        }
        Ok(Some(BundleLock { _file: file }))
    }

    /// A replacement for tickets.jsonl, written beside it and swapped in
    /// whole by [`TicketsRewrite::finish`].
    pub fn tickets_rewrite(&self) -> io::Result<TicketsRewrite> {
        let path = self.root.join(TICKETS);
        // A name of its own, so nothing else writing beside it shares the
        // file.
        let tmp = path.with_extension(format!(
            "jsonl.{}-{}.tmp",
            std::process::id(),
            uuid::Uuid::now_v7().simple()
        ));
        Ok(TicketsRewrite {
            out: JsonlWriter::open(&tmp, true, 0)?,
            tmp,
            path,
        })
    }
}

pub struct TicketsRewrite {
    out: JsonlWriter,
    tmp: PathBuf,
    path: PathBuf,
}

impl TicketsRewrite {
    pub fn write(&mut self, ticket: &Ticket) -> io::Result<()> {
        self.out.write(ticket)
    }

    /// A line kept as it was.
    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        self.out.out.write_all(line.as_bytes())?;
        self.out.out.write_all(b"\n")?;
        self.out.len += line.len() as u64 + 1;
        Ok(())
    }

    /// Swaps the new file in and returns its length: the checkpoint a
    /// resumed fetch truncates back to.
    pub fn finish(mut self) -> io::Result<u64> {
        let len = self.out.checkpoint()?;
        drop(self.out);
        fs::rename(&self.tmp, &self.path)?;
        Ok(len)
    }
}

/// Creates `path` (and any missing parents) as owner-only directories, or
/// makes an existing one owner-only. Refuses a link.
pub(crate) fn private_dir(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)?;
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{} is not a directory", path.display()),
            ));
        }
        if meta.permissions().mode() & 0o077 != 0 {
            fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(path)
    }
}

/// Attachment ids come from the source; keep them to a safe file name.
fn safe_file_name(id: &str) -> String {
    let cleaned: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(128)
        .collect();
    if cleaned.is_empty() {
        "_".to_string()
    } else {
        cleaned
    }
}

/// A JSON document of the bundle, refused past `max` bytes before it is
/// parsed (and never read past `max` should it grow meanwhile).
fn read_json<T: for<'de> Deserialize<'de>>(path: &Path, max: u64) -> io::Result<T> {
    use std::io::Read;
    let f = File::open(path)?;
    let too_long = || {
        bound(BundleBound::Document {
            file: file_label(path),
            max,
        })
    };
    if f.metadata()?.len() > max {
        return Err(too_long());
    }
    let mut bytes = Vec::new();
    f.take(max.saturating_add(1)).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max {
        return Err(too_long());
    }
    serde_json::from_slice(&bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn file_label(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = BufWriter::new(File::create(&tmp)?);
        serde_json::to_writer_pretty(&mut f, value).map_err(io::Error::other)?;
        f.flush()?;
        f.get_ref().sync_all()?;
    }
    fs::rename(tmp, path)
}

pub struct JsonlWriter {
    out: BufWriter<File>,
    len: u64,
}

impl JsonlWriter {
    fn open(path: &Path, fresh: bool, keep_len: u64) -> io::Result<Self> {
        let mut f = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(fresh)
            .open(path)?;
        let len = if fresh {
            0
        } else {
            keep_len.min(f.metadata()?.len())
        };
        f.set_len(len)?;
        f.seek(SeekFrom::Start(len))?;
        Ok(JsonlWriter {
            out: BufWriter::new(f),
            len,
        })
    }

    pub fn write<T: Serialize>(&mut self, record: &T) -> io::Result<()> {
        let mut line = serde_json::to_vec(record).map_err(io::Error::other)?;
        line.push(b'\n');
        self.out.write_all(&line)?;
        self.len += line.len() as u64;
        Ok(())
    }

    /// Flushes to disk and returns the file's length: the checkpoint a
    /// resumed fetch truncates back to.
    pub fn checkpoint(&mut self) -> io::Result<u64> {
        self.out.flush()?;
        self.out.get_ref().sync_data()?;
        Ok(self.len)
    }
}

/// A file's lines, each held only up to `max` bytes: a longer line is read
/// through without being kept and reported as [`BundleBound::Record`], so
/// no line, however long, is allocated past the bound. Lines end at `\n`
/// (a `\r` before it is dropped), as `BufRead::lines` reads them.
pub struct BoundedLines {
    reader: BufReader<File>,
    file: String,
    max: u64,
    line_no: usize,
}

impl BoundedLines {
    fn open(path: &Path, max: u64) -> io::Result<Self> {
        Ok(BoundedLines {
            reader: BufReader::new(File::open(path)?),
            file: file_label(path),
            max,
            line_no: 0,
        })
    }

    /// The number of the line read last, from 1.
    pub fn line_no(&self) -> usize {
        self.line_no
    }
}

impl Iterator for BoundedLines {
    type Item = io::Result<String>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut line = Vec::new();
        let (mut read_any, mut over) = (false, false);
        loop {
            let chunk = match self.reader.fill_buf() {
                Ok(c) => c,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Some(Err(e)),
            };
            if chunk.is_empty() {
                break;
            }
            read_any = true;
            let (part, used, ended) = match chunk.iter().position(|&b| b == b'\n') {
                Some(i) => (&chunk[..i], i + 1, true),
                None => (chunk, chunk.len(), false),
            };
            if !over {
                if (line.len() + part.len()) as u64 > self.max {
                    over = true;
                    line = Vec::new();
                } else {
                    line.extend_from_slice(part);
                }
            }
            self.reader.consume(used);
            if ended {
                break;
            }
        }
        if !read_any {
            return None;
        }
        self.line_no += 1;
        if over {
            return Some(Err(bound(BundleBound::Record {
                file: self.file.clone(),
                line: self.line_no,
                max: self.max,
            })));
        }
        if line.last() == Some(&b'\r') {
            line.pop();
        }
        Some(String::from_utf8(line).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)))
    }
}

/// Reads a JSONL file one record at a time, so a bundle of any size
/// streams, each record within the bound ([`BoundedLines`]).
pub struct JsonlReader<T> {
    lines: BoundedLines,
    _t: std::marker::PhantomData<T>,
}

impl<T> JsonlReader<T> {
    fn open(path: &Path, max: u64) -> io::Result<Self> {
        Ok(JsonlReader {
            lines: BoundedLines::open(path, max)?,
            _t: std::marker::PhantomData,
        })
    }
}

impl<T: for<'de> Deserialize<'de>> Iterator for JsonlReader<T> {
    type Item = io::Result<T>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let line = match self.lines.next()? {
                Ok(l) => l,
                Err(e) => return Some(Err(e)),
            };
            if line.trim().is_empty() {
                continue;
            }
            return Some(serde_json::from_str(&line).map_err(|e| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("line {}: {e}", self.lines.line_no()),
                )
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticket(id: &str) -> Ticket {
        Ticket {
            source_id: id.into(),
            number: Some(id.parse().unwrap_or(1)),
            subject: format!("Ticket {id}"),
            status: StatusKind::Open,
            status_label: "open".into(),
            priority: Some(PriorityLevel::Normal),
            ticket_type: None,
            tags: vec!["vpn".into()],
            requester: Some("u1".into()),
            assignee: None,
            watchers: vec![],
            created_at: Utc::now(),
            updated_at: Utc::now(),
            solved_at: None,
            organization_id: None,
            fields: BTreeMap::new(),
            comments: vec![Comment {
                source_id: format!("c{id}"),
                author: Some("u1".into()),
                public: true,
                body: Body {
                    format: BodyFormat::Html,
                    value: "<p>Hi</p>".into(),
                },
                created_at: Utc::now(),
                attachments: vec![],
            }],
        }
    }

    #[test]
    fn tickets_round_trip_and_resume_drops_a_half_written_page() {
        let dir = tempfile::tempdir().expect("tempdir");
        let b = Bundle::create(dir.path()).expect("create");

        let mut w = b.tickets_writer(0).expect("writer");
        w.write(&ticket("1")).expect("write");
        let checkpoint = w.checkpoint().expect("checkpoint");
        w.write(&ticket("2")).expect("write");
        w.checkpoint().expect("checkpoint");
        drop(w);

        // A resumed fetch from the first checkpoint loses ticket 2 and
        // writes it again.
        let mut w = b.tickets_writer(checkpoint).expect("writer");
        w.write(&ticket("3")).expect("write");
        w.checkpoint().expect("checkpoint");
        drop(w);

        let ids: Vec<String> = b
            .tickets()
            .expect("reader")
            .map(|t| t.expect("ticket").source_id)
            .collect();
        assert_eq!(ids, vec!["1", "3"]);
    }

    #[test]
    fn manifest_of_another_format_is_refused() {
        let dir = tempfile::tempdir().expect("tempdir");
        let b = Bundle::create(dir.path()).expect("create");
        let mut m = Manifest {
            format_version: FORMAT_VERSION,
            source: "zendesk".into(),
            source_scope: "acme".into(),
            extracted_at: Utc::now(),
            counts: BTreeMap::new(),
            notes: vec![],
            people_source: Some(PeopleSource::Export),
            person_detail: PERSON_DETAIL,
            inputs: None,
            fill: None,
        };
        b.write_manifest(&m).expect("write");
        assert_eq!(b.read_manifest().expect("read"), m);
        m.format_version = FORMAT_VERSION + 1;
        b.write_manifest(&m).expect("write");
        assert!(b.read_manifest().is_err());
    }

    #[test]
    fn a_manifest_without_a_people_source_reads_as_unknown() {
        let dir = tempfile::tempdir().expect("tempdir");
        let b = Bundle::create(dir.path()).expect("create");
        fs::write(
            b.root().join(MANIFEST),
            format!(
                r#"{{"format_version": {FORMAT_VERSION}, "source": "zendesk",
                    "source_scope": "acme", "extracted_at": "2026-11-26T00:00:00Z"}}"#
            ),
        )
        .expect("write");
        let mut m = b.read_manifest().expect("read");
        assert_eq!(m.people_source, None);
        m.people_source = Some(PeopleSource::Api);
        b.write_manifest(&m).expect("write");
        let raw = fs::read_to_string(b.root().join(MANIFEST)).expect("raw");
        assert!(raw.contains(r#""people_source": "api""#), "{raw}");
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_file_is_not_read_and_the_bundle_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("tempdir");
        let b = Bundle::create(dir.path().join("b")).expect("create");
        let mode = fs::metadata(b.root()).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
        let secret = dir.path().join("secret");
        fs::write(&secret, b"operator's environment").expect("secret");
        std::os::unix::fs::symlink(&secret, b.file_path("123")).expect("link");
        assert!(b.open_file("123").is_err(), "a link is not followed");
        // A FIFO is refused at once, not waited on.
        let fifo = b.file_path("126");
        let made = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo");
        assert!(made.success());
        assert!(b.open_file("126").is_err());
        fs::write(b.file_path("124"), b"bytes").expect("file");
        assert_eq!(b.open_file("124").expect("file").1, 5);
        // A files/ that is itself a link is refused too.
        let other = tempfile::tempdir().expect("other");
        fs::write(other.path().join("125"), b"elsewhere").expect("file");
        fs::remove_dir_all(b.root().join(FILES)).expect("rm");
        std::os::unix::fs::symlink(other.path(), b.root().join(FILES)).expect("link dir");
        assert!(b.open_file("125").is_err());
        assert!(b.file_path_to_write("125").is_err());
    }

    /// A line past the bound is read through, never held, and reported as
    /// a bound (which no reader skips); the lines after it read as before.
    #[test]
    fn a_line_past_the_record_bound_is_reported_and_not_held() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join(TICKETS);
        let mut bytes = b"short\r\n".to_vec();
        bytes.extend(std::iter::repeat_n(b'x', 1 << 20));
        bytes.extend_from_slice(b"\nafter");
        std::fs::write(&path, &bytes).expect("write");
        let mut lines = BoundedLines::open(&path, 1000).expect("open");
        assert_eq!(lines.next().expect("one").expect("short"), "short");
        let err = lines.next().expect("two").unwrap_err();
        assert_ne!(err.kind(), io::ErrorKind::InvalidData);
        assert_eq!(
            bound_of(&err),
            Some(&BundleBound::Record {
                file: TICKETS.into(),
                line: 2,
                max: 1000
            })
        );
        assert_eq!(lines.next().expect("three").expect("after"), "after");
        assert!(lines.next().is_none());

        // Exactly the bound reads.
        std::fs::write(&path, "y".repeat(1000)).expect("write");
        let mut lines = BoundedLines::open(&path, 1000).expect("open");
        assert_eq!(lines.next().expect("one").expect("line").len(), 1000);

        // Through a bundle's readers, at its bound.
        let b = Bundle::create(dir.path().join("b"))
            .expect("bundle")
            .with_record_bytes(100);
        let mut w = b.tickets_writer(0).expect("w");
        w.write(&ticket("1")).expect("t");
        w.checkpoint().expect("flush");
        let err = b.tickets().expect("r").next().expect("one").unwrap_err();
        assert!(matches!(bound_of(&err), Some(BundleBound::Record { .. })));
        assert!(b.ticket_lines().expect("r").next().expect("one").is_err());
    }

    #[test]
    fn a_manifest_past_the_record_bound_is_refused_unread() {
        let dir = tempfile::tempdir().expect("dir");
        let b = Bundle::create(dir.path()).expect("bundle");
        let mut m = Manifest {
            format_version: FORMAT_VERSION,
            source: "zendesk".into(),
            source_scope: "acme".into(),
            extracted_at: Utc::now(),
            counts: BTreeMap::new(),
            notes: vec!["n".repeat(10_000)],
            people_source: None,
            person_detail: PERSON_DETAIL,
            inputs: None,
            fill: None,
        };
        b.write_manifest(&m).expect("manifest");
        let err = b
            .clone()
            .with_record_bytes(4096)
            .read_manifest()
            .unwrap_err();
        assert_eq!(
            bound_of(&err),
            Some(&BundleBound::Document {
                file: MANIFEST.into(),
                max: 4096
            })
        );
        m.notes.clear();
        b.write_manifest(&m).expect("manifest");
        b.with_record_bytes(4096)
            .read_manifest()
            .expect("within the bound");
    }

    #[test]
    fn organisations_are_bounded_by_count_and_bytes() {
        use crate::services::imports::helpdesk::limits::JobLimits;
        let dir = tempfile::tempdir().expect("dir");
        let b = Bundle::create(dir.path()).expect("bundle");
        let mut w = b.organizations_writer().expect("w");
        for i in 0..30 {
            w.write(&Organization {
                source_id: i.to_string(),
                name: "n".repeat(100),
                domain_names: vec![],
                shared_tickets: false,
                deleted: false,
            })
            .expect("org");
        }
        w.checkpoint().expect("flush");
        let bounds = |max_people| JobLimits {
            upload_cap: 1 << 30,
            max_people,
            max_tickets: 1000,
            max_record_bytes: 1 << 20,
        };
        let err = b.organizations(&bounds(10)).unwrap_err();
        assert_eq!(
            bound_of(&err),
            Some(&BundleBound::Organizations { max: 10 })
        );
        assert_eq!(b.organizations(&bounds(30)).expect("all").len(), 30);

        // By bytes: two organisations within the count, past what two
        // people may take in memory.
        let dir = tempfile::tempdir().expect("dir");
        let b = Bundle::create(dir.path()).expect("bundle");
        let mut w = b.organizations_writer().expect("w");
        for i in 0..2 {
            w.write(&Organization {
                source_id: i.to_string(),
                name: "n".repeat(5000),
                domain_names: vec![],
                shared_tickets: false,
                deleted: false,
            })
            .expect("org");
        }
        w.checkpoint().expect("flush");
        let err = b.organizations(&bounds(2)).unwrap_err();
        assert_eq!(bound_of(&err), Some(&BundleBound::Organizations { max: 2 }));
    }

    #[test]
    fn attachment_ids_become_safe_file_names() {
        let b = Bundle::open("/tmp/x");
        assert!(b
            .file_path("../../etc/passwd")
            .ends_with("______etc_passwd"));
        assert!(b.file_path("12345").ends_with("12345"));
    }
}

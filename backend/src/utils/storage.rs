use actix_web::body::SizedStream;
use actix_web::http::header::{
    Charset, ContentDisposition, DispositionParam, DispositionType, ExtendedValue, ACCEPT_RANGES,
    CACHE_CONTROL, CONTENT_RANGE, CONTENT_TYPE, RANGE,
};
use actix_web::{HttpRequest, HttpResponse};
use async_trait::async_trait;
use bytes::Bytes;
use futures::Stream;
use std::io;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use tracing::{error, warn};
use uuid::Uuid;

/// Storage configuration for different backends.
///
/// `Local` writes to the filesystem; `S3` targets any S3-compatible
/// object store (fly.io Tigris is the deployed target). The app proxies
/// every file through `serve_file_from_storage`, so even the S3 backend
/// uses a private bucket and app-relative public URLs, access control
/// stays in the handlers and no presigned/public bucket URLs are needed.
#[derive(Debug, Clone)]
pub enum StorageConfig {
    Local {
        base_path: String,
    },
    S3 {
        bucket: String,
        region: String,
        /// A custom S3-compatible endpoint (Tigris, MinIO, R2). `None` is
        /// AWS S3, resolved from the region.
        endpoint: Option<String>,
        access_key_id: String,
        secret_access_key: String,
        /// Tigris serves both virtual-hosted and path-style; default
        /// virtual-hosted (false). Toggle via STORAGE_S3_FORCE_PATH_STYLE
        /// for stores that only do path-style.
        force_path_style: bool,
    },
}

/// File metadata returned after upload
#[derive(Debug, Clone)]
pub struct StoredFile {
    pub id: String,
    pub url: String,
    pub path: String,
    pub size: u64,
    pub content_type: String,
}

/// Error types for storage operations
#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    NotFound(String),
    UploadFailed(String),
    /// A backend (S3/network) operation failed for a reason other than
    /// a missing object.
    Backend(String),
    /// The path could leave the storage root (see [`is_safe_storage_path`]).
    InvalidPath(String),
    /// A read asked for a range that starts past the end of an object of
    /// `total` bytes.
    RangeNotSatisfiable {
        total: u64,
    },
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

/// The bytes of an object a [`Storage::read`] asks for, as a `Range` header
/// names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteRange {
    /// From `start` through `end` inclusive, or to the end of the object.
    From { start: u64, end: Option<u64> },
    /// The last `n` bytes.
    Suffix(u64),
}

/// The body of a [`Storage::read`].
pub type ObjectStream = Pin<Box<dyn Stream<Item = io::Result<Bytes>> + Send>>;

/// An object, or part of one, streamed by [`Storage::read`].
pub struct ObjectRead {
    pub body: ObjectStream,
    /// The whole object's length.
    pub total: u64,
    /// The inclusive bounds `body` holds when a range was read; `None` is the
    /// whole object.
    pub range: Option<(u64, u64)>,
}

impl ObjectRead {
    /// The number of bytes in `body`.
    pub fn body_len(&self) -> u64 {
        self.range
            .map_or(self.total, |(start, end)| end - start + 1)
    }

    /// `body` as a response body sent with its `Content-Length`.
    pub fn into_body(self) -> SizedStream<ObjectStream> {
        SizedStream::new(self.body_len(), self.body)
    }
}

/// The inclusive bounds `range` names in an object of `total` bytes, its end
/// clamped to the object's. `None` reads the whole object: no range, or an
/// inverted one, which is ignored as S3 ignores it. A start past the end, an
/// empty suffix or any range of an empty object can't be satisfied.
pub fn resolve_range(
    range: Option<ByteRange>,
    total: u64,
) -> Result<Option<(u64, u64)>, StorageError> {
    let Some(range) = range else {
        return Ok(None);
    };
    let unsatisfiable = StorageError::RangeNotSatisfiable { total };
    let Some(last) = total.checked_sub(1) else {
        return Err(unsatisfiable);
    };
    match range {
        ByteRange::From { start, .. } if start > last => Err(unsatisfiable),
        ByteRange::From {
            start,
            end: Some(end),
        } if end < start => Ok(None),
        ByteRange::From { start, end } => Ok(Some((start, end.map_or(last, |e| e.min(last))))),
        ByteRange::Suffix(0) => Err(unsatisfiable),
        ByteRange::Suffix(n) => Ok(Some((total.saturating_sub(n), last))),
    }
}

/// Storage trait that all storage backends must implement
#[async_trait]
pub trait Storage: Send + Sync {
    /// Store a file and return metadata
    async fn store_file(
        &self,
        data: &[u8],
        filename: &str,
        content_type: &str,
        folder: &str,
    ) -> Result<StoredFile, StorageError>;

    /// Store a file at an exact path (no uuid prefix), overwriting any
    /// existing object at that key.
    ///
    /// Use this when the caller owns a deterministic key — avatars,
    /// banners, thumbnails — so re-uploading replaces the object in
    /// place. That keeps the operation idempotent WITHOUT a
    /// readdir-then-delete cleanup, which can't be expressed on an
    /// object store (no directory listing) and is exactly why the old
    /// filesystem-only path didn't work on S3/Tigris.
    async fn put_file(
        &self,
        data: &[u8],
        path: &str,
        content_type: &str,
    ) -> Result<StoredFile, StorageError>;

    /// [`Storage::store_file`] from a local file, streamed: the same
    /// `{folder}/{uuid7}_{filename}` key, which `inline_disposition` reads
    /// the download name back from.
    async fn store_file_from_path(
        &self,
        local: &Path,
        filename: &str,
        content_type: &str,
        folder: &str,
    ) -> Result<StoredFile, StorageError> {
        let unique_filename = format!("{}_{}", Uuid::now_v7(), filename);
        let key = format!("{}/{}", folder.trim_end_matches('/'), unique_filename);
        let stored = self.put_file_from_path(local, &key, content_type).await?;
        Ok(StoredFile {
            id: unique_filename,
            ..stored
        })
    }

    /// Retrieve a file by path
    async fn get_file(&self, path: &str) -> Result<Vec<u8>, StorageError>;

    /// Stream a stored file, or `range` of it, with the file's length. A range
    /// that starts past the end is [`StorageError::RangeNotSatisfiable`]. The
    /// default reads the file whole and slices it; the backends stream it.
    async fn read(&self, path: &str, range: Option<ByteRange>) -> Result<ObjectRead, StorageError> {
        let data = Bytes::from(self.get_file(path).await?);
        let total = data.len() as u64;
        let range = resolve_range(range, total)?;
        let body = match range {
            Some((start, end)) => data.slice(start as usize..=end as usize),
            None => data,
        };
        Ok(ObjectRead {
            body: Box::pin(futures::stream::once(async move { Ok(body) })),
            total,
            range,
        })
    }

    /// [`Storage::put_file`] from a local file, for uploads too large to
    /// hold in memory. The default reads the file whole; the backends
    /// stream it.
    async fn put_file_from_path(
        &self,
        local: &Path,
        path: &str,
        content_type: &str,
    ) -> Result<StoredFile, StorageError> {
        let data = tokio::fs::read(local).await?;
        self.put_file(&data, path, content_type).await
    }

    /// Copy a stored file to a local file (created or truncated) and return
    /// its size. The default reads the file whole; the backends stream it.
    async fn get_file_to_path(&self, path: &str, local: &Path) -> Result<u64, StorageError> {
        let data = self.get_file(path).await?;
        tokio::fs::write(local, &data).await?;
        Ok(data.len() as u64)
    }

    /// Delete a file by path
    async fn delete_file(&self, path: &str) -> Result<(), StorageError>;

    /// Check if a file exists
    async fn file_exists(&self, path: &str) -> Result<bool, StorageError>;

    /// Get a public URL for a file (for serving/downloads)
    fn get_public_url(&self, path: &str) -> String;

    /// Move a file from one location to another (e.g., temp to permanent)
    async fn move_file(&self, from_path: &str, to_path: &str) -> Result<(), StorageError>;

    /// List the logical paths of every object under `prefix` (recursive). Local
    /// walks the directory tree; S3 lists by key prefix. Used to enumerate a
    /// workspace's files for export/import. Directory markers (keys ending in
    /// `/`) are omitted, and a missing prefix yields an empty list.
    async fn list_prefix(&self, prefix: &str) -> Result<Vec<String>, StorageError>;

    /// Delete every object under the directory `prefix` (`ws/1` means `ws/1/`,
    /// never `ws/10/`) and return how many there were. An empty prefix is
    /// refused rather than emptying the whole store. The default lists, then
    /// deletes one object at a time.
    async fn delete_prefix(&self, prefix: &str) -> Result<usize, StorageError> {
        let paths = self.list_prefix(&directory_prefix(prefix)?).await?;
        for path in &paths {
            self.delete_file(path).await?;
        }
        Ok(paths.len())
    }
}

/// Local filesystem storage implementation
pub struct LocalStorage {
    base_path: String,
    public_url_base: String,
}

impl LocalStorage {
    pub fn new(base_path: String, public_url_base: String) -> Self {
        Self {
            base_path,
            public_url_base,
        }
    }

    /// The filesystem path of a storage path, refused if it could leave the
    /// storage root.
    fn full_path(&self, path: &str) -> Result<String, StorageError> {
        Ok(format!(
            "{}/{}",
            self.base_path.trim_end_matches('/'),
            checked_path(path)?.trim_start_matches('/')
        ))
    }

    fn ensure_directory_exists(&self, file_path: &str) -> Result<(), StorageError> {
        if let Some(parent) = Path::new(file_path).parent() {
            std::fs::create_dir_all(parent)?;
        }
        Ok(())
    }
}

#[async_trait]
impl Storage for LocalStorage {
    async fn store_file(
        &self,
        data: &[u8],
        filename: &str,
        content_type: &str,
        folder: &str,
    ) -> Result<StoredFile, StorageError> {
        // Generate unique filename to prevent collisions
        let unique_filename = format!("{}_{}", Uuid::now_v7(), filename);
        let relative_path = format!("{}/{}", folder.trim_end_matches('/'), unique_filename);
        let full_path = self.full_path(&relative_path)?;

        // Ensure directory exists
        self.ensure_directory_exists(&full_path)?;

        // Write file
        std::fs::write(&full_path, data)?;

        Ok(StoredFile {
            id: unique_filename.clone(),
            url: self.get_public_url(&relative_path),
            path: relative_path,
            size: data.len() as u64,
            content_type: content_type.to_string(),
        })
    }

    async fn put_file(
        &self,
        data: &[u8],
        path: &str,
        content_type: &str,
    ) -> Result<StoredFile, StorageError> {
        let relative_path = path.trim_start_matches('/').to_string();
        let full_path = self.full_path(&relative_path)?;
        self.ensure_directory_exists(&full_path)?;
        // Written beside the key, then renamed over it: a put that stops part
        // way never leaves a truncated object at the key (a resumed workspace
        // import skips keys that are already there).
        let partial = format!("{full_path}.{}.partial", Uuid::new_v4().simple());
        if let Err(e) =
            std::fs::write(&partial, data).and_then(|()| std::fs::rename(&partial, &full_path))
        {
            let _ = std::fs::remove_file(&partial);
            return Err(e.into());
        }
        Ok(StoredFile {
            id: relative_path
                .rsplit('/')
                .next()
                .unwrap_or(&relative_path)
                .to_string(),
            url: self.get_public_url(&relative_path),
            path: relative_path,
            size: data.len() as u64,
            content_type: content_type.to_string(),
        })
    }

    async fn get_file(&self, path: &str) -> Result<Vec<u8>, StorageError> {
        let full_path = self.full_path(path)?;
        match tokio::fs::read(&full_path).await {
            Ok(data) => Ok(data),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                Err(StorageError::NotFound(format!("File not found: {path}")))
            }
            Err(e) => Err(StorageError::Io(e)),
        }
    }

    async fn read(&self, path: &str, range: Option<ByteRange>) -> Result<ObjectRead, StorageError> {
        use tokio::io::{AsyncReadExt, AsyncSeekExt};
        let not_found = || StorageError::NotFound(format!("File not found: {path}"));
        let mut file = match tokio::fs::File::open(self.full_path(path)?).await {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(not_found()),
            Err(e) => return Err(StorageError::Io(e)),
        };
        // A directory opens, then fails on the first read; it isn't a file.
        let meta = file.metadata().await?;
        if !meta.is_file() {
            return Err(not_found());
        }
        let total = meta.len();
        let range = resolve_range(range, total)?;
        let (start, len) = range.map_or((0, total), |(start, end)| (start, end - start + 1));
        if start > 0 {
            file.seek(io::SeekFrom::Start(start)).await?;
        }
        Ok(ObjectRead {
            body: Box::pin(tokio_util::io::ReaderStream::with_capacity(
                file.take(len),
                READ_CHUNK,
            )),
            total,
            range,
        })
    }

    async fn put_file_from_path(
        &self,
        local: &Path,
        path: &str,
        content_type: &str,
    ) -> Result<StoredFile, StorageError> {
        let relative_path = path.trim_start_matches('/').to_string();
        let full_path = self.full_path(&relative_path)?;
        self.ensure_directory_exists(&full_path)?;
        // A new file, not `fs::copy`: that carries the source's mode over,
        // and a spooled upload is 0600. Written beside the key and renamed
        // over it, as `put_file` does.
        let local = local.to_path_buf();
        let size = tokio::task::spawn_blocking(move || -> io::Result<u64> {
            let partial = format!("{full_path}.{}.partial", Uuid::new_v4().simple());
            let copied = std::fs::File::open(&local).and_then(|mut src| {
                let mut dst = std::fs::File::create(&partial)?;
                let size = io::copy(&mut src, &mut dst)?;
                std::fs::rename(&partial, &full_path)?;
                Ok(size)
            });
            if copied.is_err() {
                let _ = std::fs::remove_file(&partial);
            }
            copied
        })
        .await
        .map_err(|e| StorageError::Io(io::Error::other(e)))??;
        Ok(StoredFile {
            id: relative_path
                .rsplit('/')
                .next()
                .unwrap_or(&relative_path)
                .to_string(),
            url: self.get_public_url(&relative_path),
            path: relative_path,
            size,
            content_type: content_type.to_string(),
        })
    }

    async fn get_file_to_path(&self, path: &str, local: &Path) -> Result<u64, StorageError> {
        let full_path = self.full_path(path)?;
        match tokio::fs::copy(&full_path, local).await {
            Ok(size) => Ok(size),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                Err(StorageError::NotFound(format!("File not found: {path}")))
            }
            Err(e) => Err(StorageError::Io(e)),
        }
    }

    async fn delete_file(&self, path: &str) -> Result<(), StorageError> {
        let full_path = self.full_path(path)?;
        match std::fs::remove_file(&full_path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                // File doesn't exist, consider it already deleted
                Ok(())
            }
            Err(e) => Err(StorageError::Io(e)),
        }
    }

    async fn file_exists(&self, path: &str) -> Result<bool, StorageError> {
        let full_path = self.full_path(path)?;
        Ok(Path::new(&full_path).exists())
    }

    fn get_public_url(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.public_url_base.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }

    async fn move_file(&self, from_path: &str, to_path: &str) -> Result<(), StorageError> {
        let from_full = self.full_path(from_path)?;
        let to_full = self.full_path(to_path)?;

        // Ensure destination directory exists
        self.ensure_directory_exists(&to_full)?;

        std::fs::rename(&from_full, &to_full)?;
        Ok(())
    }

    async fn delete_prefix(&self, prefix: &str) -> Result<usize, StorageError> {
        let directory = directory_prefix(prefix)?;
        let removed = self.list_prefix(&directory).await?.len();
        match std::fs::remove_dir_all(self.full_path(directory.trim_end_matches('/'))?) {
            Ok(()) => Ok(removed),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(0),
            Err(e) => Err(StorageError::Io(e)),
        }
    }

    async fn list_prefix(&self, prefix: &str) -> Result<Vec<String>, StorageError> {
        let base = self.base_path.trim_end_matches('/').to_string();
        let root = format!("{base}/{}", checked_prefix(prefix)?.trim_start_matches('/'));
        if !Path::new(&root).exists() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for entry in walkdir::WalkDir::new(&root)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }
            if let Ok(rel) = entry.path().strip_prefix(&base) {
                out.push(
                    rel.to_string_lossy()
                        .replace('\\', "/")
                        .trim_start_matches('/')
                        .to_string(),
                );
            }
        }
        Ok(out)
    }
}

/// S3-compatible object storage (fly.io Tigris is the deployed target).
///
/// Keys mirror the local layout (`{folder}/{uuid}_{filename}`). Because
/// the app proxies serving via `serve_file_from_storage`, `get_public_url`
/// returns the same app-relative `/uploads/...` path the local backend
/// does, the bucket can stay private and access control stays in the
/// handlers. `read` streams, with a `Range` passed through to `GetObject`;
/// `get_file` buffers a whole object.
pub struct S3Storage {
    client: aws_sdk_s3::Client,
    bucket: String,
    public_url_base: String,
}

impl S3Storage {
    pub fn new(
        bucket: String,
        region: String,
        endpoint: Option<String>,
        access_key_id: String,
        secret_access_key: String,
        force_path_style: bool,
        public_url_base: String,
    ) -> Self {
        use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
        let creds = Credentials::new(
            access_key_id,
            secret_access_key,
            None,
            None,
            "nosdesk-storage",
        );
        let mut conf = aws_sdk_s3::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new(region))
            .credentials_provider(creds)
            .force_path_style(force_path_style);
        if let Some(endpoint) = endpoint {
            conf = conf.endpoint_url(endpoint);
        }
        let conf = conf.build();
        Self {
            client: aws_sdk_s3::Client::from_conf(conf),
            bucket,
            public_url_base,
        }
    }
}

impl S3Storage {
    /// An object's length, from `HeadObject`.
    async fn object_len(&self, path: &str) -> Result<u64, StorageError> {
        use aws_sdk_s3::operation::head_object::HeadObjectError;
        let head = self
            .client
            .head_object()
            .bucket(&self.bucket)
            .key(checked_path(path)?)
            .send()
            .await
            .map_err(|e| match &e {
                aws_sdk_s3::error::SdkError::ServiceError(se)
                    if matches!(se.err(), HeadObjectError::NotFound(_)) =>
                {
                    StorageError::NotFound(format!("File not found: {path}"))
                }
                _ => StorageError::Backend(format!("S3 head_object failed: {e}")),
            })?;
        Ok(head
            .content_length()
            .and_then(|len| u64::try_from(len).ok())
            .unwrap_or(0))
    }
}

/// The `Range` header [`S3Storage::read`] sends for `range`.
fn s3_range_header(range: ByteRange) -> String {
    match range {
        ByteRange::From {
            start,
            end: Some(end),
        } => format!("bytes={start}-{end}"),
        ByteRange::From { start, end: None } => format!("bytes={start}-"),
        ByteRange::Suffix(n) => format!("bytes=-{n}"),
    }
}

/// `(start, end, total)` from a `Content-Range: bytes {start}-{end}/{total}`.
fn parse_content_range(value: &str) -> Option<(u64, u64, u64)> {
    let (span, total) = value.trim().strip_prefix("bytes ")?.split_once('/')?;
    let (start, end) = span.split_once('-')?;
    Some((start.parse().ok()?, end.parse().ok()?, total.parse().ok()?))
}

/// The buffer a streamed read fills per chunk.
const READ_CHUNK: usize = 64 * 1024;

#[async_trait]
impl Storage for S3Storage {
    async fn store_file(
        &self,
        data: &[u8],
        filename: &str,
        content_type: &str,
        folder: &str,
    ) -> Result<StoredFile, StorageError> {
        let unique_filename = format!("{}_{}", Uuid::now_v7(), filename);
        let key = format!("{}/{}", folder.trim_end_matches('/'), unique_filename);
        checked_path(&key)?;

        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(&key)
            .body(aws_sdk_s3::primitives::ByteStream::from(data.to_vec()))
            .content_type(content_type)
            .send()
            .await
            .map_err(|e| StorageError::UploadFailed(format!("S3 put_object failed: {e}")))?;

        let url = self.get_public_url(&key);
        Ok(StoredFile {
            id: unique_filename,
            url,
            path: key,
            size: data.len() as u64,
            content_type: content_type.to_string(),
        })
    }

    async fn put_file(
        &self,
        data: &[u8],
        path: &str,
        content_type: &str,
    ) -> Result<StoredFile, StorageError> {
        let key = checked_path(path)?.trim_start_matches('/').to_string();
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(&key)
            .body(aws_sdk_s3::primitives::ByteStream::from(data.to_vec()))
            .content_type(content_type)
            .send()
            .await
            .map_err(|e| StorageError::UploadFailed(format!("S3 put_object failed: {e}")))?;
        Ok(StoredFile {
            id: key.rsplit('/').next().unwrap_or(&key).to_string(),
            url: self.get_public_url(&key),
            path: key,
            size: data.len() as u64,
            content_type: content_type.to_string(),
        })
    }

    async fn get_file(&self, path: &str) -> Result<Vec<u8>, StorageError> {
        use aws_sdk_s3::operation::get_object::GetObjectError;
        let out = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(checked_path(path)?)
            .send()
            .await
            .map_err(|e| match &e {
                aws_sdk_s3::error::SdkError::ServiceError(se)
                    if matches!(se.err(), GetObjectError::NoSuchKey(_)) =>
                {
                    StorageError::NotFound(format!("File not found: {path}"))
                }
                _ => StorageError::Backend(format!("S3 get_object failed: {e}")),
            })?;

        let bytes = out
            .body
            .collect()
            .await
            .map_err(|e| StorageError::Backend(format!("S3 body read failed: {e}")))?
            .into_bytes();
        Ok(bytes.to_vec())
    }

    async fn read(&self, path: &str, range: Option<ByteRange>) -> Result<ObjectRead, StorageError> {
        use aws_sdk_s3::error::ProvideErrorMetadata;
        use aws_sdk_s3::operation::get_object::GetObjectError;
        let key = checked_path(path)?;
        if range == Some(ByteRange::Suffix(0)) {
            // Unsatisfiable at any length, so not worth a GetObject.
            return Err(StorageError::RangeNotSatisfiable {
                total: self.object_len(path).await?,
            });
        }
        let out = match self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key)
            .set_range(range.map(s3_range_header))
            .send()
            .await
        {
            Ok(out) => out,
            Err(e)
                if e.code() == Some("InvalidRange")
                    || e.raw_response().is_some_and(|r| r.status().as_u16() == 416) =>
            {
                // S3's 416 carries no length; a 416 is rare enough to ask.
                return Err(StorageError::RangeNotSatisfiable {
                    total: self.object_len(path).await?,
                });
            }
            Err(e) => {
                return Err(match &e {
                    aws_sdk_s3::error::SdkError::ServiceError(se)
                        if matches!(se.err(), GetObjectError::NoSuchKey(_)) =>
                    {
                        StorageError::NotFound(format!("File not found: {path}"))
                    }
                    _ => StorageError::Backend(format!("S3 get_object failed: {e}")),
                })
            }
        };
        // A store that ignores the range answers 200 with the whole object
        // and no `Content-Range`, which is then served whole.
        let (range, total) = match (range, out.content_range()) {
            (Some(_), Some(value)) => {
                let (start, end, total) = parse_content_range(value).ok_or_else(|| {
                    StorageError::Backend(format!("S3 get_object gave Content-Range {value}"))
                })?;
                (Some((start, end)), total)
            }
            _ => (
                None,
                out.content_length()
                    .and_then(|len| u64::try_from(len).ok())
                    .ok_or_else(|| {
                        StorageError::Backend("S3 get_object gave no length".to_string())
                    })?,
            ),
        };
        Ok(ObjectRead {
            body: Box::pin(tokio_util::io::ReaderStream::with_capacity(
                out.body.into_async_read(),
                READ_CHUNK,
            )),
            total,
            range,
        })
    }

    async fn put_file_from_path(
        &self,
        local: &Path,
        path: &str,
        content_type: &str,
    ) -> Result<StoredFile, StorageError> {
        let key = checked_path(path)?.trim_start_matches('/').to_string();
        let size = tokio::fs::metadata(local).await?.len();
        let body = aws_sdk_s3::primitives::ByteStream::from_path(local)
            .await
            .map_err(|e| StorageError::UploadFailed(format!("S3 body from file failed: {e}")))?;
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(&key)
            .body(body)
            .content_type(content_type)
            .send()
            .await
            .map_err(|e| StorageError::UploadFailed(format!("S3 put_object failed: {e}")))?;
        Ok(StoredFile {
            id: key.rsplit('/').next().unwrap_or(&key).to_string(),
            url: self.get_public_url(&key),
            path: key,
            size,
            content_type: content_type.to_string(),
        })
    }

    async fn get_file_to_path(&self, path: &str, local: &Path) -> Result<u64, StorageError> {
        use aws_sdk_s3::operation::get_object::GetObjectError;
        let out = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(checked_path(path)?)
            .send()
            .await
            .map_err(|e| match &e {
                aws_sdk_s3::error::SdkError::ServiceError(se)
                    if matches!(se.err(), GetObjectError::NoSuchKey(_)) =>
                {
                    StorageError::NotFound(format!("File not found: {path}"))
                }
                _ => StorageError::Backend(format!("S3 get_object failed: {e}")),
            })?;
        let mut body = out.body.into_async_read();
        let mut file = tokio::fs::File::create(local).await?;
        let size = tokio::io::copy(&mut body, &mut file).await?;
        tokio::io::AsyncWriteExt::flush(&mut file).await?;
        Ok(size)
    }

    async fn delete_file(&self, path: &str) -> Result<(), StorageError> {
        // S3 delete is idempotent: deleting a missing key succeeds, so a
        // double-delete is a no-op just like the local backend.
        self.client
            .delete_object()
            .bucket(&self.bucket)
            .key(checked_path(path)?)
            .send()
            .await
            .map_err(|e| StorageError::Backend(format!("S3 delete_object failed: {e}")))?;
        Ok(())
    }

    async fn file_exists(&self, path: &str) -> Result<bool, StorageError> {
        use aws_sdk_s3::operation::head_object::HeadObjectError;
        match self
            .client
            .head_object()
            .bucket(&self.bucket)
            .key(checked_path(path)?)
            .send()
            .await
        {
            Ok(_) => Ok(true),
            Err(aws_sdk_s3::error::SdkError::ServiceError(se))
                if matches!(se.err(), HeadObjectError::NotFound(_)) =>
            {
                Ok(false)
            }
            Err(e) => Err(StorageError::Backend(format!("S3 head_object failed: {e}"))),
        }
    }

    fn get_public_url(&self, path: &str) -> String {
        // App-relative proxy path (same as local). Serving goes through
        // serve_file_from_storage, so the bucket stays private.
        format!(
            "{}/{}",
            self.public_url_base.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }

    async fn move_file(&self, from_path: &str, to_path: &str) -> Result<(), StorageError> {
        // S3 has no rename: copy then delete. The copy source is
        // `{bucket}/{key}` and must be URL-encoded per the S3 API (the
        // SDK does not encode it for us).
        let encoded_key = urlencoding::encode(checked_path(from_path)?.trim_start_matches('/'));
        let copy_source = format!("{}/{}", self.bucket, encoded_key);
        self.client
            .copy_object()
            .bucket(&self.bucket)
            .key(checked_path(to_path)?)
            .copy_source(&copy_source)
            .send()
            .await
            .map_err(|e| StorageError::Backend(format!("S3 copy_object failed: {e}")))?;
        self.delete_file(from_path).await?;
        Ok(())
    }

    async fn list_prefix(&self, prefix: &str) -> Result<Vec<String>, StorageError> {
        let prefix = checked_prefix(prefix)?.trim_start_matches('/');
        let mut out = Vec::new();
        let mut continuation: Option<String> = None;
        loop {
            let mut req = self
                .client
                .list_objects_v2()
                .bucket(&self.bucket)
                .prefix(prefix);
            if let Some(token) = &continuation {
                req = req.continuation_token(token);
            }
            let resp = req
                .send()
                .await
                .map_err(|e| StorageError::Backend(format!("S3 list_objects_v2 failed: {e}")))?;
            for obj in resp.contents() {
                if let Some(key) = obj.key() {
                    if !key.ends_with('/') {
                        out.push(key.to_string());
                    }
                }
            }
            if resp.is_truncated() == Some(true) {
                continuation = resp.next_continuation_token().map(|s| s.to_string());
                if continuation.is_none() {
                    break;
                }
            } else {
                break;
            }
        }
        Ok(out)
    }
}

/// The physical key of `logical` in workspace `workspace_id`'s storage
/// scope, as [`WorkspaceScopedStorage`] maps it.
pub fn workspace_key(workspace_id: i32, logical: &str) -> String {
    format!("ws/{workspace_id}/{}", logical.trim_start_matches('/'))
}

/// Workspace-scoped view over a base [`Storage`] backend.
///
/// Tenant objects are physically keyed under a `ws/{workspace_id}/`
/// prefix so a workspace's files are only *addressable* within that
/// workspace, a structural tenancy boundary on top of the per-request
/// authorization the file handlers already enforce. The workspace is
/// never part of the public `/uploads/...` URL (it's derived from the
/// request's resolved workspace, not the path), so callers pass logical
/// paths/folders and the wrapper adds the prefix only for the physical
/// backend op; the URLs it reports stay logical.
pub struct WorkspaceScopedStorage {
    inner: Arc<dyn Storage>,
    workspace_id: i32,
}

impl WorkspaceScopedStorage {
    pub fn new(inner: Arc<dyn Storage>, workspace_id: i32) -> Self {
        Self {
            inner,
            workspace_id,
        }
    }

    /// Wrap a base storage as a scoped `Arc<dyn Storage>` so it drops
    /// into every call site that already takes `Arc<dyn Storage>`.
    pub fn arc(inner: Arc<dyn Storage>, workspace_id: i32) -> Arc<dyn Storage> {
        Arc::new(Self::new(inner, workspace_id))
    }

    fn prefix(&self) -> String {
        format!("ws/{}/", self.workspace_id)
    }

    /// Map a logical path/folder to its physical, workspace-prefixed key.
    fn physical(&self, logical: &str) -> String {
        workspace_key(self.workspace_id, logical)
    }

    /// Strip the workspace prefix off a physical key to recover the
    /// logical path (used to keep returned URLs/paths stable).
    fn logical<'a>(&self, physical: &'a str) -> &'a str {
        physical
            .strip_prefix(&self.prefix())
            .unwrap_or(physical)
            .trim_start_matches('/')
    }
}

#[async_trait]
impl Storage for WorkspaceScopedStorage {
    async fn store_file(
        &self,
        data: &[u8],
        filename: &str,
        content_type: &str,
        folder: &str,
    ) -> Result<StoredFile, StorageError> {
        // Write under the prefixed folder, then report the logical path +
        // URL so the DB / editor content stays prefix-free and stable.
        let stored = self
            .inner
            .store_file(data, filename, content_type, &self.physical(folder))
            .await?;
        let logical_path = self.logical(&stored.path).to_string();
        let url = self.inner.get_public_url(&logical_path);
        Ok(StoredFile {
            id: stored.id,
            url,
            path: logical_path,
            size: stored.size,
            content_type: stored.content_type,
        })
    }

    async fn put_file(
        &self,
        data: &[u8],
        path: &str,
        content_type: &str,
    ) -> Result<StoredFile, StorageError> {
        let stored = self
            .inner
            .put_file(data, &self.physical(path), content_type)
            .await?;
        let logical_path = self.logical(&stored.path).to_string();
        let url = self.inner.get_public_url(&logical_path);
        Ok(StoredFile {
            id: stored.id,
            url,
            path: logical_path,
            size: stored.size,
            content_type: stored.content_type,
        })
    }

    async fn get_file(&self, path: &str) -> Result<Vec<u8>, StorageError> {
        self.inner.get_file(&self.physical(path)).await
    }

    async fn read(&self, path: &str, range: Option<ByteRange>) -> Result<ObjectRead, StorageError> {
        self.inner.read(&self.physical(path), range).await
    }

    async fn put_file_from_path(
        &self,
        local: &Path,
        path: &str,
        content_type: &str,
    ) -> Result<StoredFile, StorageError> {
        let stored = self
            .inner
            .put_file_from_path(local, &self.physical(path), content_type)
            .await?;
        let logical_path = self.logical(&stored.path).to_string();
        let url = self.inner.get_public_url(&logical_path);
        Ok(StoredFile {
            id: stored.id,
            url,
            path: logical_path,
            size: stored.size,
            content_type: stored.content_type,
        })
    }

    async fn get_file_to_path(&self, path: &str, local: &Path) -> Result<u64, StorageError> {
        self.inner
            .get_file_to_path(&self.physical(path), local)
            .await
    }

    async fn delete_file(&self, path: &str) -> Result<(), StorageError> {
        self.inner.delete_file(&self.physical(path)).await
    }

    async fn file_exists(&self, path: &str) -> Result<bool, StorageError> {
        self.inner.file_exists(&self.physical(path)).await
    }

    fn get_public_url(&self, path: &str) -> String {
        // URLs are always logical (unprefixed): the workspace lives in the
        // request context, not the URL.
        self.inner.get_public_url(self.logical(path))
    }

    async fn move_file(&self, from_path: &str, to_path: &str) -> Result<(), StorageError> {
        self.inner
            .move_file(&self.physical(from_path), &self.physical(to_path))
            .await
    }

    async fn delete_prefix(&self, prefix: &str) -> Result<usize, StorageError> {
        // The backend's own, so local storage removes the directory too.
        self.inner.delete_prefix(&self.physical(prefix)).await
    }

    async fn list_prefix(&self, prefix: &str) -> Result<Vec<String>, StorageError> {
        // List against the physical prefix, then strip it back to logical paths
        // so callers stay prefix-free (consistent with get_file/put_file).
        let physical = self.inner.list_prefix(&self.physical(prefix)).await?;
        Ok(physical
            .iter()
            .map(|p| self.logical(p).to_string())
            .collect())
    }
}

/// Storage factory to create storage instances based on configuration
pub fn create_storage(config: StorageConfig) -> Arc<dyn Storage> {
    match config {
        StorageConfig::Local { base_path } => {
            // `base_path` is the disk root (see `upload_dir`); the public URL
            // base is the app-relative `/uploads` the serve routes match.
            Arc::new(LocalStorage::new(base_path, "/uploads".to_string()))
        }
        StorageConfig::S3 {
            bucket,
            region,
            endpoint,
            access_key_id,
            secret_access_key,
            force_path_style,
        } => Arc::new(S3Storage::new(
            bucket,
            region,
            endpoint,
            access_key_id,
            secret_access_key,
            force_path_style,
            // Same app-relative base as local so the serve routes + frontend
            // URLs are identical regardless of backend.
            "/uploads".to_string(),
        )),
    }
}

/// Where local uploads live when nothing says otherwise: the container
/// image's upload volume (`compose.yaml` mounts `backend_uploads` here).
pub const DEFAULT_UPLOAD_DIR: &str = "/app/uploads";

/// The root of the local upload tree, from `NOSDESK_UPLOAD_DIR`, else the
/// legacy `UPLOAD_DIR`, else [`DEFAULT_UPLOAD_DIR`]. A value that is empty or
/// only whitespace counts as unset.
///
/// Pure so the precedence is testable without touching process env; read the
/// env through [`upload_dir`].
pub fn upload_dir_from(
    nosdesk_upload_dir: Option<&str>,
    legacy_upload_dir: Option<&str>,
) -> PathBuf {
    [nosdesk_upload_dir, legacy_upload_dir]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_UPLOAD_DIR))
}

/// The root of the local upload tree, read from the process env on every
/// call (see [`upload_dir_from`] for the precedence). Everything that touches
/// the local upload tree on disk resolves it here: the `local` storage
/// backend, the folders startup creates, backups, and the stale profile
/// image sweep. Not cached, because tests point it at their own folders.
pub fn upload_dir() -> PathBuf {
    upload_dir_from(
        std::env::var("NOSDESK_UPLOAD_DIR").ok().as_deref(),
        std::env::var("UPLOAD_DIR").ok().as_deref(),
    )
}

/// Whether the upload root comes from the legacy `UPLOAD_DIR` alone: it is
/// set and `NOSDESK_UPLOAD_DIR` is not (empty or whitespace counts as
/// unset, as in [`upload_dir_from`]). Startup warns then, so an install
/// that still uses the old name hears about the new one.
pub fn upload_dir_set_only_by_legacy_name(
    nosdesk_upload_dir: Option<&str>,
    legacy_upload_dir: Option<&str>,
) -> bool {
    let set = |v: Option<&str>| v.is_some_and(|v| !v.trim().is_empty());
    !set(nosdesk_upload_dir) && set(legacy_upload_dir)
}

/// [`upload_dir_set_only_by_legacy_name`], read from the process env.
pub fn upload_dir_uses_legacy_name() -> bool {
    upload_dir_set_only_by_legacy_name(
        std::env::var("NOSDESK_UPLOAD_DIR").ok().as_deref(),
        std::env::var("UPLOAD_DIR").ok().as_deref(),
    )
}

/// Process-wide base storage handle.
///
/// User profile images (avatars / banners / thumbnails) are GLOBAL, not
/// workspace-scoped: they're served from the base storage at logical
/// `users/...` paths (see `serve_public_file`) and the thumbnail
/// backfill keys them by user uuid alone. Several call sites that touch
/// those images aren't request handlers (the scheduled backfill sweep,
/// the CLI restore, the MS Graph importer) and so can't reach the
/// request-scoped `ScopedStorage` extractor. Rather than thread a
/// `Storage` argument through every one of them, the server installs the
/// configured backend here once at startup via [`set_process_storage`];
/// [`process_storage`] hands it back so image processing routes through
/// the same Local/S3 abstraction everywhere.
static PROCESS_STORAGE: std::sync::OnceLock<Arc<dyn Storage>> = std::sync::OnceLock::new();

/// Install the process-wide base storage. Called once from `main` after
/// the backend resolves its `StorageConfig`. Idempotent: a second call
/// is ignored (the first writer wins), which keeps tests that set it
/// from racing each other.
pub fn set_process_storage(storage: Arc<dyn Storage>) {
    let _ = PROCESS_STORAGE.set(storage);
}

/// The process-wide base storage. Falls back to building a fresh backend
/// from the environment when nothing was installed (CLI one-shots, unit
/// tests) so callers never get a None.
pub fn process_storage() -> Arc<dyn Storage> {
    PROCESS_STORAGE
        .get()
        .cloned()
        .unwrap_or_else(|| create_storage(get_storage_config()))
}

/// Get storage configuration from environment variables.
///
/// `local` (default) writes under [`upload_dir`] (`NOSDESK_UPLOAD_DIR`, else
/// the legacy `UPLOAD_DIR`, else `/app/uploads`). `s3` reads the env that
/// fly.io `fly storage create` (Tigris) sets, `BUCKET_NAME`,
/// `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_ENDPOINT_URL_S3`,
/// `AWS_REGION`, with `STORAGE_S3_*` overrides for other S3-compatible
/// stores. With no endpoint it is AWS S3 in `AWS_REGION`, which is then
/// required; it used to default to Tigris, which sent AWS credentials to the
/// wrong service and failed every upload. A misconfigured `STORAGE_TYPE` (or `s3` missing required env)
/// fails loudly at startup rather than silently swallowing uploads later.
pub fn get_storage_config() -> StorageConfig {
    match std::env::var("STORAGE_TYPE").as_deref() {
        Ok("local") | Err(_) => StorageConfig::Local {
            base_path: upload_dir().to_string_lossy().into_owned(),
        },
        Ok("s3") => {
            // Prefer the AWS_* / BUCKET_NAME names fly's Tigris integration
            // sets so the bucket "just works" on fly; fall back to
            // STORAGE_S3_* for self-hosters pointing at another S3 store.
            fn require(primary: &str, fallback: &str) -> String {
                std::env::var(primary)
                    .or_else(|_| std::env::var(fallback))
                    .unwrap_or_else(|_| {
                        panic!("STORAGE_TYPE=s3 requires {primary} (or {fallback}) to be set")
                    })
            }
            let endpoint = std::env::var("AWS_ENDPOINT_URL_S3")
                .or_else(|_| std::env::var("STORAGE_S3_ENDPOINT"))
                .ok()
                .filter(|e| !e.trim().is_empty());
            StorageConfig::S3 {
                bucket: require("BUCKET_NAME", "STORAGE_S3_BUCKET"),
                access_key_id: require("AWS_ACCESS_KEY_ID", "STORAGE_S3_ACCESS_KEY_ID"),
                secret_access_key: require("AWS_SECRET_ACCESS_KEY", "STORAGE_S3_SECRET_ACCESS_KEY"),
                endpoint: endpoint.clone(),
                region: std::env::var("AWS_REGION")
                    .or_else(|_| std::env::var("STORAGE_S3_REGION"))
                    .unwrap_or_else(|_| {
                        if endpoint.is_some() {
                            // S3-compatible stores (Tigris) accept any region.
                            "auto".to_string()
                        } else {
                            panic!("STORAGE_TYPE=s3 without AWS_ENDPOINT_URL_S3 is AWS S3 and requires AWS_REGION (or STORAGE_S3_REGION)")
                        }
                    }),
                force_path_style: matches!(
                    std::env::var("STORAGE_S3_FORCE_PATH_STYLE").as_deref(),
                    Ok("1" | "true" | "yes")
                ),
            }
        }
        Ok(other) => panic!("STORAGE_TYPE='{other}' is not supported. Use 'local' or 's3'.",),
    }
}

/// Reject logical storage paths that could escape the storage root:
/// any `.` or `..` path component, Windows separators, NUL bytes, or
/// empty components (from `//`). Legitimate keys are
/// `folder/sub/{uuid}_{name.ext}`, where dots only ever appear inside
/// a segment (e.g. `a.png`), never as a whole component.
pub(crate) fn is_safe_storage_path(path: &str) -> bool {
    if path.is_empty() || path.contains('\\') || path.contains('\0') {
        return false;
    }
    path.trim_start_matches('/')
        .split('/')
        .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// `path` if it is a safe storage path. Both backends check every path they
/// are given, so no name or key can reach outside the storage root (or out of
/// a workspace's prefix) whichever caller passes it.
fn checked_path(path: &str) -> Result<&str, StorageError> {
    if is_safe_storage_path(path) {
        Ok(path)
    } else {
        Err(StorageError::InvalidPath(path.to_string()))
    }
}

/// `prefix` as a non-empty, checked directory ending in `/`, for
/// [`Storage::delete_prefix`].
fn directory_prefix(prefix: &str) -> Result<String, StorageError> {
    let path = prefix.trim_matches('/');
    if path.is_empty() {
        return Err(StorageError::InvalidPath(prefix.to_string()));
    }
    Ok(format!("{}/", checked_path(path)?))
}

/// [`checked_path`] for a listing prefix, which may also be empty (everything)
/// or end in `/`.
fn checked_prefix(prefix: &str) -> Result<&str, StorageError> {
    let path = prefix.trim_end_matches('/');
    if path.trim_start_matches('/').is_empty() {
        return Ok(prefix);
    }
    checked_path(path).map(|_| prefix)
}

/// Who may cache a file [`serve_file_from_storage`] serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caching {
    /// Served without sign-in (profile photos, branding), so shared caches may
    /// keep it.
    Public,
    /// Served behind auth, so only the requesting browser may keep it.
    Private,
    /// Public, under a versioned name whose content never changes.
    Immutable,
}

impl Caching {
    fn cache_control(self) -> &'static str {
        match self {
            Self::Public => "public, max-age=3600",
            Self::Private => "private, max-age=3600",
            Self::Immutable => "public, max-age=31536000, immutable",
        }
    }
}

/// `inline`, named as uploaded: the stored name without the `{uuid}_` prefix
/// that `store_file` adds.
fn inline_disposition(stored_name: &str) -> ContentDisposition {
    let name = stored_name
        .split_once('_')
        .filter(|(prefix, rest)| !rest.is_empty() && Uuid::parse_str(prefix).is_ok())
        .map_or(stored_name, |(_, rest)| rest);
    named_disposition(name)
}

/// `inline` under `name`. The plain `filename` is ASCII with no control
/// characters, quotes or backslashes, for older clients; whenever that loses
/// anything, the exact name goes in `filename*` (RFC 6266, RFC 5987), which
/// percent-encodes it.
fn named_disposition(name: &str) -> ContentDisposition {
    let ascii: String = name
        .chars()
        .map(|c| {
            if c.is_ascii() && !c.is_ascii_control() && c != '"' && c != '\\' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let exact = ascii == name;
    let mut parameters = vec![DispositionParam::Filename(ascii)];
    if !exact {
        parameters.push(DispositionParam::FilenameExt(ExtendedValue {
            charset: Charset::Ext("UTF-8".to_string()),
            language_tag: None,
            value: name.as_bytes().to_vec(),
        }));
    }
    ContentDisposition {
        disposition: DispositionType::Inline,
        parameters,
    }
}

/// Serve a stored file from any backend, with byte ranges for PDF.js and media.
pub async fn serve_file_from_storage(
    storage: Arc<dyn Storage>,
    path: &str,
    req: &HttpRequest,
    caching: Caching,
) -> Result<HttpResponse, actix_web::Error> {
    serve_named_file_from_storage(storage, path, req, caching, None).await
}

/// [`serve_file_from_storage`], named `display_name` in `Content-Disposition`
/// when given (an attachment's name as uploaded), else after its stored name.
/// The name only labels the response; `path` alone finds the object.
pub async fn serve_named_file_from_storage(
    storage: Arc<dyn Storage>,
    path: &str,
    req: &HttpRequest,
    caching: Caching,
    display_name: Option<&str>,
) -> Result<HttpResponse, actix_web::Error> {
    // Serve routes use `{filename:.*}`, so the tail segment is fully
    // caller-controlled and can carry `../`. The backends refuse such a path
    // too; checking here answers it like any missing file.
    if !is_safe_storage_path(path) {
        warn!(path = %path, "rejected storage path with unsafe segments");
        return Err(crate::errors::not_found_error("File not found"));
    }

    // Extract filename from path for content type detection
    let filename = path.split('/').next_back().unwrap_or("file");

    let range = requested_range(req.headers().get(RANGE).and_then(|v| v.to_str().ok()));
    let object = match storage.read(path, range).await {
        Ok(object) => object,
        Err(StorageError::RangeNotSatisfiable { total }) => {
            return Ok(HttpResponse::RangeNotSatisfiable()
                .insert_header((ACCEPT_RANGES, "bytes"))
                .insert_header((CONTENT_RANGE, format!("bytes */{total}")))
                .finish());
        }
        Err(e) => {
            error!("Failed to get file from storage: {:?}", e);
            return Err(crate::errors::not_found_error("File not found"));
        }
    };

    // Determine content type based on file extension
    let content_type = get_content_type(filename);

    // A range read is a 206 naming the bytes it holds; the whole file is a 200.
    let mut response_builder = match object.range {
        Some((start, end)) => {
            let mut partial = HttpResponse::PartialContent();
            partial.insert_header((
                CONTENT_RANGE,
                format!("bytes {start}-{end}/{}", object.total),
            ));
            partial
        }
        None => HttpResponse::Ok(),
    };

    // No CORS headers here: the app is same-origin, the app-wide CORS layer
    // answers for its allowed origins, and the mobile app reads files through
    // its own proxy.
    response_builder
        .insert_header((CONTENT_TYPE, content_type))
        .insert_header((ACCEPT_RANGES, "bytes"))
        .insert_header((CACHE_CONTROL, caching.cache_control()))
        .insert_header(
            // Cleaned again here: a row written before names were cleaned on
            // upload (or by an import) may carry a path or control characters.
            display_name
                .and_then(crate::utils::file_validation::FileValidator::display_filename)
                .map_or_else(|| inline_disposition(filename), |n| named_disposition(&n)),
        );

    // Streamed, with `Content-Length` from the read.
    Ok(response_builder.body(object.into_body()))
}

/// The one range a `Range` header asks for, or `None` to send the whole file:
/// no header, a unit other than bytes, a malformed or inverted range, or more
/// than one range (multipart responses aren't served).
fn requested_range(header: Option<&str>) -> Option<ByteRange> {
    let (unit, spec) = header?.split_once('=')?;
    if !unit.trim().eq_ignore_ascii_case("bytes") || spec.contains(',') {
        return None;
    }
    let (first, last) = spec.trim().split_once('-')?;
    let number = |s: &str| {
        (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse::<u64>().ok())
            .flatten()
    };
    if first.is_empty() {
        return number(last).map(ByteRange::Suffix);
    }
    let start = number(first)?;
    let end = if last.is_empty() {
        None
    } else {
        Some(number(last).filter(|&end| end >= start)?)
    };
    Some(ByteRange::From { start, end })
}

/// Helper function to determine content type based on file extension
fn get_content_type(filename: &str) -> &'static str {
    let extension = filename.rsplit('.').next().unwrap_or("").to_lowercase();
    match extension.as_str() {
        "pdf" => "application/pdf",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        // Favicons are served with `X-Content-Type-Options: nosniff`, so an
        // octet-stream fallback here means the browser refuses to render them.
        "ico" => "image/x-icon",
        "mp4" => "video/mp4",
        // iPhone video and audio.
        "mov" => "video/quicktime",
        "m4v" => "video/x-m4v",
        "m4a" => "audio/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "txt" => "text/plain",
        "json" => "application/json",
        "xml" => "application/xml",
        "zip" => "application/zip",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_dir_prefers_nosdesk_upload_dir() {
        assert_eq!(
            upload_dir_from(Some("/srv/nosdesk"), Some("/legacy")),
            PathBuf::from("/srv/nosdesk")
        );
        assert_eq!(
            upload_dir_from(Some("/srv/nosdesk"), None),
            PathBuf::from("/srv/nosdesk")
        );
    }

    #[test]
    fn upload_dir_falls_back_to_legacy_upload_dir() {
        assert_eq!(
            upload_dir_from(None, Some("/legacy")),
            PathBuf::from("/legacy")
        );
        // An empty NOSDESK_UPLOAD_DIR (`NOSDESK_UPLOAD_DIR=` in an env file)
        // is unset, not the current directory.
        assert_eq!(
            upload_dir_from(Some("  "), Some("/legacy")),
            PathBuf::from("/legacy")
        );
    }

    #[test]
    fn upload_dir_defaults_to_the_container_volume() {
        assert_eq!(upload_dir_from(None, None), PathBuf::from("/app/uploads"));
        assert_eq!(
            upload_dir_from(Some(""), Some(" ")),
            PathBuf::from(DEFAULT_UPLOAD_DIR)
        );
    }

    #[test]
    fn upload_dir_trims_the_value() {
        assert_eq!(
            upload_dir_from(Some(" /srv/nosdesk \n"), None),
            PathBuf::from("/srv/nosdesk")
        );
    }

    #[test]
    fn only_the_legacy_name_alone_is_flagged() {
        assert!(upload_dir_set_only_by_legacy_name(None, Some("/legacy")));
        assert!(upload_dir_set_only_by_legacy_name(
            Some(" "),
            Some("/legacy")
        ));
        assert!(!upload_dir_set_only_by_legacy_name(
            Some("/srv/nosdesk"),
            Some("/legacy")
        ));
        assert!(!upload_dir_set_only_by_legacy_name(
            Some("/srv/nosdesk"),
            None
        ));
        assert!(!upload_dir_set_only_by_legacy_name(None, None));
        assert!(!upload_dir_set_only_by_legacy_name(None, Some("")));
    }

    // ── get_content_type ─────────────────────────────────────────

    #[test]
    fn content_type_for_common_formats() {
        assert_eq!(get_content_type("photo.jpg"), "image/jpeg");
        assert_eq!(get_content_type("photo.jpeg"), "image/jpeg");
        assert_eq!(get_content_type("photo.png"), "image/png");
        assert_eq!(get_content_type("photo.gif"), "image/gif");
        assert_eq!(get_content_type("photo.webp"), "image/webp");
        assert_eq!(get_content_type("photo.svg"), "image/svg+xml");
        // Branding favicons: nosniff makes the octet-stream fallback fatal.
        assert_eq!(get_content_type("favicon.ico"), "image/x-icon");
        assert_eq!(get_content_type("doc.pdf"), "application/pdf");
        assert_eq!(get_content_type("data.json"), "application/json");
        assert_eq!(get_content_type("archive.zip"), "application/zip");
        // iPhone video and audio play rather than download.
        assert_eq!(get_content_type("IMG_0001.MOV"), "video/quicktime");
        assert_eq!(get_content_type("clip.m4v"), "video/x-m4v");
        assert_eq!(get_content_type("memo.m4a"), "audio/mp4");
    }

    // ── Ranges ───────────────────────────────────────────────────

    #[test]
    fn requested_range_reads_one_byte_range() {
        let from = |start, end| Some(ByteRange::From { start, end });
        assert_eq!(requested_range(Some("bytes=0-1")), from(0, Some(1)));
        assert_eq!(requested_range(Some("bytes=100-")), from(100, None));
        assert_eq!(requested_range(Some("bytes=5-5")), from(5, Some(5)));
        assert_eq!(
            requested_range(Some("bytes=-500")),
            Some(ByteRange::Suffix(500))
        );
        assert_eq!(
            requested_range(Some("bytes=-0")),
            Some(ByteRange::Suffix(0))
        );
        // A start past the end parses; resolving it against the length refuses it.
        assert_eq!(requested_range(Some("bytes=999999-")), from(999_999, None));
        assert_eq!(requested_range(Some("Bytes=0-1")), from(0, Some(1)));
    }

    #[test]
    fn requested_range_ignores_what_it_cannot_serve() {
        for header in [
            None,
            Some(""),
            Some("bytes="),
            Some("bytes=-"),
            Some("bytes=abc"),
            Some("bytes=1-abc"),
            Some("bytes=+1-2"),
            Some("bytes=0x1-2"),
            Some("bytes=5-2"),
            Some("bytes=0-1,3-4"),
            Some("bytes=0-1, -5"),
            Some("items=0-1"),
            Some("0-1"),
            Some("bytes=99999999999999999999999-"),
        ] {
            assert_eq!(requested_range(header), None, "{header:?}");
        }
    }

    #[test]
    fn resolve_range_clamps_or_refuses() {
        let from = |start, end| Some(ByteRange::From { start, end });
        let unsatisfiable = |r: Result<Option<(u64, u64)>, StorageError>| {
            matches!(r, Err(StorageError::RangeNotSatisfiable { total: 1000 }))
        };
        assert_eq!(resolve_range(None, 1000).unwrap(), None);
        assert_eq!(resolve_range(from(0, Some(1)), 1000).unwrap(), Some((0, 1)));
        assert_eq!(
            resolve_range(from(100, None), 1000).unwrap(),
            Some((100, 999))
        );
        assert_eq!(
            resolve_range(from(990, Some(5000)), 1000).unwrap(),
            Some((990, 999))
        );
        assert_eq!(
            resolve_range(from(999, None), 1000).unwrap(),
            Some((999, 999))
        );
        assert_eq!(
            resolve_range(Some(ByteRange::Suffix(500)), 1000).unwrap(),
            Some((500, 999))
        );
        assert_eq!(
            resolve_range(Some(ByteRange::Suffix(5000)), 1000).unwrap(),
            Some((0, 999))
        );
        // Inverted: the whole object, as S3 answers it.
        assert_eq!(resolve_range(from(5, Some(2)), 1000).unwrap(), None);
        assert!(unsatisfiable(resolve_range(from(1000, None), 1000)));
        assert!(unsatisfiable(resolve_range(from(1000, Some(2000)), 1000)));
        assert!(unsatisfiable(resolve_range(
            Some(ByteRange::Suffix(0)),
            1000
        )));
        // An empty object has no bytes to range over.
        for range in [from(0, None), from(0, Some(0)), Some(ByteRange::Suffix(5))] {
            assert!(matches!(
                resolve_range(range, 0),
                Err(StorageError::RangeNotSatisfiable { total: 0 })
            ));
        }
        assert_eq!(resolve_range(None, 0).unwrap(), None);
    }

    #[test]
    fn s3_range_header_names_each_kind_of_range() {
        assert_eq!(
            s3_range_header(ByteRange::From {
                start: 0,
                end: Some(1)
            }),
            "bytes=0-1"
        );
        assert_eq!(
            s3_range_header(ByteRange::From {
                start: 100,
                end: None
            }),
            "bytes=100-"
        );
        assert_eq!(s3_range_header(ByteRange::Suffix(500)), "bytes=-500");
    }

    #[test]
    fn content_range_gives_the_span_and_total() {
        assert_eq!(parse_content_range("bytes 0-1/1000"), Some((0, 1, 1000)));
        assert_eq!(
            parse_content_range("bytes 500-999/1000"),
            Some((500, 999, 1000))
        );
        assert_eq!(parse_content_range("bytes */1000"), None);
        assert_eq!(parse_content_range("bytes 0-1/*"), None);
        assert_eq!(parse_content_range("0-1/1000"), None);
    }

    async fn collect(object: ObjectRead) -> Vec<u8> {
        use futures::TryStreamExt;
        object
            .body
            .try_fold(Vec::new(), |mut acc, chunk| async move {
                acc.extend_from_slice(&chunk);
                Ok(acc)
            })
            .await
            .unwrap()
    }

    /// The local backend streams the file in chunks, exactly the bytes a range
    /// names, and refuses a start past the end with the length.
    #[tokio::test]
    async fn local_read_streams_the_range() {
        let dir = tempfile::tempdir().unwrap();
        let base: Arc<dyn Storage> = Arc::new(LocalStorage::new(
            dir.path().to_string_lossy().into_owned(),
            "/uploads".into(),
        ));
        let scoped = WorkspaceScopedStorage::arc(base, 4);
        let data: Vec<u8> = (0..200_000u32).map(|i| (i * 31 % 251) as u8).collect();
        scoped
            .put_file(&data, "tickets/1/clip.mov", "video/quicktime")
            .await
            .unwrap();

        let whole = scoped.read("tickets/1/clip.mov", None).await.unwrap();
        assert_eq!(
            (whole.total, whole.range, whole.body_len()),
            (200_000, None, 200_000)
        );
        let chunks: Vec<Bytes> = futures::TryStreamExt::try_collect(whole.body)
            .await
            .unwrap();
        assert!(chunks.len() > 1, "streamed, not read whole");
        assert_eq!(chunks.concat(), data);

        let cases = [
            (
                ByteRange::From {
                    start: 0,
                    end: Some(1),
                },
                0,
                1,
            ),
            (
                ByteRange::From {
                    start: 70_000,
                    end: None,
                },
                70_000,
                199_999,
            ),
            (
                ByteRange::From {
                    start: 10,
                    end: Some(900_000),
                },
                10,
                199_999,
            ),
            (ByteRange::Suffix(500), 199_500, 199_999),
        ];
        for (range, start, end) in cases {
            let part = scoped
                .read("tickets/1/clip.mov", Some(range))
                .await
                .unwrap();
            assert_eq!(part.range, Some((start, end)), "{range:?}");
            assert_eq!(part.body_len(), end - start + 1);
            assert_eq!(
                collect(part).await,
                data[start as usize..=end as usize],
                "{range:?}"
            );
        }
        assert!(matches!(
            scoped
                .read(
                    "tickets/1/clip.mov",
                    Some(ByteRange::From {
                        start: 200_000,
                        end: None
                    })
                )
                .await,
            Err(StorageError::RangeNotSatisfiable { total: 200_000 })
        ));
        // Missing files and directories are not found; the prefix stays.
        for path in [
            "tickets/1/missing.mov",
            "tickets/1",
            "../ws/4/tickets/1/clip.mov",
        ] {
            assert!(
                matches!(
                    scoped.read(path, None).await,
                    Err(StorageError::NotFound(_) | StorageError::InvalidPath(_))
                ),
                "{path}"
            );
        }
    }

    // ── inline_disposition ───────────────────────────────────────

    #[test]
    fn disposition_names_the_file_as_uploaded() {
        assert_eq!(
            inline_disposition("019eb4e2-dbaa-75e5-9eb2-aa3dc7d8a7cb_report.pdf").to_string(),
            "inline; filename=\"report.pdf\""
        );
        // Not an upload prefix: the stored name is the name.
        assert_eq!(
            inline_disposition("logo_1699999999.png").to_string(),
            "inline; filename=\"logo_1699999999.png\""
        );
    }

    #[test]
    fn disposition_encodes_non_ascii_names() {
        assert_eq!(
            inline_disposition("019eb4e2-dbaa-75e5-9eb2-aa3dc7d8a7cb_résumé.pdf").to_string(),
            "inline; filename=\"r_sum_.pdf\"; filename*=UTF-8''r%C3%A9sum%C3%A9.pdf"
        );
    }

    #[test]
    fn disposition_carries_a_display_name_exactly() {
        assert_eq!(
            named_disposition("Q3 report (final).pdf").to_string(),
            "inline; filename=\"Q3 report (final).pdf\""
        );
        // Quotes and backslashes leave the plain name; the exact one is encoded.
        assert_eq!(
            named_disposition("say \"hi\"\\x.txt").to_string(),
            "inline; filename=\"say _hi__x.txt\"; filename*=UTF-8''say%20%22hi%22%5Cx.txt"
        );
        // A control character never reaches the header raw.
        let header = named_disposition("a\r\nb.txt").to_string();
        assert!(!header.contains('\r') && !header.contains('\n'));
    }

    #[test]
    fn content_type_case_insensitive() {
        assert_eq!(get_content_type("photo.JPG"), "image/jpeg");
        assert_eq!(get_content_type("doc.PDF"), "application/pdf");
    }

    #[test]
    fn content_type_unknown_returns_octet_stream() {
        assert_eq!(get_content_type("file.xyz"), "application/octet-stream");
        assert_eq!(get_content_type("noext"), "application/octet-stream");
    }

    // ── is_safe_storage_path ─────────────────────────────────────

    #[test]
    fn safe_storage_paths_accepted() {
        assert!(is_safe_storage_path("assets/12/media/uuid_photo.png"));
        assert!(is_safe_storage_path("tickets/5/notes/a.b.c.png"));
        assert!(is_safe_storage_path("/leading/slash/ok.png"));
        // A `..` inside a segment is not a parent-dir component.
        assert!(is_safe_storage_path("assets/1/media/foo..bar.png"));
    }

    #[test]
    fn traversal_storage_paths_rejected() {
        assert!(!is_safe_storage_path("assets/1/media/../../../etc/passwd"));
        assert!(!is_safe_storage_path("../secret"));
        assert!(!is_safe_storage_path("a/./b"));
        assert!(!is_safe_storage_path("a//b"));
        assert!(!is_safe_storage_path("a\\..\\b"));
        assert!(!is_safe_storage_path(""));
    }

    // ── LocalStorage path handling ───────────────────────────────

    #[test]
    fn full_path_joins_correctly() {
        let storage = LocalStorage::new("/app/uploads".into(), "/uploads".into());
        assert_eq!(
            storage.full_path("tickets/file.pdf").unwrap(),
            "/app/uploads/tickets/file.pdf"
        );
    }

    #[test]
    fn full_path_handles_extra_slashes() {
        let storage = LocalStorage::new("/app/uploads/".into(), "/uploads".into());
        assert_eq!(
            storage.full_path("/tickets/file.pdf").unwrap(),
            "/app/uploads/tickets/file.pdf"
        );
    }

    #[test]
    fn full_path_refuses_a_path_that_leaves_the_root() {
        let storage = LocalStorage::new("/app/uploads".into(), "/uploads".into());
        for path in [
            "../app.db",
            "tickets/../../x",
            "tickets/./x",
            "a//b",
            "a\\b",
            "",
        ] {
            assert!(
                matches!(storage.full_path(path), Err(StorageError::InvalidPath(_))),
                "{path:?}"
            );
        }
    }

    #[test]
    fn checked_prefix_allows_the_root_and_a_trailing_slash() {
        for prefix in ["", "/", "ws/1/", "ws/1/tickets"] {
            assert!(checked_prefix(prefix).is_ok(), "{prefix:?}");
        }
        for prefix in ["../", "ws/1/../2/", "ws//1/"] {
            assert!(checked_prefix(prefix).is_err(), "{prefix:?}");
        }
    }

    /// `delete_prefix` empties one directory, never a sibling sharing its
    /// prefix (`ws/1` versus `ws/10`), and refuses an empty or escaping prefix.
    #[tokio::test]
    async fn delete_prefix_empties_one_directory_only() {
        let dir = tempfile::tempdir().unwrap();
        let local = LocalStorage::new(dir.path().to_string_lossy().into_owned(), "/uploads".into());
        for path in [
            "ws/1/tickets/5/a.txt",
            "ws/1/temp/b.txt",
            "ws/10/tickets/c.txt",
        ] {
            local.put_file(b"x", path, "text/plain").await.unwrap();
        }

        assert_eq!(local.delete_prefix("ws/1").await.unwrap(), 2);
        assert!(!dir.path().join("ws/1").exists());
        assert_eq!(
            local.list_prefix("").await.unwrap(),
            vec!["ws/10/tickets/c.txt".to_string()]
        );
        assert_eq!(
            local.delete_prefix("ws/1/").await.unwrap(),
            0,
            "already gone"
        );
        for prefix in ["", "/", "../", "ws/../"] {
            assert!(
                matches!(
                    local.delete_prefix(prefix).await,
                    Err(StorageError::InvalidPath(_))
                ),
                "{prefix:?}"
            );
        }
        assert!(dir.path().join("ws/10/tickets/c.txt").exists());
    }

    /// A file stored from disk gets the key `store_file` gives bytes, inside
    /// the workspace's prefix, with the mode a new file gets rather than the
    /// spool file's 0600, and nothing left beside it.
    #[tokio::test]
    async fn store_file_from_path_keeps_the_store_file_key() {
        let dir = tempfile::tempdir().unwrap();
        let base: Arc<dyn Storage> = Arc::new(LocalStorage::new(
            dir.path().to_string_lossy().into_owned(),
            "/uploads".into(),
        ));
        let scoped = WorkspaceScopedStorage::arc(base, 3);
        let spooled = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(spooled.path(), b"%PDF-1.7").unwrap();

        let from_path = scoped
            .store_file_from_path(spooled.path(), "report.pdf", "application/pdf", "temp")
            .await
            .unwrap();
        let from_bytes = scoped
            .store_file(b"%PDF-1.7", "report.pdf", "application/pdf", "temp")
            .await
            .unwrap();
        for stored in [&from_path, &from_bytes] {
            let id = stored
                .id
                .strip_suffix("_report.pdf")
                .expect("{uuid}_{name}");
            assert!(Uuid::parse_str(id).is_ok(), "{id}");
            assert_eq!(stored.path, format!("temp/{}", stored.id));
            assert_eq!(stored.url, format!("/uploads/temp/{}", stored.id));
            assert_eq!(stored.size, 8);
            assert_eq!(stored.content_type, "application/pdf");
        }
        let on_disk = dir.path().join("ws/3").join(&from_path.path);
        assert_eq!(std::fs::read(&on_disk).unwrap(), b"%PDF-1.7");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
            assert_eq!(
                mode(&on_disk),
                mode(&dir.path().join("ws/3").join(&from_bytes.path))
            );
        }
        assert_eq!(
            std::fs::read_dir(dir.path().join("ws/3/temp"))
                .unwrap()
                .count(),
            2
        );
    }

    /// Every write, move, read and delete stays inside the root, whatever name
    /// or path the caller passes; legitimate nested paths still work.
    #[tokio::test]
    async fn local_storage_never_reaches_outside_its_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("uploads");
        let local: Arc<dyn Storage> = Arc::new(LocalStorage::new(
            root.to_string_lossy().into_owned(),
            "/uploads".into(),
        ));
        let invalid =
            |result: Result<(), StorageError>| matches!(result, Err(StorageError::InvalidPath(_)));

        // A name with its own `..` components, under a folder.
        let stored = local
            .store_file(b"x", "/../../../../outside.txt", "text/plain", "tickets/1")
            .await
            .map(|_| ());
        assert!(invalid(stored));
        let put = local
            .put_file(b"x", "tickets/../../outside.txt", "text/plain")
            .await
            .map(|_| ());
        assert!(invalid(put));
        // A workspace's prefix can't be left for another's either.
        let scoped = WorkspaceScopedStorage::arc(local.clone(), 1);
        let put = scoped
            .put_file(b"x", "../2/tickets/a.txt", "text/plain")
            .await
            .map(|_| ());
        assert!(invalid(put));
        assert!(invalid(
            local.move_file("tickets/a.txt", "../outside.txt").await
        ));
        assert!(invalid(local.get_file("../outside.txt").await.map(|_| ())));
        assert!(invalid(
            local.delete_file("tickets/../../outside.txt").await
        ));
        assert!(invalid(
            local.file_exists("../outside.txt").await.map(|_| ())
        ));

        let stray: Vec<_> = walkdir::WalkDir::new(dir.path())
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file() && !e.path().starts_with(&root))
            .collect();
        assert!(stray.is_empty(), "written outside the root: {stray:?}");

        scoped
            .put_file(b"ok", "tickets/5/a.txt", "text/plain")
            .await
            .unwrap();
        assert_eq!(scoped.get_file("tickets/5/a.txt").await.unwrap(), b"ok");
        assert_eq!(
            local.list_prefix("").await.unwrap(),
            vec!["ws/1/tickets/5/a.txt".to_string()]
        );
        assert_eq!(
            scoped.list_prefix("").await.unwrap(),
            vec!["tickets/5/a.txt".to_string()]
        );
    }

    #[test]
    fn get_public_url_joins_correctly() {
        let storage = LocalStorage::new("/app/uploads".into(), "/uploads".into());
        assert_eq!(
            storage.get_public_url("tickets/file.pdf"),
            "/uploads/tickets/file.pdf"
        );
    }

    #[test]
    fn get_public_url_handles_extra_slashes() {
        let storage = LocalStorage::new("/app/uploads".into(), "/uploads/".into());
        assert_eq!(
            storage.get_public_url("/tickets/file.pdf"),
            "/uploads/tickets/file.pdf"
        );
    }

    // ── S3Storage URL invariant ──────────────────────────────────
    // The S3 backend must produce the SAME app-relative public URLs as
    // local, that is what keeps the serve routes + frontend URLs identical
    // regardless of backend (the app proxies serving via get_file). new()
    // only builds an aws client config; no network call happens here.

    // ── WorkspaceScopedStorage ───────────────────────────────────
    // An in-memory backend lets us assert the physical keys the wrapper
    // writes vs the logical paths/URLs it reports, plus cross-workspace
    // isolation, without touching disk or S3.

    use std::collections::HashMap;
    use std::sync::Mutex;

    struct FakeStorage {
        files: Mutex<HashMap<String, Vec<u8>>>,
    }

    impl FakeStorage {
        fn new() -> Self {
            Self {
                files: Mutex::new(HashMap::new()),
            }
        }
        fn seed(&self, key: &str, data: &[u8]) {
            self.files
                .lock()
                .unwrap()
                .insert(key.to_string(), data.to_vec());
        }
        fn keys(&self) -> Vec<String> {
            let mut k: Vec<String> = self.files.lock().unwrap().keys().cloned().collect();
            k.sort();
            k
        }
    }

    #[async_trait]
    impl Storage for FakeStorage {
        async fn store_file(
            &self,
            data: &[u8],
            filename: &str,
            content_type: &str,
            folder: &str,
        ) -> Result<StoredFile, StorageError> {
            // Deterministic key (no uuid) so tests can assert on it.
            let key = format!("{}/{}", folder.trim_end_matches('/'), filename);
            self.files
                .lock()
                .unwrap()
                .insert(key.clone(), data.to_vec());
            Ok(StoredFile {
                id: filename.to_string(),
                url: self.get_public_url(&key),
                path: key,
                size: data.len() as u64,
                content_type: content_type.to_string(),
            })
        }
        async fn put_file(
            &self,
            data: &[u8],
            path: &str,
            content_type: &str,
        ) -> Result<StoredFile, StorageError> {
            let key = path.trim_start_matches('/').to_string();
            self.files
                .lock()
                .unwrap()
                .insert(key.clone(), data.to_vec());
            Ok(StoredFile {
                id: key.clone(),
                url: self.get_public_url(&key),
                path: key,
                size: data.len() as u64,
                content_type: content_type.to_string(),
            })
        }
        async fn get_file(&self, path: &str) -> Result<Vec<u8>, StorageError> {
            self.files
                .lock()
                .unwrap()
                .get(path)
                .cloned()
                .ok_or_else(|| StorageError::NotFound(path.to_string()))
        }
        async fn delete_file(&self, path: &str) -> Result<(), StorageError> {
            self.files.lock().unwrap().remove(path);
            Ok(())
        }
        async fn file_exists(&self, path: &str) -> Result<bool, StorageError> {
            Ok(self.files.lock().unwrap().contains_key(path))
        }
        fn get_public_url(&self, path: &str) -> String {
            format!("/uploads/{}", path.trim_start_matches('/'))
        }
        async fn move_file(&self, from: &str, to: &str) -> Result<(), StorageError> {
            let mut files = self.files.lock().unwrap();
            let data = files
                .remove(from)
                .ok_or_else(|| StorageError::NotFound(from.to_string()))?;
            files.insert(to.to_string(), data);
            Ok(())
        }
        async fn list_prefix(&self, prefix: &str) -> Result<Vec<String>, StorageError> {
            let prefix = prefix.trim_start_matches('/');
            let mut out: Vec<String> = self
                .files
                .lock()
                .unwrap()
                .keys()
                .filter(|k| k.starts_with(prefix))
                .cloned()
                .collect();
            out.sort();
            Ok(out)
        }
    }

    #[actix_rt::test]
    async fn scoped_list_prefix_returns_logical_paths() {
        let fake = Arc::new(FakeStorage::new());
        let scoped = WorkspaceScopedStorage::new(fake.clone(), 7);
        scoped
            .put_file(b"a", "tickets/5/a.png", "image/png")
            .await
            .unwrap();
        scoped
            .put_file(b"b", "assets/b.png", "image/png")
            .await
            .unwrap();
        // A different workspace's file must not appear.
        fake.seed("ws/9/other.png", b"x");

        let mut listed = scoped.list_prefix("").await.unwrap();
        listed.sort();
        assert_eq!(listed, vec!["assets/b.png", "tickets/5/a.png"]);
    }

    #[actix_rt::test]
    async fn scoped_store_writes_prefixed_key_but_reports_logical_path_and_url() {
        let fake = Arc::new(FakeStorage::new());
        let scoped = WorkspaceScopedStorage::new(fake.clone(), 7);

        let stored = scoped
            .store_file(b"hi", "a.png", "image/png", "tickets/5/notes")
            .await
            .unwrap();

        // Physical key is workspace-prefixed...
        assert_eq!(fake.keys(), vec!["ws/7/tickets/5/notes/a.png"]);
        // ...but the reported path + URL are logical (stable, unprefixed).
        assert_eq!(stored.path, "tickets/5/notes/a.png");
        assert_eq!(stored.url, "/uploads/tickets/5/notes/a.png");
    }

    #[actix_rt::test]
    async fn scoped_get_reads_prefixed_key() {
        let fake = Arc::new(FakeStorage::new());
        let scoped = WorkspaceScopedStorage::new(fake.clone(), 7);

        fake.seed("ws/7/tickets/5/x.pdf", b"new");
        assert_eq!(scoped.get_file("tickets/5/x.pdf").await.unwrap(), b"new");
    }

    /// The default `read`, which buffers, slices the same way the backends
    /// stream, through the workspace's prefix.
    #[actix_rt::test]
    async fn scoped_read_uses_the_prefix_and_the_default_slices() {
        let fake = Arc::new(FakeStorage::new());
        fake.seed("ws/7/tickets/5/x.pdf", b"0123456789");
        let scoped = WorkspaceScopedStorage::new(fake.clone(), 7);
        let part = scoped
            .read("tickets/5/x.pdf", Some(ByteRange::Suffix(3)))
            .await
            .unwrap();
        assert_eq!((part.total, part.range), (10, Some((7, 9))));
        assert_eq!(collect(part).await, b"789");
        assert!(matches!(
            WorkspaceScopedStorage::new(fake, 8)
                .read("tickets/5/x.pdf", None)
                .await,
            Err(StorageError::NotFound(_))
        ));
    }

    #[actix_rt::test]
    async fn scoped_get_is_isolated_across_workspaces() {
        let fake = Arc::new(FakeStorage::new());
        fake.seed("ws/1/tickets/5/secret.pdf", b"ws1-secret");

        // Workspace 2 resolves to ws/2/..., so it cannot read workspace 1's
        // object.
        let ws2 = WorkspaceScopedStorage::new(fake.clone(), 2);
        assert!(matches!(
            ws2.get_file("tickets/5/secret.pdf").await,
            Err(StorageError::NotFound(_))
        ));

        // Workspace 1 reads its own object.
        let ws1 = WorkspaceScopedStorage::new(fake.clone(), 1);
        assert_eq!(
            ws1.get_file("tickets/5/secret.pdf").await.unwrap(),
            b"ws1-secret"
        );
    }

    #[actix_rt::test]
    async fn scoped_move_prefixes_both_ends() {
        let fake = Arc::new(FakeStorage::new());
        let scoped = WorkspaceScopedStorage::new(fake.clone(), 3);
        fake.seed("ws/3/temp/a.png", b"d");
        scoped
            .move_file("temp/a.png", "tickets/5/a.png")
            .await
            .unwrap();
        assert_eq!(fake.keys(), vec!["ws/3/tickets/5/a.png"]);
    }

    #[actix_rt::test]
    async fn scoped_public_url_is_always_logical() {
        let fake = Arc::new(FakeStorage::new());
        let scoped = WorkspaceScopedStorage::new(fake, 7);
        // Whether handed a logical or an already-physical path, the URL is
        // the stable logical /uploads/... form.
        assert_eq!(
            scoped.get_public_url("tickets/5/a.png"),
            "/uploads/tickets/5/a.png"
        );
        assert_eq!(
            scoped.get_public_url("ws/7/tickets/5/a.png"),
            "/uploads/tickets/5/a.png"
        );
    }

    #[test]
    fn s3_public_url_matches_local_proxy_path() {
        let s3 = S3Storage::new(
            "bucket".into(),
            "auto".into(),
            Some("https://fly.storage.tigris.dev".into()),
            "ak".into(),
            "sk".into(),
            false,
            "/uploads".into(),
        );
        let local = LocalStorage::new("/app/uploads".into(), "/uploads".into());
        for key in ["users/avatars/x.png", "/tickets/file.pdf"] {
            assert_eq!(s3.get_public_url(key), local.get_public_url(key));
        }
        assert_eq!(
            s3.get_public_url("users/avatars/x.png"),
            "/uploads/users/avatars/x.png"
        );
    }
}

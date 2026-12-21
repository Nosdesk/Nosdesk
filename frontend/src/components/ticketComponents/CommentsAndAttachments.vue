<script setup lang="ts">
import ActorViaLabel from '@/components/common/ActorViaLabel.vue';
import { formatDate, formatDateTime } from '@nosdesk/core/utils/dateUtils';
import { personName } from '@nosdesk/core/utils/personName';
import { htmlHasText, htmlText } from '@nosdesk/core/utils/inertHtml';
import { computed, onBeforeUnmount, ref, watch } from "vue";
import { useFluent } from 'fluent-vue';
import UserAvatar from "@/components/UserAvatar.vue";
import VoiceRecorder from "@/components/ticketComponents/VoiceRecorder.vue";
import AttachmentPreview from "@/components/ticketComponents/AttachmentPreview.vue";
import SectionCard from "@/components/common/SectionCard.vue";
import Icon from "@/components/common/Icon.vue";
import DownloadLink from "@/components/common/DownloadLink.vue";
import Button from "@/components/common/Button.vue";
import Spinner from "@/components/common/Spinner.vue";
import SimpleEditor from "@/components/common/SimpleEditor.vue";
import { referencedTicketIds } from "@/components/editor/ticketLinkPlugin";
import * as pool from "@nosdesk/core/sync/pool";
import type { SyncTicket } from "@/sync/stores/tickets";
import { ticketNumber } from "@/utils/ticketNumbers";
import { importedAuthor } from "@/utils/importedAuthor";
import { numberForTicketId } from "@/composables/useTicketNumberLookup";
import MarkdownRenderer from "@/components/common/MarkdownRenderer.vue";
import CommentContent from "@/components/ticketComponents/CommentContent.vue";
import { sanitiseHtml } from "@/composables/useSanitise";
import CannedResponsePicker from "@/components/ticketComponents/CannedResponsePicker.vue";
import { useMobileDetection } from "@/composables/useMobileDetection";
import { useTextScale } from "@/composables/useTextScale";
import { replyFieldLines } from "@/utils/textScale";
import uploadService from "@/services/uploadService";
import { resendClientId, useTicketDraftsStore } from "@nosdesk/core/stores/ticketDrafts";
import { useTicketUiStore, type StagedAttachment } from "@nosdesk/core/stores/ticketUi";
import { useToastStore } from "@nosdesk/core/stores/toast";
import {
    disallowedFiles,
    formatUploadLimitMb,
    oversizeFiles,
    uploadLimitBytes,
} from "@nosdesk/core/services/uploadLimits";

// Local re-export of the canonical types so this component can use
// them without churn through every consumer.
import type { CommentWithAttachments } from '@nosdesk/core/types/comment';

const fluent = useFluent();
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args);

const props = defineProps<{
    comments: CommentWithAttachments[];
    currentUser: string;
    /** Workspace admin: the saved-replies picker links to the catalogue. */
    canManageSavedReplies?: boolean;
    /** Ticket id, required for the comment composer's draft to
     *  persist across navigation and refresh (via
     *  `useTicketDraftsStore`). When undefined the composer falls
     *  back to local refs and drafts evaporate on unmount, used
     *  by the rare callers that mount this composer outside a
     *  ticket context. */
    ticketId?: number;
    recentlyAddedCommentIds?: Set<number>;
    /** When true the composer is disabled (merged tickets are
     *  terminal and read-only). Existing comments still render. */
    readonly?: boolean;
    /** Tickets already linked to this one. A posted comment that mentions
     *  another ticket offers to link it unless it is already here. */
    linkedTicketIds?: number[];
    /** Optional template context for the canned-response picker —
        `{{ticket_id}}`, `{{customer_name}}` etc. substitute at
        insert time. Omit when the composer isn't on a ticket. */
    templateVars?: {
        ticket_id?: number | string;
        ticket_title?: string;
        customer_name?: string;
        tech_name?: string;
        app_name?: string;
    };
}>();

const fileInputRef = ref<HTMLInputElement | null>(null);
const showRecordingInterface = ref(false);
const isDraggingFile = ref(false);
const conversionMessage = ref<string | null>(null);

// Composer state lives in Pinia stores keyed by ticket id so it
// survives nav-away/back and (for the text draft) survives refresh.
// Local fallback refs cover the no-ticket case and keep TypeScript
// happy when `ticketId` is undefined.
const draftsStore = useTicketDraftsStore();
const uiStore = useTicketUiStore();

const localContent = ref<string>("");
const localIsInternal = ref<boolean>(false);

const newCommentContent = computed<string>({
    get: () =>
        props.ticketId !== undefined
            ? draftsStore.getDraft(props.ticketId).content
            : localContent.value,
    set: (value) => {
        if (props.ticketId !== undefined) {
            const current = draftsStore.getDraft(props.ticketId);
            draftsStore.setDraft(props.ticketId, { ...current, content: value });
        } else {
            localContent.value = value;
        }
    },
});

// Internal notes are tech-to-tech: hidden from requesters and not
// relayed back through the originating channel. Defaults off so the
// common path (public reply) stays the single-click case.
const isInternal = computed<boolean>({
    get: () =>
        props.ticketId !== undefined
            ? draftsStore.getDraft(props.ticketId).isInternal
            : localIsInternal.value,
    set: (value) => {
        if (props.ticketId !== undefined) {
            const current = draftsStore.getDraft(props.ticketId);
            draftsStore.setDraft(props.ticketId, { ...current, isInternal: value });
        } else {
            localIsInternal.value = value;
        }
    },
});

// Staged files live in `useTicketUiStore`, which uploads each one as it is
// staged. Without a ticket they go under a key of this composer's own (ticket
// ids are positive) and are dropped with it.
const localStageKey = -Math.floor(Math.random() * 1e9) - 1;
const stageKey = computed<number>(() => props.ticketId ?? localStageKey);
const newAttachments = computed<StagedAttachment[]>(() =>
    uiStore.getAttachments(stageKey.value),
);
onBeforeUnmount(() => {
    if (props.ticketId === undefined) uiStore.clearAttachments(localStageKey);
});

// Every staged file has uploaded. Send waits for this: the reply goes out
// with the uploaded ids, so a file still uploading or one that failed holds
// it until the upload finishes, is retried or the file is removed.
const uploadsPending = computed(() =>
    newAttachments.value.some((a) => a.status === "queued" || a.status === "uploading"),
);
const uploadsFailed = computed(() =>
    newAttachments.value.some((a) => a.status === "failed"),
);

const removeStaged = (entry: StagedAttachment) =>
    uiStore.removeAttachment(stageKey.value, entry.key);
const retryStaged = (entry: StagedAttachment) =>
    uiStore.retryAttachment(stageKey.value, entry.key);

/** How far an upload has got, as a whole percentage, or null when unknown. */
const uploadPercent = (entry: StagedAttachment): number | null =>
    entry.total ? Math.min(100, Math.floor((entry.loaded / entry.total) * 100)) : null;

/** Why a file didn't upload, for the line under its tile. */
const uploadFailureText = (entry: StagedAttachment): string => {
    const name = entry.file.name;
    switch (entry.failure) {
        case "type-not-allowed":
            return t("ticket-comments-attachment-type-not-allowed", { name });
        case "too-large": {
            const limit = uploadLimitBytes();
            return limit == null
                ? t("ticket-comments-upload-too-large", { name })
                : t("ticket-comments-attachment-too-large", {
                      name,
                      limit: formatUploadLimitMb(limit),
                  });
        }
        case "invalid-name":
            return t("ticket-comments-upload-invalid-name", { name });
        case "busy":
            return t("ticket-comments-upload-busy");
        case "offline":
            return t("ticket-comments-upload-offline", { name });
        default:
            return t("ticket-comments-upload-failed", { name });
    }
};

const emit = defineEmits<{
    (
        e: "addComment",
        value: {
            content: string;
            user_uuid: string;
            /** Each already uploaded; the reply claims them by id. */
            attachments: StagedAttachment[];
            is_internal: boolean;
            /** Set when this is a reply that failed to send, put back. */
            client_id?: string;
        },
    ): void;
    (
        e: "deleteAttachment",
        value: { commentId: number; attachmentIndex: number },
    ): void;
    (e: "deleteComment", value: number): void;
    /** Accept a link suggestion: relate the mentioned ticket to this one. */
    (e: "linkTicket", value: number): void;
}>();

// Template vars for the canned-response picker. `templateVars` prop
// is optional; default to an empty object so tokens like
// `{{customer_name}}` render as-is rather than erroring.
const cannedResponseVars = computed(() => props.templateVars ?? {});

// Thread-pivot filter: lets a tech narrow the comment list to the
// public conversation (what the requester sees) or the internal
// thread (the team's working notes) without leaving the ticket.
// Print layout deliberately ignores this so a printed record stays
// complete.
type CommentVisibilityFilter = 'all' | 'public' | 'internal';
const commentFilter = ref<CommentVisibilityFilter>('all');

const internalCommentCount = computed(
    () => props.comments.filter((c) => c.is_internal).length,
);
const publicCommentCount = computed(
    () => props.comments.length - internalCommentCount.value,
);

const filteredComments = computed(() => {
    if (commentFilter.value === 'public') {
        return props.comments.filter((c) => !c.is_internal);
    }
    if (commentFilter.value === 'internal') {
        return props.comments.filter((c) => c.is_internal);
    }
    return props.comments;
});

// Inserts a rendered saved reply into the composer. The picker hands over
// HTML (`renderTemplateHtml`), the same as SimpleEditor's v-model.
function insertCannedResponse(html: string) {
    // Append rather than replace — the tech may have started typing
    // context before pulling a template.
    newCommentContent.value = newCommentContent.value
        ? `${newCommentContent.value}${html}`
        : html;
}

// There is something to send (real text or at least one staged attachment)
// and every staged file has uploaded. Greys out + disables the send button
// otherwise; addComment checks it too, since Enter and the video tile's
// Submit don't go through the button.
const canSubmit = computed<boolean>(
    () =>
        (htmlHasText(newCommentContent.value) || newAttachments.value.length > 0) &&
        !uploadsPending.value &&
        !uploadsFailed.value,
);

const submitTitle = computed<string>(() => {
    if (uploadsPending.value) return t("ticket-comments-submit-waiting-uploads");
    if (uploadsFailed.value) return t("ticket-comments-submit-failed-uploads");
    return isInternal.value
        ? t("ticket-comments-submit-note")
        : t("ticket-comments-submit-reply");
});

// Link suggestions: tickets the last posted comment mentioned that are
// not yet linked to this one. A mention is often "see #123 for context",
// so linking stays a click away rather than automatic. Dismissals last
// for this composer's lifetime.
const linkSuggestions = ref<number[]>([]);
const dismissedSuggestions = new Set<number>();
const suggestionLabel = (id: number): string => {
    const row = pool.get<SyncTicket>("ticket", id);
    const number = row ? ticketNumber(row) : (numberForTicketId(id) ?? "");
    return row?.title
        ? t("ticket-chip-linked-ticket-title", { id: number, title: row.title })
        : t("ticket-chip-linked-ticket-fallback", { id: number });
};
const acceptSuggestion = (id: number) => {
    dismissSuggestion(id);
    emit("linkTicket", id);
};
const dismissSuggestion = (id: number) => {
    dismissedSuggestions.add(id);
    linkSuggestions.value = linkSuggestions.value.filter((s) => s !== id);
};
// A link made elsewhere (the Linked tickets field, another client)
// answers the suggestion too.
watch(
    () => props.linkedTicketIds,
    (linked) => {
        if (!linked) return;
        linkSuggestions.value = linkSuggestions.value.filter((s) => !linked.includes(s));
    },
);

const addComment = () => {
    if (!canSubmit.value) return;

    const clientId =
        props.ticketId !== undefined
            ? resendClientId(
                  draftsStore.getDraft(props.ticketId),
                  newAttachments.value.map((a) => a.file),
              )
            : undefined;
    emit("addComment", {
        content: newCommentContent.value,
        user_uuid: props.currentUser,
        attachments: uiStore.takeAttachments(stageKey.value),
        is_internal: isInternal.value,
        client_id: clientId,
    });

    if (props.ticketId !== undefined) {
        const linked = props.linkedTicketIds ?? [];
        linkSuggestions.value = referencedTicketIds(newCommentContent.value).filter(
            (id) => id !== props.ticketId && !linked.includes(id) && !dismissedSuggestions.has(id),
        );
    }

    // Reset form — including the internal flag, so the next reply
    // defaults back to public and a tech has to opt in each time. A reply
    // that fails to send comes back whole (see restoreUnsentReply).
    newCommentContent.value = "";
    isInternal.value = false;
};

const processFiles = async (files: File[]): Promise<File[]> => {
    const processedFiles: File[] = [];
    for (const file of files) {
        try {
            // Convert HEIC to WebP if it's an image
            const processedFile = file.type.startsWith("image/")
                ? await uploadService.convertHeicToJpeg(file, (message) => {
                      conversionMessage.value = message;
                      // Auto-clear success message after 2 seconds
                      if (message.includes("successful")) {
                          setTimeout(() => {
                              conversionMessage.value = null;
                          }, 2000);
                      }
                  })
                : file;
            processedFiles.push(processedFile);
        } catch (error) {
            console.error(`Error processing file ${file.name}:`, error);
            conversionMessage.value = null;
            // Still add the original file if conversion fails
            processedFiles.push(file);
        }
    }
    return processedFiles;
};

/**
 * Drop the files the server would refuse, saying which and why, and keep the
 * rest: a type it never stores, or a file over the upload limit. Reads only
 * names and sizes, so a file too big to send is never read into memory.
 */
const withinUploadLimit = (files: File[]): File[] => {
    const notAllowed = new Set(disallowedFiles(files));
    const tooBig = new Set(oversizeFiles(files));
    const limit = uploadLimitBytes();
    const toast = useToastStore();
    for (const file of notAllowed) {
        toast.error(t("ticket-comments-attachment-type-not-allowed", { name: file.name }));
    }
    for (const file of tooBig) {
        if (notAllowed.has(file) || limit == null) continue;
        toast.error(
            t("ticket-comments-attachment-too-large", {
                name: file.name,
                limit: formatUploadLimitMb(limit),
            }),
        );
    }
    return files.filter((file) => !notAllowed.has(file) && !tooBig.has(file));
};

/**
 * Stage picked, dropped or pasted files on the reply, each uploading at once:
 * HEIC images are converted, audio goes as is, and anything over the upload
 * limit is refused, before conversion and again after it (a converted image
 * can grow).
 */
const stageFiles = async (files: File[]) => {
    const allowed = withinUploadLimit(files);
    const processedFiles = await processFiles(
        allowed.filter((file) => !file.type.startsWith("audio/")),
    );
    const audioFiles = allowed.filter((file) => file.type.startsWith("audio/"));

    uiStore.stageFiles(
        stageKey.value,
        [...withinUploadLimit(processedFiles), ...audioFiles],
    );
};

const handleFileUpload = async (event: Event) => {
    const input = event.target as HTMLInputElement;
    if (input.files) {
        await stageFiles(Array.from(input.files));
    }
    // Reset input so the same file can be selected again
    if (input) input.value = '';
};

const triggerFileUpload = () => {
    fileInputRef.value?.click();
};

const startVoiceRecording = () => {
    showRecordingInterface.value = true;
};

const handleRecordingComplete = (recording: {
    blob: Blob;
    duration: number;
    transcription?: string;
}) => {

    // Auto-stage the voice note as an attachment. The extension follows the
    // recorded format (iOS records mp4/m4a, others webm) so playback works and
    // the server stamps the matching Content-Type.
    const mime = recording.blob.type;
    const ext = mime.includes('webm') ? 'webm'
        : mime.includes('mp4') || mime.includes('aac') ? 'm4a'
        : mime.includes('mpeg') ? 'mp3'
        : mime.includes('ogg') ? 'ogg'
        : mime.includes('wav') ? 'wav'
        : 'webm';
    const fileName = `${t('ticket-comments-voice-note-filename', { date: formatDate(new Date()) })}.${ext}`;
    const audioFile = new File([recording.blob], fileName, {
        type: recording.blob.type,
    }) as File & { _transcription?: string };

    if (recording.transcription) {
        (audioFile as any)._transcription = recording.transcription;
    }

    uiStore.stageFiles(stageKey.value, [audioFile]);
    showRecordingInterface.value = false;
};

const handleRecordingCancel = () => {
    showRecordingInterface.value = false;
};

const deleteAttachment = (commentId: number, attachmentIndex: number) => {
    const comment = props.comments.find((c) => c.id === commentId);
    // Removing a comment's only content (last attachment, no text) would leave
    // an empty husk behind; delete the whole comment instead. Also covers the
    // voice-note case: an audio-only comment's delete routes here.
    if (comment && !hasRealContent(comment) && (comment.attachments?.length ?? 0) <= 1) {
        emit("deleteComment", commentId);
        return;
    }
    emit("deleteAttachment", { commentId, attachmentIndex });
};

const deleteComment = (commentId: number) => {
    emit("deleteComment", commentId);
};


/**
 * Comment timestamps include the time as well as the date — without it
 * a busy ticket's timeline reads as several entries on the same day
 * with no way to tell their order at a glance. `formatDateTime` uses
 * the user's locale (en-US default) for "Apr 29, 2026, 02:13 PM".
 */
const formattedDate = (dateString: string): string => {
    return formatDateTime(dateString);
};

// A reply the server hasn't confirmed yet still has its temporary negative id.
// It shows "Sending…" in place of its time, so nobody takes it as saved.
/** The composer's tools. On a phone they are bare 44px targets, so the
 *  whole row (three tools, the audience and send) fits on one line at every
 *  text size. */
const COMPOSER_TOOL =
    "h-9 px-2.5 bg-surface-alt border border-default text-secondary rounded-md hover:bg-surface-hover hover:text-primary transition-colors flex items-center justify-center max-sm:h-11 max-sm:w-11 max-sm:shrink-0 max-sm:px-0 max-sm:border-0 max-sm:bg-transparent! max-sm:rounded-lg";

/** The phone layout (under `sm`, where the comments go flat). */
const { isMobile: phone } = useMobileDetection('sm');
const textScale = useTextScale();
const replyLines = computed(() => replyFieldLines(textScale.value));

/** Phone comments whose email is held under the reader's text size to fit,
 *  and those the reader asked to see at their size. */
const fittedEmails = ref(new Set<number>());
const fullEmails = ref(new Set<number>());
function setFittedEmail(id: number, fitted: boolean): void {
    if (fittedEmails.value.has(id) === fitted) return;
    const next = new Set(fittedEmails.value);
    if (fitted) next.add(id);
    else next.delete(id);
    fittedEmails.value = next;
}
function toggleFullEmail(id: number): void {
    const next = new Set(fullEmails.value);
    if (!next.delete(id)) next.add(id);
    fullEmails.value = next;
}

const commentTime = (comment: { id: number; createdAt?: string; created_at: string }): string =>
    comment.id < 0
        ? t("ticket-comments-sending")
        : formattedDate(comment.createdAt ?? comment.created_at);

// Check if comment has real text content (not just empty HTML or placeholder)
const hasRealContent = (comment: CommentWithAttachments): boolean => {
    const text = htmlText(comment.content || '').toLowerCase();
    // Also check for placeholder text
    return text !== '' && text !== 'attachment added';
};

// Check if comment is audio-only (no text, single audio attachment)
const isAudioOnlyComment = (comment: CommentWithAttachments): boolean => {
    if (hasRealContent(comment)) return false;
    if (!comment.attachments || comment.attachments.length !== 1) return false;
    const name = comment.attachments[0]?.name?.toLowerCase() || '';
    const audioExtensions = ['.mp3', '.wav', '.ogg', '.m4a', '.webm', '.aac'];
    return audioExtensions.some(ext => name.endsWith(ext)) || name.includes('voice note');
};

// Get display name for audio - "Voice Message" for voice notes
const getAudioDisplayName = (filename: string): string => {
    if (!filename) return t('ticket-comments-audio-default');
    const lower = filename.toLowerCase();
    if (lower.startsWith('voice note') || lower.startsWith('voicenote')) {
        return t('ticket-comments-audio-voice-message');
    }
    return filename;
};

const handleDragEnter = (event: DragEvent) => {
    event.preventDefault();
    event.stopPropagation();
    isDraggingFile.value = true;
};

const handleDragLeave = (event: DragEvent) => {
    event.preventDefault();
    event.stopPropagation();
    const target = event.currentTarget as HTMLElement;
    const relatedTarget = event.relatedTarget as Node;
    if (!target?.contains(relatedTarget)) {
        isDraggingFile.value = false;
    }
};

const handleDragOver = (event: DragEvent) => {
    event.preventDefault();
    event.stopPropagation();
};

const handleDrop = async (event: DragEvent) => {
    event.preventDefault();
    event.stopPropagation();
    isDraggingFile.value = false;

    if (!event.dataTransfer?.files.length) return;

    await stageFiles(Array.from(event.dataTransfer.files));
};

// Image files pasted into the composer (screenshots from macOS
// Cmd-Shift-Ctrl-4, Windows Snipping Tool, Linux Flameshot, etc.).
// SimpleEditor extracts the files inside ProseMirror's `handlePaste`
// hook so PM doesn't also try to insert the bitmap inline as a data:
// URL, then emits them up to here as a plain File[].
//
// Plain text and image URLs are not emitted; those fall through to
// PM's default paste handling so "https://example.com/cat.png" still
// produces a clickable link instead of a CORS-fraught download.
const handlePastedFiles = async (files: File[]) => {
    if (files.length === 0) return;

    // Pasted screenshots typically arrive as "image.png" without a useful
    // name; rename to a timestamp so multiple pastes in the same composer
    // don't collide on the server side, and so the attachment chip carries
    // a recognisable label.
    const stamped = files.map((file) => {
        const ext = file.type.split("/")[1] || "png";
        const ts = new Date().toISOString().replace(/[:.]/g, "-");
        return new File([file], `pasted-${ts}.${ext}`, { type: file.type });
    });

    await stageFiles(stamped);
};
</script>

<template>
    <!--
      Flush content padding (`content-padding=""`): the section's own
      `p-3` is dropped so each interior block can manage its own
      breathing room. The composer keeps a comfortable `p-3`; the
      comment list uses tighter `px-2` so the email iframe inside
      gets closer to the section's edge. The comment-row bordered
      cards keep their own `p-3` for visual chunking.
    -->
    <SectionCard content-padding="">
        <template #title>{{ $t('ticket-comments-section-title') }}</template>

        <template #default>
            <div class="flex flex-col">
                <!-- Conversion Status Message (hidden on print) -->
                <div
                    v-if="conversionMessage"
                    class="print:hidden mx-3 mt-3 bg-accent/20 border border-accent/50 text-accent-on-tint px-4 py-2 rounded-lg text-sm flex items-center gap-2"
                >
                    <svg
                        v-if="conversionMessage.includes('Converting')"
                        class="w-4 h-4 animate-spin"
                        fill="none"
                        viewBox="0 0 24 24"
                    >
                        <circle
                            class="opacity-25"
                            cx="12"
                            cy="12"
                            r="10"
                            stroke="currentColor"
                            stroke-width="4"
                        ></circle>
                        <path
                            class="opacity-75"
                            fill="currentColor"
                            d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                        ></path>
                    </svg>
                    <Icon v-else name="checkCircle" />
                    {{ conversionMessage }}
                </div>

                <!--
                  Composer runs edge-to-edge with the section card
                  and uses a single `border-b` as a divider against
                  the comment list below — no rounded corners, no
                  side borders. The shape reads as a section header
                  rather than a nested card.
                -->
                <div
                    v-if="!readonly"
                    class="print:hidden relative p-3 transition-colors"
                    :class="[
                        // On a phone the form itself carries the amber, over the
                        // plain surface, so text on it is measured against one fill.
                        isInternal ? 'bg-status-warning-bg/40 max-sm:bg-surface' : 'bg-surface',
                        props.comments.length > 0 ? 'border-b border-default' : ''
                    ]"
                    @dragenter="handleDragEnter"
                    @dragleave="handleDragLeave"
                    @dragover="handleDragOver"
                    @drop="handleDrop"
                >
                    <!-- Drag overlay with pointer-events-none to avoid capturing mouse events -->
                    <div
                        v-if="isDraggingFile"
                        class="absolute inset-0 bg-accent/10 border-2 border-accent border-dashed rounded-lg flex items-center justify-center pointer-events-none"
                        style="z-index: 30"
                    >
                        <div
                            class="bg-surface-alt rounded-lg px-4 py-2 text-accent flex items-center gap-2"
                        >
                            <Icon name="upload" size="md" />
                            {{ $t('ticket-comments-drop-files') }}
                        </div>
                    </div>

                    <!-- On a phone the field and its controls are one bordered
                         form, and an internal note turns the whole of it
                         amber: a note sent as a public reply is the costly
                         mistake, so Internal is unmistakable and a public
                         reply is the quiet state. -->
                    <form
                        @submit.prevent="addComment"
                        class="flex flex-col gap-2 max-sm:gap-0 max-sm:rounded-xl max-sm:border max-sm:px-1 max-sm:pt-2 max-sm:focus-within:ring-2 max-sm:focus-within:ring-accent"
                        :class="isInternal ? 'reply-internal max-sm:border-[var(--color-status-warning-ui)] max-sm:bg-status-warning-muted/40' : 'max-sm:border-field max-sm:bg-surface'"
                        :data-audience-state="isInternal ? 'internal' : 'public'"
                        data-composer
                    >
                        <!-- Reading text on a phone (16px at the designed
                             size, which also stops iOS zooming into it),
                             growing with what is typed to `replyLines`. -->
                        <SimpleEditor
                            v-model="newCommentContent"
                            class="reply-field"
                            :placeholder="phone
                                ? (isInternal ? $t('ticket-comments-placeholder-short-internal') : $t('ticket-comments-placeholder-short-public'))
                                : (isInternal ? $t('ticket-comments-placeholder-internal') : $t('ticket-comments-placeholder-public'))"
                            :min-height="phone ? 'calc(var(--text-base) * 3)' : '60px'"
                            :max-height="phone ? `calc(var(--text-base) * ${1.5 * replyLines})` : '200px'"
                            @submit="addComment"
                            @paste-files="handlePastedFiles"
                        />

                        <!-- New attachments -->
                        <div
                            v-if="newAttachments.length > 0"
                            class="flex flex-wrap gap-2"
                        >
                            <AttachmentPreview
                                v-for="entry in newAttachments"
                                :key="entry.key"
                                :attachment="{
                                    url: entry.previewUrl,
                                    name: entry.file.name,
                                    transcription: (entry.file as any)._transcription,
                                }"
                                :author="props.currentUser"
                                :timestamp="
                                    formattedDate(new Date().toISOString())
                                "
                                :show-delete="true"
                                @delete="removeStaged(entry)"
                            >
                                <!-- The file's upload: progress and a cancel
                                     while it goes, the reason and a retry if
                                     it failed. Nothing once it has uploaded.
                                     `w-0 min-w-full` keeps the row to the
                                     card's width rather than widening it. -->
                                <template #status>
                                    <div
                                        v-if="entry.status === 'queued' || entry.status === 'uploading'"
                                        class="w-0 min-w-full flex flex-col gap-1"
                                        data-testid="upload-progress"
                                    >
                                        <div
                                            v-if="uploadPercent(entry) != null"
                                            class="w-full h-1.5 rounded-full bg-surface-hover overflow-hidden"
                                            role="progressbar"
                                            :aria-valuenow="uploadPercent(entry) ?? 0"
                                            aria-valuemin="0"
                                            aria-valuemax="100"
                                            :aria-label="$t('ticket-comments-upload-progress-label', { name: entry.file.name })"
                                        >
                                            <span
                                                class="block h-full bg-accent rounded-full transition-[width] duration-200"
                                                :style="{ width: `${uploadPercent(entry)}%` }"
                                            />
                                        </div>
                                        <div class="flex items-center gap-2 text-xs text-tertiary">
                                            <Spinner v-if="uploadPercent(entry) == null" size="xs" />
                                            <span class="flex-1 min-w-0 truncate">
                                                {{
                                                    entry.status === 'queued'
                                                        ? $t('ticket-comments-upload-waiting')
                                                        : uploadPercent(entry) == null
                                                          ? $t('ticket-comments-upload-uploading')
                                                          : $t('ticket-comments-upload-percent', { percent: uploadPercent(entry) ?? 0 })
                                                }}
                                            </span>
                                            <Button
                                                variant="ghost"
                                                size="xs"
                                                :aria-label="$t('ticket-comments-upload-cancel-label', { name: entry.file.name })"
                                                @click.stop="removeStaged(entry)"
                                            >
                                                {{ $t('common-cancel') }}
                                            </Button>
                                        </div>
                                    </div>
                                    <div
                                        v-else-if="entry.status === 'failed'"
                                        class="w-0 min-w-full flex flex-col gap-1 text-xs"
                                        data-testid="upload-failed"
                                    >
                                        <span class="text-status-error" role="alert">
                                            {{ uploadFailureText(entry) }}
                                        </span>
                                        <div class="flex items-center gap-2">
                                            <Button
                                                variant="secondary"
                                                size="xs"
                                                icon="refresh"
                                                @click.stop="retryStaged(entry)"
                                            >
                                                {{ $t('ticket-comments-upload-retry') }}
                                            </Button>
                                            <Button
                                                variant="ghost"
                                                size="xs"
                                                @click.stop="removeStaged(entry)"
                                            >
                                                {{ $t('common-remove') }}
                                            </Button>
                                        </div>
                                    </div>
                                </template>
                            </AttachmentPreview>
                        </div>

                        <!-- Voice Recorder -->
                        <VoiceRecorder
                            v-if="showRecordingInterface"
                            @recording-complete="handleRecordingComplete"
                            @cancel="handleRecordingCancel"
                        />

                        <!-- Hidden file input -->
                        <input
                            ref="fileInputRef"
                            type="file"
                            @change="handleFileUpload"
                            multiple
                            class="hidden"
                        />

                        <!--
                          Single action row: secondary actions (mic /
                          attach / canned-responses) on the left,
                          visibility toggle + submit on the right.
                          Mirrors the composer pattern in Front,
                          Help Scout and Linear — secondary actions
                          left of a flex spacer, primary actions right.

                          The visibility segmented control sits next
                          to the submit button so the mode is set in
                          the same eye-line as the action it gates;
                          submit colour follows the mode (accent for
                          public reply, warning for internal note)
                          so the next click's effect is obvious.

                          Wraps to a second line on narrow viewports
                          (`flex-wrap`) rather than overflowing — the
                          right-side group stays grouped because the
                          spacer collapses first.
                        -->
                        <div class="flex flex-wrap items-center gap-2 max-sm:flex-nowrap max-sm:gap-0">
                            <!-- Voice Recording Button -->
                            <button
                                type="button"
                                @click="startVoiceRecording"
                                :class="[COMPOSER_TOOL, { 'text-error': showRecordingInterface }]"
                                :aria-label="$t('ticket-comments-record-voice')"
                                :title="$t('ticket-comments-record-voice')"
                            >
                                <Icon name="microphone" size="md" />
                            </button>
                            <!-- File Upload Button -->
                            <button
                                type="button"
                                @click="triggerFileUpload"
                                :class="COMPOSER_TOOL"
                                :aria-label="$t('ticket-comments-upload-file')"
                                :title="$t('ticket-comments-upload-file')"
                            >
                                <Icon name="paperclip" size="md" />
                            </button>
                            <!-- Canned Responses Picker -->
                            <CannedResponsePicker
                                :vars="cannedResponseVars"
                                :ticket-id="ticketId"
                                :can-manage="canManageSavedReplies"
                                @insert="insertCannedResponse"
                            />

                            <!-- Public reply / Internal note segmented control -->
                            <div
                                class="flex items-stretch h-9 rounded-md bg-surface-alt border border-default p-0.5 text-xs font-medium max-sm:hidden"
                                role="group"
                                :aria-label="$t('ticket-comments-visibility-group')"
                            >
                                <button
                                    type="button"
                                    @click="isInternal = false"
                                    :class="[
                                        'px-2.5 rounded transition-colors flex items-center justify-center',
                                        !isInternal
                                            ? 'bg-accent text-on-accent'
                                            : 'text-secondary hover:text-primary'
                                    ]"
                                    :title="$t('ticket-comments-public-reply-title')"
                                >
                                    {{ $t('ticket-comments-public-reply') }}
                                </button>
                                <button
                                    type="button"
                                    @click="isInternal = true"
                                    :class="[
                                        'px-2.5 rounded transition-colors flex items-center justify-center',
                                        isInternal
                                            ? 'bg-status-warning-solid text-on-status-warning'
                                            : 'text-secondary hover:text-primary'
                                    ]"
                                    :title="$t('ticket-comments-internal-note-title')"
                                >
                                    {{ $t('ticket-comments-internal-note') }}
                                </button>
                            </div>

                            <!-- On a phone the audience is one switch, "Internal
                                 note", with a lock: off, the reply is public (the
                                 neutral form and its "Reply" placeholder say so);
                                 on, the switch, its label and the whole form turn
                                 amber. One label fits the row at 200%. Its name
                                 is its visible text. -->
                            <button
                                type="button"
                                role="switch"
                                :aria-checked="isInternal"
                                class="sm:hidden inline-flex min-h-11 min-w-0 items-center text-left text-xs"
                                :title="isInternal ? $t('ticket-comments-internal-note-title') : $t('ticket-comments-public-reply-title')"
                                data-audience
                                @click="isInternal = !isInternal"
                            >
                                <span
                                    class="inline-flex min-h-8 items-center gap-1.5 rounded-lg border px-2"
                                    :class="isInternal ? 'border-[var(--color-status-warning-ui)] bg-surface font-medium text-status-warning' : 'border-transparent text-secondary'"
                                >
                                    <span
                                        class="relative inline-flex h-4 w-7 shrink-0 items-center rounded-full border transition-colors"
                                        :class="isInternal ? 'border-transparent bg-[var(--color-status-warning-ui)]' : 'border-secondary bg-surface'"
                                        aria-hidden="true"
                                    >
                                        <span
                                            class="absolute h-2.5 w-2.5 rounded-full transition-transform"
                                            :class="isInternal ? 'translate-x-3.5 bg-surface' : 'translate-x-0.5 bg-secondary'"
                                        />
                                    </span>
                                    <Icon name="lock" size="sm" class="shrink-0" />
                                    <span>{{ $t('ticket-comments-internal-toggle') }}</span>
                                </span>
                            </button>

                            <!-- Pushes the submit to the right edge. -->
                            <div class="flex-1"></div>

                            <!-- Submit. Icon-only (send) to keep the toolbar on
                                 one row; colour follows the visibility mode so
                                 the click's effect matches the segmented control
                                 immediately above. The mode-aware label lives on
                                 aria-label + title for screen readers + hover. -->
                            <button
                                type="submit"
                                :disabled="!canSubmit"
                                :class="[
                                    // On a phone the target reaches 44px past the 36px fill.
                                    'h-9 w-9 rounded-md transition-colors flex items-center justify-center flex-shrink-0 max-sm:mx-1 max-sm:relative max-sm:before:absolute max-sm:before:-inset-1',
                                    !canSubmit
                                        ? 'bg-surface-hover text-tertiary cursor-not-allowed'
                                        : isInternal
                                            ? 'bg-status-warning-solid text-on-status-warning hover:opacity-90'
                                            // `text-on-accent`, not `text-white`: the accent
                                            // foreground is picked per theme by luminance, and
                                            // brand orange resolves to BLACK. White here was
                                            // low-contrast on the default theme and unreadable
                                            // on the light-accent presets (everforest, gruvbox).
                                            : 'bg-accent text-on-accent hover:bg-accent-hover'
                                ]"
                                :aria-label="isInternal ? $t('ticket-comments-submit-note') : $t('ticket-comments-submit-reply')"
                                :title="submitTitle"
                            >
                                <Icon name="arrowUp" size="md" />
                            </button>
                        </div>
                    </form>

                    <!-- Link suggestions for tickets the last comment mentioned -->
                    <div
                        v-for="id in linkSuggestions"
                        :key="id"
                        class="flex flex-wrap items-center gap-2 px-3 py-2 rounded-lg bg-surface-alt text-xs text-secondary"
                    >
                        <Icon name="link" size="sm" class="text-tertiary shrink-0" />
                        <span class="flex-1 min-w-0 truncate">
                            {{ $t('ticket-comments-link-suggestion', { ticket: suggestionLabel(id) }) }}
                        </span>
                        <button
                            type="button"
                            class="font-medium text-accent hover:underline"
                            @click="acceptSuggestion(id)"
                        >
                            {{ $t('ticket-comments-link-suggestion-accept') }}
                        </button>
                        <button
                            type="button"
                            class="text-tertiary hover:text-primary"
                            @click="dismissSuggestion(id)"
                        >
                            {{ $t('ticket-comments-link-suggestion-dismiss') }}
                        </button>
                    </div>
                </div>

                <!-- List of Comments - Screen layout -->
                <!-- On a phone the comments are flat: no bubble, a rule
                     between them, and the body across the card's full
                     measure, because the body is what is read. -->
                <div
                    v-if="props.comments.length > 0"
                    class="print:hidden flex flex-col gap-3 px-2 py-3 max-sm:gap-0 max-sm:px-0 max-sm:py-0"
                >
                    <!-- Visibility pivot: hidden when the ticket has
                         no internal notes yet (nothing to filter).
                         Counts give a sense of thread shape before
                         the filter is engaged. -->
                    <div
                        v-if="internalCommentCount > 0"
                        class="flex flex-wrap items-center gap-1 text-xs max-sm:px-2 max-sm:py-2"
                        role="group"
                        :aria-label="$t('ticket-comments-filter-group')"
                    >
                        <button
                            type="button"
                            class="px-2 py-1 rounded transition-colors"
                            :class="
                                commentFilter === 'all'
                                    ? 'bg-surface-alt text-primary font-medium'
                                    : 'text-tertiary hover:text-primary'
                            "
                            @click="commentFilter = 'all'"
                        >
                            {{ $t('ticket-comments-filter-all', { count: props.comments.length }) }}
                        </button>
                        <button
                            type="button"
                            class="px-2 py-1 rounded transition-colors"
                            :class="
                                commentFilter === 'public'
                                    ? 'bg-surface-alt text-primary font-medium'
                                    : 'text-tertiary hover:text-primary'
                            "
                            @click="commentFilter = 'public'"
                        >
                            {{ $t('ticket-comments-filter-public', { count: publicCommentCount }) }}
                        </button>
                        <button
                            type="button"
                            class="px-2 py-1 rounded transition-colors"
                            :class="
                                commentFilter === 'internal'
                                    ? 'bg-status-warning-bg text-status-warning font-medium'
                                    : 'text-tertiary hover:text-primary'
                            "
                            @click="commentFilter = 'internal'"
                        >
                            {{ $t('ticket-comments-filter-internal', { count: internalCommentCount }) }}
                        </button>
                    </div>
                    <div
                        v-for="comment in filteredComments"
                        :key="comment.id"
                        class="group relative overflow-hidden flex flex-col gap-1.5 px-3 py-2 rounded-lg transition-colors max-sm:gap-2.5 max-sm:rounded-none max-sm:border-x-0 max-sm:border-b-0 max-sm:py-4 max-sm:first:border-t-0"
                        :class="[
                            props.recentlyAddedCommentIds?.has(comment.id)
                                ? 'bg-accent/10 border border-accent/40'
                                : comment.is_internal
                                    ? 'bg-status-warning-muted/40 border border-subtle'
                                    : 'bg-surface-alt border border-subtle max-sm:bg-transparent!',
                        ]"
                    >
                        <!-- Internal-note marker: the same active-indicator bar
                             the sidebar nav uses (Navbar.vue), in the warning
                             hue. overflow-hidden on the bubble clips it to the
                             rounded corners, exactly like the nav item. -->
                        <div
                            v-if="comment.is_internal"
                            class="absolute left-0 top-0 bottom-0 w-1 bg-status-warning"
                            aria-hidden="true"
                        ></div>
                        <!-- Mobile: Compact header with avatar, name, date, and actions inline -->
                        <!-- Desktop: Avatar on left, content beside it -->
                        <div class="flex flex-col sm:flex-row gap-2">
                            <!-- Phone head: one line that wraps. Who, then the
                                 badges, when and how it arrived; the name
                                 wraps if it must, and the time and "by email"
                                 are whole items that move under it together.
                                 The avatar grows as a glyph does. -->
                            <div class="flex items-start gap-2.5 sm:hidden">
                                <span class="type-glyph">
                                    <UserAvatar
                                        :uuid="comment.user?.uuid || comment.user_uuid"
                                        :fallbackName="personName(comment.user)"
                                        :fallbackAvatar="comment.user?.avatar_thumb || comment.user?.avatar_url"
                                        :showName="false"
                                        size="sm"
                                    />
                                </span>
                                <div class="flex min-h-[calc(2rem*var(--glyph-scale))] min-w-0 flex-1 flex-wrap content-center items-baseline gap-x-2.5">
                                    <span class="text-sm text-primary font-medium [overflow-wrap:anywhere]">
                                        {{ personName(comment.user, $t('ticket-comments-unknown-author')) }}
                                    </span>
                                    <ActorViaLabel :via="comment.via" class="text-xs" />
                                    <span
                                        v-if="importedAuthor(comment)"
                                        class="text-xs text-tertiary [overflow-wrap:anywhere]"
                                    >{{ $t('ticket-comments-imported-as', importedAuthor(comment)!) }}</span>
                                    <span
                                        v-if="comment.is_internal"
                                        class="inline-flex items-center gap-1 self-center px-1 py-0.5 rounded text-2xs font-medium bg-status-warning-muted text-status-warning whitespace-nowrap"
                                    >
                                        <Icon name="lock" size="xs" />
                                        {{ $t('ticket-comments-badge-internal') }}
                                    </span>
                                    <span
                                        v-if="comment.channel_metadata?.forwarded_by_user_uuid"
                                        class="inline-flex items-center self-center px-1 py-0.5 rounded text-2xs font-medium bg-accent-muted text-accent-on-tint whitespace-nowrap"
                                        :title="$t('ticket-comments-badge-forwarded-title')"
                                    >
                                        {{ $t('ticket-comments-badge-forwarded') }}
                                    </span>
                                    <span class="flex flex-wrap items-baseline gap-x-2.5 text-xs text-tertiary">
                                        <!-- Breaks at its spaces only when a long date cannot fit (200% on
                                             a narrow phone). -->
                                        <time class="tabular-nums" :datetime="comment.created_at">{{ commentTime(comment) }}</time>
                                        <span
                                            v-if="comment.from_address"
                                            class="whitespace-nowrap"
                                            :title="comment.from_address"
                                        >{{ $t('ticket-comments-via-email') }}</span>
                                        <!-- An email held under the reader's text size
                                             to fit: the switch to their size (it pans)
                                             joins this line rather than taking its own. -->
                                        <button
                                            v-if="fittedEmails.has(comment.id)"
                                            type="button"
                                            class="relative text-left font-medium text-primary underline underline-offset-2 before:absolute before:-inset-x-2 before:-inset-y-3"
                                            data-email-size
                                            @click="toggleFullEmail(comment.id)"
                                        >{{ fullEmails.has(comment.id) ? $t('tickets-email-html-fit-width') : $t('tickets-email-html-full-size') }}</button>
                                    </span>
                                </div>
                                <!-- Mobile action buttons (hidden on print) -->
                                <div class="print:hidden -my-1 flex items-center gap-1 flex-shrink-0">
                                    <DownloadLink
                                        v-if="isAudioOnlyComment(comment)"
                                        :href="comment.attachments?.[0]?.url ?? ''"
                                        :filename="comment.attachments?.[0]?.name"
                                        class="inline-flex items-center justify-center p-1.5 text-tertiary hover:text-primary hover:bg-surface-hover rounded-md transition-colors"
                                        :title="$t('ticket-comments-action-download')"
                                        @click.stop
                                    >
                                        <Icon name="download" />
                                    </DownloadLink>
                                    <button
                                        type="button"
                                        @click="isAudioOnlyComment(comment) ? deleteAttachment(comment.id, 0) : deleteComment(comment.id)"
                                        class="inline-flex items-center justify-center p-1.5 text-tertiary hover:text-primary hover:bg-surface-hover rounded-md transition-colors"
                                        :title="isAudioOnlyComment(comment) ? $t('ticket-comments-action-delete-voice') : $t('ticket-comments-action-delete-comment')"
                                        :aria-label="isAudioOnlyComment(comment) ? $t('ticket-comments-action-delete-voice') : $t('ticket-comments-action-delete-comment')"
                                    >
                                        <Icon name="trash" />
                                    </button>
                                </div>
                            </div>

                            <!-- Mobile: Full-width content below header -->
                            <div class="sm:hidden w-full">
                                <!-- Reading text: 16px at the designed size, the
                                     size the reply is typed at, so a reply does
                                     not shrink when it is sent. -->
                                <CommentContent
                                    v-if="hasRealContent(comment)"
                                    reading
                                    :email-size="fullEmails.has(comment.id) ? 'full' : 'fit'"
                                    @email-fitted="(fitted) => setFittedEmail(comment.id, fitted)"
                                    :content="comment.content"
                                    :content-format="comment.content_format"
                                    :render-kind="comment.render_kind"
                                    :new-content="comment.new_content"
                                    :quoted-content="comment.quoted_content"
                                    :has-raw-source="comment.has_raw_source"
                                    :comment-id="comment.id"
                                />
                                <p v-else-if="isAudioOnlyComment(comment)" class="text-primary text-base [overflow-wrap:anywhere]">
                                    {{ getAudioDisplayName(comment.attachments?.[0]?.name ?? '') }}
                                </p>
                            </div>

                            <!-- Desktop layout. Outer column stacks
                                 [header] over [body] so the body spans
                                 the full content width — the email
                                 iframe inside is not squeezed under the
                                 avatar like a Gmail-style indent.
                                 The header itself is a flex row with
                                 the avatar on the left and a two-line
                                 name-and-meta cluster on the right of
                                 the avatar. Action buttons sit at the
                                 right edge of the first meta line. -->
                            <div class="hidden sm:flex sm:flex-col gap-2 flex-1 min-w-0">
                                <div class="flex items-start gap-2 min-w-0">
                                    <UserAvatar
                                        :uuid="comment.user?.uuid || comment.user_uuid"
                                        :fallbackName="personName(comment.user)"
                                        :fallbackAvatar="comment.user?.avatar_thumb || comment.user?.avatar_url"
                                        :showName="false"
                                        size="sm"
                                        class="flex-shrink-0 mt-0.5"
                                    />
                                    <div class="flex-1 min-w-0 flex flex-col gap-1">
                                        <!--
                                          Row 1 uses `justify-between` to split
                                          two flex groups: a clustered left
                                          group (name + Internal badge + date)
                                          and a right group of action buttons.
                                          The split is structural rather than
                                          relying on a single `ml-auto`, which
                                          makes the rule for "actions hug the
                                          right edge" obvious from the markup
                                          alone — no implicit space-filler.

                                          Negative margins on the right group
                                          (`-mr-[14px]` mobile, `-mr-[18px]`
                                          desktop) cancel the comment row's
                                          outer padding (8 / 12 px) plus the
                                          trailing button's `p-1.5` interior
                                          padding (6 px) so the SVG icon ends
                                          flush with the row's border.
                                        -->
                                    <div class="flex items-center justify-between gap-2 min-w-0">
                                        <div class="flex items-center gap-2 min-w-0">
                                            <span class="text-sm text-primary font-medium truncate leading-tight">
                                                {{ personName(comment.user, $t('ticket-comments-unknown-author')) }}
                                            </span>
                                            <ActorViaLabel :via="comment.via" class="text-xs" />
                                            <span
                                                v-if="importedAuthor(comment)"
                                                class="text-xs text-tertiary truncate leading-tight"
                                            >{{ $t('ticket-comments-imported-as', importedAuthor(comment)!) }}</span>
                                            <span
                                                v-if="comment.is_internal"
                                                class="inline-flex items-center gap-1 px-1 py-0.5 rounded text-2xs font-medium bg-status-warning-muted text-status-warning flex-shrink-0"
                                            >
                                                <Icon name="lock" size="xs" />
                                                {{ $t('ticket-comments-badge-internal') }}
                                            </span>
                                            <span class="text-xs text-tertiary whitespace-nowrap flex-shrink-0">
                                                {{ commentTime(comment) }}
                                            </span>
                                        </div>
                                        <div class="print:hidden flex items-center gap-0.5 flex-shrink-0 opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 transition-opacity">
                                            <DownloadLink
                                                v-if="isAudioOnlyComment(comment)"
                                                :href="comment.attachments?.[0]?.url ?? ''"
                                                :filename="comment.attachments?.[0]?.name"
                                                class="p-1.5 text-tertiary hover:text-primary hover:bg-surface-hover rounded-md transition-colors"
                                                :title="$t('ticket-comments-action-download')"
                                                @click.stop
                                            >
                                                <Icon name="download" />
                                            </DownloadLink>
                                            <button
                                                type="button"
                                                @click="isAudioOnlyComment(comment) ? deleteAttachment(comment.id, 0) : deleteComment(comment.id)"
                                                class="p-1.5 text-tertiary hover:text-status-error hover:bg-status-error/10 rounded-md transition-colors"
                                                :title="isAudioOnlyComment(comment) ? $t('ticket-comments-action-delete-voice') : $t('ticket-comments-action-delete-comment')"
                                                :aria-label="isAudioOnlyComment(comment) ? $t('ticket-comments-action-delete-voice') : $t('ticket-comments-action-delete-comment')"
                                            >
                                                <Icon name="trash" />
                                            </button>
                                        </div>
                                    </div>
                                    <!--
                                        Row 2: secondary identity line. Renders
                                        when the comment came from a channel
                                        (`from_address` stamped by the inbound
                                        pipeline) or carries the Forwarded flag.
                                        The address is the customer's email for
                                        IMAP / mailto channels; future chat
                                        adapters can stamp their equivalent
                                        identifier in the same field.
                                    -->
                                    <div
                                        v-if="comment.from_address || comment.channel_metadata?.forwarded_by_user_uuid"
                                        class="flex items-center gap-2 -mt-1 min-w-0"
                                    >
                                        <!-- Forwarded badge leads the row so
                                             the visual hierarchy reads
                                             "channel context, then who" —
                                             the same convention Front and
                                             Help Scout use for inbound-email
                                             metadata. `break-all` on the
                                             address wraps long values rather
                                             than ellipsising, since losing
                                             the right half of an address
                                             defeats the point of showing it. -->
                                        <span
                                            v-if="comment.channel_metadata?.forwarded_by_user_uuid"
                                            class="inline-flex items-center px-1.5 py-0.5 rounded text-3xs font-semibold uppercase tracking-wide bg-accent-muted text-accent-on-tint flex-shrink-0"
                                            :title="$t('ticket-comments-badge-forwarded-title')"
                                        >
                                            {{ $t('ticket-comments-badge-forwarded') }}
                                        </span>
                                        <span
                                            v-if="comment.from_address"
                                            class="text-xs text-tertiary break-all"
                                        >
                                            {{ comment.from_address }}
                                        </span>
                                        </div>
                                    </div><!-- /name+meta column -->
                                </div><!-- /header row (avatar + meta) -->
                                <!-- Body. Spans the full width of the
                                     content column so the email iframe
                                     inside isn't indented under the
                                     avatar. -->
                                <div class="min-w-0">
                                    <CommentContent
                                        v-if="hasRealContent(comment)"
                                        :content="comment.content"
                                        :content-format="comment.content_format"
                                        :render-kind="comment.render_kind"
                                        :new-content="comment.new_content"
                                        :quoted-content="comment.quoted_content"
                                        :has-raw-source="comment.has_raw_source"
                                        :comment-id="comment.id"
                                    />
                                    <p v-else-if="isAudioOnlyComment(comment)" class="text-primary text-sm">
                                        {{ getAudioDisplayName(comment.attachments?.[0]?.name ?? '') }}
                                    </p>
                                </div>
                            </div><!-- /desktop content column -->
                        </div>
                        <!-- Attachment previews section -->
                        <div
                            v-if="comment.attachments && comment.attachments.length > 0"
                            class="flex flex-wrap gap-2"
                        >
                            <template v-for="(attachment, index) in comment.attachments" :key="attachment.url">
                                <AttachmentPreview
                                    :attachment="attachment"
                                    :author="personName(comment.user, $t('ticket-comments-unknown-author'))"
                                    :timestamp="commentTime(comment)"
                                    :show-delete="!isAudioOnlyComment(comment)"
                                    :hide-header="isAudioOnlyComment(comment)"
                                    :compact="!isAudioOnlyComment(comment)"
                                    @delete="deleteAttachment(comment.id, index)"
                                />
                            </template>
                        </div>
                    </div>
                </div>

                <!--
                  Print-only comments layout. Two shapes depending on
                  the comment's source format:
                    - HTML emails get a block layout: header on its
                      own line, body in a sanitised `<div>` so its
                      paragraphs / lists / blockquotes render as block
                      elements and break naturally across pages.
                    - Plaintext / Markdown / legacy comments keep the
                      compact inline `Author (Date): Content` format,
                      which packs short native staff comments densely.
                  Sanitisation runs through the shared `sanitiseHtml`
                  helper so `<meta>`, `<style>`, `<script>` and
                  `<head>` (which inbound emails routinely ship) get
                  stripped — they were leaking to the page as visible
                  text when the markdown renderer mishandled them.
                -->
                <div
                    v-if="props.comments.length > 0"
                    class="hidden print:block print-comments-container"
                >
                    <!-- One consistent block per comment: an author/date
                         header above the body, regardless of content
                         format. The body flows so long email comments can
                         still break across pages. -->
                    <div
                        v-for="comment in props.comments"
                        :key="'print-' + comment.id"
                        class="print-comment"
                    >
                        <div class="print-comment-header">
                            <span class="print-comment-author">{{ personName(comment.user, $t('ticket-comments-unknown-author')) }}</span>
                            <ActorViaLabel :via="comment.via" class="ml-1" />
                            <span class="print-comment-date">{{ formattedDate(comment.createdAt ?? comment.created_at) }}</span>
                        </div>
                        <div class="print-comment-body">
                            <div
                                v-if="comment.content_format === 'html' && hasRealContent(comment)"
                                class="print-email-body"
                                v-html="sanitiseHtml(comment.content)"
                            />
                            <div v-else-if="hasRealContent(comment)" class="print-comment-content">
                                <MarkdownRenderer :content="comment.content" />
                            </div>
                            <span v-else-if="isAudioOnlyComment(comment)" class="print-comment-audio">
                                [Voice: {{ getAudioDisplayName(comment.attachments?.[0]?.name ?? '') }}<template v-if="comment.attachments?.[0]?.transcription"> — "{{ comment.attachments[0].transcription }}"</template>]
                            </span>
                        </div>
                        <div
                            v-if="comment.attachments && comment.attachments.length > 0 && !isAudioOnlyComment(comment)"
                            class="print-attachments"
                        >
                            <span
                                v-for="(attachment, idx) in comment.attachments"
                                :key="attachment.id"
                            >{{ idx > 0 ? ', ' : '' }}[{{ attachment.name }}]</span>
                        </div>
                    </div>
                </div>
            </div>
        </template>
    </SectionCard>
</template>

<style scoped>
/* On a phone the editor sits flush inside the bordered form, which
   carries the border, the ground and the focus ring. */
@media (width < 40rem) {
    .reply-field :deep(.simple-editor),
    .reply-field :deep(.simple-editor:focus-within) {
        border-color: transparent;
        background-color: transparent;
        box-shadow: none;
    }
    .reply-field :deep(.ProseMirror) {
        padding: 0 0.625rem;
        line-height: 1.5;
    }
    /* The tertiary grey falls under 4.5:1 on the amber in some dark themes
       (textContrast.spec.ts); the placeholder takes the secondary colour. */
    .reply-internal .reply-field :deep(.ProseMirror[data-placeholder]::before),
    .reply-internal .reply-field :deep(.simple-editor-content:empty::before) {
        color: var(--color-secondary);
    }
}

@media print {
    .print-comments-container {
        font-size: 9pt;
        line-height: 1.45;
    }

    /* Even spacing between comments (block margin, not flex gap, so the
       browser can still page-break between and within entries). */
    .print-comment {
        margin-bottom: 9pt;
        page-break-inside: auto;
        break-inside: auto;
        /* Keep the author/date header glued to at least three lines of
           body so a comment never leaves its header stranded at the
           bottom of a page. */
        orphans: 3;
        widows: 3;
    }

    .print-comment:last-child {
        margin-bottom: 0;
    }

    /* Author left, date right, on one baseline above the body, with a
       hairline to separate the header from the content. */
    .print-comment-header {
        display: flex;
        align-items: baseline;
        justify-content: space-between;
        gap: 8pt;
        margin-bottom: 3pt;
        padding-bottom: 2pt;
        border-bottom: 1px solid #eee;
        break-after: avoid;
    }

    .print-comment-author {
        font-weight: var(--font-weight-semibold);
        color: #000;
    }

    .print-comment-date {
        color: #777;
        font-size: 8pt;
        white-space: nowrap;
    }

    .print-comment-body {
        color: #222;
    }

    .print-comment-content {
        color: #222;
    }

    /* Block-layout email body. Paragraphs and other block elements
       render naturally so the browser can break them across pages —
       which is the whole reason an HTML email gets this branch
       rather than the inline-`<p>` treatment below.

       `:deep(meta)` etc. is defence-in-depth: `sanitiseHtml` already
       drops them via the allow-list, but if a future profile relaxes
       that, the `display: none` here keeps them off the page. */
    .print-email-body {
        color: #222;
        font-size: 9pt;
        line-height: 1.45;
    }

    .print-email-body :deep(p),
    .print-email-body :deep(div) {
        display: block;
        margin: 0 0 4pt 0;
    }

    .print-email-body :deep(blockquote) {
        margin: 4pt 0 4pt 12pt;
        padding-left: 8pt;
        border-left: 2px solid #ccc;
        color: #555;
    }

    .print-email-body :deep(img) {
        max-width: 100%;
        max-height: 4in;
        height: auto;
    }

    .print-email-body :deep(meta),
    .print-email-body :deep(link),
    .print-email-body :deep(style),
    .print-email-body :deep(script),
    .print-email-body :deep(head),
    .print-email-body :deep(title) {
        display: none !important;
    }

    .print-comment-content :deep(p) {
        display: block;
        margin: 0 0 3pt 0;
    }

    .print-comment-content :deep(p:last-child) {
        margin-bottom: 0;
    }

    .print-comment-content :deep(ul),
    .print-comment-content :deep(ol) {
        display: block;
        margin: 2pt 0 2pt 12pt;
        padding-left: 0;
    }

    .print-comment-content :deep(li) {
        margin-bottom: 1pt;
    }

    .print-comment-content :deep(code) {
        background: #f0f0f0;
        padding: 0 2pt;
        font-size: 8pt;
    }

    .print-comment-content :deep(pre) {
        display: block;
        background: #f5f5f5;
        border: 1px solid #ddd;
        padding: 3pt 5pt;
        margin: 3pt 0;
        font-size: 8pt;
    }

    .print-comment-audio {
        color: #555;
        font-style: italic;
    }

    .print-attachments {
        color: #666;
        font-size: 8pt;
        margin-top: 3pt;
    }
}
</style>


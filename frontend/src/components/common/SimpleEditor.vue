<script setup lang="ts">
/**
 * SimpleEditor - A lightweight ProseMirror editor without collaboration
 *
 * Features:
 * - Markdown-like formatting (bold, italic, code, lists, etc.)
 * - Twemoji rendering
 * - @mention support with user search, #ticket references from the pool
 * - Ticket reference support (paste URLs or drag tickets)
 * - v-model binding
 */
import { ref, onMounted, onUnmounted, watch, nextTick } from 'vue';
import { EditorView } from 'prosemirror-view';
import { EditorState } from 'prosemirror-state';
import { commentSchema as schema } from '@/components/editor/schema';
import { tablesToTextHtml } from '@/components/editor/tableText';
import { keymap } from 'prosemirror-keymap';
import { baseKeymap, toggleMark } from 'prosemirror-commands';
import { history, undo, redo } from 'prosemirror-history';
import { twemojiPlugin } from '@/plugins/prosemirror-twemoji';
import { createPlaceholderPlugin } from '@/plugins/prosemirror-placeholder';
import { createMentionPlugins } from '@/plugins/prosemirror-mentions';
import MentionPicker from '@/components/editor/MentionPicker.vue';
import { createMentionViewPlugin } from '@/plugins/prosemirror-mention-view';
import {
  createTicketLinkPlugin,
  createTicketNumberInputRule,
} from '@/components/editor/ticketLinkPlugin';
import { createTicketDropIndicatorPlugin } from '@/components/editor/ticketDropIndicatorPlugin';
import { markInputRules } from '@/components/editor/markInputRules';
import { createPasteLinkPlugin } from '@/components/editor/linkTooltipPlugin';
import {
  inputRules,
  wrappingInputRule,
  textblockTypeInputRule,
  smartQuotes,
  emDash,
  ellipsis,
  undoInputRule,
} from 'prosemirror-inputrules';
import { DOMSerializer, DOMParser } from 'prosemirror-model';
import { parseInertHtml } from '@nosdesk/core/utils/inertHtml';

const props = withDefaults(defineProps<{
  modelValue: string;
  placeholder?: string;
  disabled?: boolean;
  minHeight?: string;
  maxHeight?: string;
}>(), {
  placeholder: '',
  disabled: false,
  minHeight: '80px',
  maxHeight: '300px',
});

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void;
  (e: 'submit'): void;
  /** Image / binary files extracted from a paste event. Fired from
   *  ProseMirror's `editorProps.handlePaste` so the editor's default
   *  paste pipeline (which would inline images as data: URLs or
   *  silently drop binary blobs) is short-circuited. The parent owns
   *  upload orchestration. */
  (e: 'pasteFiles', files: File[]): void;
}>();

/** Pull image File objects out of a ClipboardEvent.
 *
 *  `clipboardData.files` is the canonical accessor in modern browsers
 *  (Chrome / Firefox 63+ / Safari 13.1+ / Edge) and works for the
 *  screenshot tools we care about (macOS Cmd-Shift-Ctrl-4, Windows
 *  Snipping Tool, Linux Flameshot). The `items` iteration is a
 *  defensive fallback for the rare case where `files` is empty but
 *  `items` carries `kind === 'file'` entries (legacy WebKit behaviour
 *  that occasionally still surfaces on iframe / cross-origin paste).
 *
 *  Returns only image MIME types so URL pastes and rich-text pastes
 *  fall through to PM's default handling.
 */
function extractPastedImageFiles(event: ClipboardEvent): File[] {
  const cd = event.clipboardData;
  if (!cd) return [];

  const fromFiles = Array.from(cd.files).filter((f) => f.type.startsWith('image/'));
  if (fromFiles.length > 0) return fromFiles;

  const fromItems: File[] = [];
  for (const item of Array.from(cd.items)) {
    if (item.kind === 'file' && item.type.startsWith('image/')) {
      const f = item.getAsFile();
      if (f) fromItems.push(f);
    }
  }
  return fromItems;
}


const editorElement = ref<HTMLElement | null>(null);
const editorWrapper = ref<HTMLElement | null>(null);
const mentionPicker = ref<InstanceType<typeof MentionPicker> | null>(null);
let view: EditorView | null = null;
const getView = () => view;

// Build input rules for markdown-like shortcuts
function buildInputRules() {
  const rules = [
    ...smartQuotes,
    ellipsis,
    emDash,
    // > blockquote
    wrappingInputRule(/^\s*>\s$/, schema.nodes.blockquote),
    // - or * for bullet list
    wrappingInputRule(/^\s*([-*])\s$/, schema.nodes.bullet_list),
    // 1. for ordered list
    wrappingInputRule(
      /^(\d+)\.\s$/,
      schema.nodes.ordered_list,
      match => ({ order: +match[1] }),
      (match, node) => node.childCount + node.attrs.order === +match[1]
    ),
    // ``` for code block
    textblockTypeInputRule(/^```(\w+)?\s$/, schema.nodes.code_block, match => ({
      language: match[1] || null
    })),
    // # ## ### for headings
    textblockTypeInputRule(/^(#{1,6})\s$/, schema.nodes.heading, match => ({
      level: match[1].length
    })),
    // #123 followed by a space, when the pool knows the ticket
    createTicketNumberInputRule(schema),
    // **bold**, *italic*, `code`, [text](url)
    ...markInputRules(schema),
  ];
  return inputRules({ rules });
}

// Convert HTML to ProseMirror doc. Parsed off the page: the value can hold
// text a requester wrote, and elements built in the page's document would
// start loading.
function htmlToDoc(html: string) {
  if (!html) {
    return schema.node('doc', null, [schema.node('paragraph')]);
  }
  return DOMParser.fromSchema(schema).parse(parseInertHtml(html));
}

// Convert ProseMirror doc to HTML
function docToHtml(doc: any): string {
  const fragment = DOMSerializer.fromSchema(schema).serializeFragment(doc.content);
  const container = document.createElement('div');
  container.appendChild(fragment);
  return container.innerHTML;
}

// Initialize editor. The user list pre-warms via the composable's
// `immediate: true` watcher running once with the initial empty
// query, so no explicit prefetch is needed here.
onMounted(() => {
  if (!editorElement.value) return;

  const state = EditorState.create({
    doc: htmlToDoc(props.modelValue),
    plugins: [
      buildInputRules(),
      keymap({
        'Mod-z': undo,
        'Mod-y': redo,
        'Mod-Shift-z': redo,
        'Mod-b': toggleMark(schema.marks.strong),
        'Mod-i': toggleMark(schema.marks.em),
        'Mod-e': toggleMark(schema.marks.code),
        // Straight after Markdown became formatting, Backspace puts it back.
        Backspace: undoInputRule,
        'Mod-Enter': () => {
          emit('submit');
          return true;
        },
      }),
      // Mention plugins must come BEFORE baseKeymap to intercept Enter/Tab/Arrow keys
      ...createMentionPlugins({
        onStateChange: (state) => mentionPicker.value?.onStateChange(state),
        onKeyDown: (key) => mentionPicker.value?.onKeyDown(key) ?? false,
        triggers: ['@', '#'],
      }),
      keymap(baseKeymap),
      history(),
      createMentionViewPlugin(),
      // A web address pasted over selected text links it.
      createPasteLinkPlugin(),
      createTicketLinkPlugin(),
      createTicketDropIndicatorPlugin(),
      createPlaceholderPlugin(() => props.placeholder),
      twemojiPlugin,
    ],
  });

  view = new EditorView(editorElement.value, {
    state,
    editable: () => !props.disabled,
    dispatchTransaction(transaction) {
      if (!view) return;
      const newState = view.state.apply(transaction);
      view.updateState(newState);

      if (transaction.docChanged) {
        const html = docToHtml(newState.doc);
        emit('update:modelValue', html);
      }
    },
    // Comments hold no tables (they go out by email): a pasted one arrives
    // as text.
    transformPastedHTML: tablesToTextHtml,
    handlePaste(_view, event) {
      // Image-file paste: short-circuit PM's default paste pipeline
      // (which would otherwise inline a data: URL or drop the bytes
      // entirely) and let the parent attach the file as an upload.
      // Returning `true` tells PM "handled, don't apply the default
      // slice"; we return `false` for non-file pastes so URL, HTML
      // and plain-text content keep flowing through PM as normal.
      const files = extractPastedImageFiles(event);
      if (files.length === 0) return false;
      emit('pasteFiles', files);
      return true;
    },
    attributes: {
      class: 'simple-editor-content comment-prose',
      'data-placeholder': props.placeholder,
    },
  });
});

// Watch for external value changes
watch(() => props.modelValue, (newValue) => {
  if (!view) return;

  const currentHtml = docToHtml(view.state.doc);
  if (currentHtml !== newValue) {
    const newDoc = htmlToDoc(newValue);
    const tr = view.state.tr.replaceWith(0, view.state.doc.content.size, newDoc.content);
    view.dispatch(tr);
  }
});

// Watch disabled state
watch(() => props.disabled, () => {
  if (view) {
    view.setProps({ editable: () => !props.disabled });
  }
});

// Watch placeholder: it changes reactively (e.g. public <-> internal). The
// plugin re-reads it via getter on the next doc change; update the live
// attribute now so an empty editor reflects the switch immediately.
watch(() => props.placeholder, (newPlaceholder) => {
  if (view && view.dom.hasAttribute('data-placeholder')) {
    view.dom.setAttribute('data-placeholder', newPlaceholder);
  }
});

onUnmounted(() => {
  if (view) {
    view.destroy();
    view = null;
  }
});

// Expose focus method
const focus = () => {
  nextTick(() => {
    view?.focus();
  });
};

const clear = () => {
  if (!view) return;
  const emptyDoc = schema.node('doc', null, [schema.node('paragraph')]);
  const tr = view.state.tr.replaceWith(0, view.state.doc.content.size, emptyDoc.content);
  view.dispatch(tr);
  emit('update:modelValue', '');
};

defineExpose({ focus, clear });
</script>

<template>
  <div ref="editorWrapper" class="simple-editor-wrapper">
    <div
      ref="editorElement"
      class="simple-editor"
      :class="{ 'is-disabled': disabled }"
      :style="{
        minHeight: minHeight,
        maxHeight: maxHeight,
      }"
    />

    <MentionPicker ref="mentionPicker" :view="getView" />
  </div>
</template>

<style scoped>
.simple-editor-wrapper {
  position: relative;
}

.simple-editor {
  width: 100%;
  font-size: var(--text-sm);
  color: var(--color-primary);
  background-color: var(--color-surface);
  border: 1px solid var(--color-field-border);
  border-radius: 0.5rem;
  overflow-y: auto;
}

/* Under 16px, iOS zooms the page when the editor takes focus. */
@media (pointer: coarse) {
  .simple-editor {
    font-size: var(--text-base);
  }
}

.simple-editor :deep(.ProseMirror) {
  padding: 0.5rem 0.75rem;
  outline: none;
  position: relative;
}

.simple-editor :deep(.ProseMirror[data-placeholder]::before) {
  content: attr(data-placeholder);
  color: var(--color-tertiary);
  position: absolute;
  pointer-events: none;
}

.simple-editor:focus-within {
  outline: none;
  border-color: var(--color-accent-ui);
  box-shadow: 0 0 0 2px color-mix(in srgb, var(--color-accent) 25%, transparent);
}

.simple-editor.is-disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.simple-editor :deep(.simple-editor-content) {
  outline: none;
  min-height: 100%;
}

.simple-editor :deep(.simple-editor-content:empty::before) {
  content: attr(data-placeholder);
  color: var(--color-tertiary);
  pointer-events: none;
  position: absolute;
}

/* Mention typing highlight */
.simple-editor :deep(.mention-typing) {
  background-color: color-mix(in srgb, var(--color-accent) 15%, transparent);
  border-radius: 0.25rem;
}


/* Body typography is the shared .comment-prose (main.css). */

.simple-editor :deep(.ticket-drop-preview) {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 10px 12px;
  margin: 8px 0;
  background: var(--color-surface-alt);
  border: 2px dashed var(--color-accent-ui);
  border-radius: 6px;
  font-size: var(--text-xs-plus);
  line-height: 1.4;
  width: 100%;
  max-width: 100%;
  pointer-events: none;
  opacity: 0.85;
  animation: ticket-drop-preview-pulse 1.5s ease-in-out infinite;
  box-shadow: 0 0 12px rgba(var(--color-accent-rgb, 59, 130, 246), 0.3);
}

@keyframes ticket-drop-preview-pulse {
  0%, 100% {
    opacity: 0.75;
    box-shadow: 0 0 8px rgba(var(--color-accent-rgb, 59, 130, 246), 0.2);
  }
  50% {
    opacity: 0.95;
    box-shadow: 0 0 16px rgba(var(--color-accent-rgb, 59, 130, 246), 0.4);
  }
}

.simple-editor :deep(.ticket-drop-preview-header) {
  display: flex;
  align-items: center;
  gap: 8px;
}

.simple-editor :deep(.ticket-drop-preview-id) {
  font-weight: var(--font-weight-semibold);
  color: var(--color-accent-text);
  font-family: var(--font-mono, monospace);
  font-size: var(--text-xs);
  flex-shrink: 0;
}

.simple-editor :deep(.ticket-drop-preview-title) {
  color: var(--color-text-primary, #fff);
  font-weight: var(--font-weight-medium);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
}

.simple-editor :deep(.ticket-drop-preview-meta) {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
  font-size: var(--text-2xs);
}

.simple-editor :deep(.ticket-drop-preview-person) {
  color: var(--color-text-secondary, #aaa);
}

.simple-editor :deep(.ticket-drop-preview-label) {
  color: var(--color-text-tertiary, #666);
}

.simple-editor :deep(.ticket-drop-preview-status) {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: var(--text-2xs);
  padding: 2px 8px;
  border-radius: 4px;
  font-weight: var(--font-weight-medium);
  text-transform: capitalize;
}

.simple-editor :deep(.ticket-drop-preview-status-open) {
  background: var(--color-status-open-muted, rgba(59, 130, 246, 0.15));
  color: var(--color-status-open, #3b82f6);
}

.simple-editor :deep(.ticket-drop-preview-status-in-progress) {
  background: var(--color-status-in-progress-muted, rgba(245, 158, 11, 0.15));
  color: var(--color-status-in-progress, #f59e0b);
}

.simple-editor :deep(.ticket-drop-preview-status-closed) {
  background: var(--color-status-closed-muted, rgba(34, 197, 94, 0.15));
  color: var(--color-status-closed, #22c55e);
}

.simple-editor :deep(.ticket-drop-preview-priority) {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: var(--text-2xs);
  padding: 2px 8px;
  border-radius: 4px;
  font-weight: var(--font-weight-medium);
}

.simple-editor :deep(.ticket-drop-preview-priority-high) {
  background: var(--color-priority-high-muted, rgba(239, 68, 68, 0.15));
  color: var(--color-priority-high, #ef4444);
}

.simple-editor :deep(.ticket-drop-preview-priority-medium) {
  background: var(--color-priority-medium-muted, rgba(245, 158, 11, 0.15));
  color: var(--color-priority-medium, #f59e0b);
}

.simple-editor :deep(.ticket-drop-preview-priority-low) {
  background: var(--color-priority-low-muted, rgba(34, 197, 94, 0.15));
  color: var(--color-priority-low, #22c55e);
}

.simple-editor :deep(.ticket-drop-preview-skeleton) {
  display: inline-block;
  height: 14px;
  min-width: 80px;
  background: linear-gradient(
    90deg,
    var(--color-surface-hover) 25%,
    var(--color-surface-alt) 50%,
    var(--color-surface-hover) 75%
  );
  background-size: 200% 100%;
  animation: ticket-drop-skeleton-shimmer 1.5s ease-in-out infinite;
  border-radius: 4px;
}

@keyframes ticket-drop-skeleton-shimmer {
  0% { background-position: 200% 0; }
  100% { background-position: -200% 0; }
}
</style>

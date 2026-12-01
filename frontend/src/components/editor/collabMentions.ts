/**
 * How a collaborative document's `@` and `#` pickers are set up. Kept apart
 * from CollaborativeEditor so tests run the same options the editor does.
 */
import type { Transaction } from 'prosemirror-state'
import { ySyncPluginKey } from 'y-prosemirror'
import type { CollabDocKind } from '@nosdesk/core/utils/collabDocId'
import type { MentionPluginOptions, MentionTrigger } from '@/plugins/prosemirror-mentions'

/**
 * A transaction y-prosemirror made from a Yjs change: a collaborator's edit
 * arriving, or an undo. Neither is the person here typing.
 */
export function isYjsChange(tr: Transaction): boolean {
  return tr.getMeta(ySyncPluginKey)?.isChangeOrigin === true
}

/**
 * Ticket notes suggest tickets on `#` as well as people on `@`. A ticket is
 * linked only when the person picks it, so "#123" typed and left alone stays
 * text. Docs pages keep `@` only.
 */
export function collabMentionTriggers(kind: CollabDocKind | null): MentionTrigger[] {
  return kind === 'ticket' ? ['@', '#'] : ['@']
}

export function collabMentionOptions(
  kind: CollabDocKind | null,
  handlers: Pick<MentionPluginOptions, 'onStateChange' | 'onKeyDown'>,
): MentionPluginOptions {
  return { ...handlers, triggers: collabMentionTriggers(kind), isRemote: isYjsChange }
}

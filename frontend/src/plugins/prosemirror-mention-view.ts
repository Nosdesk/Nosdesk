/**
 * ProseMirror Mention NodeView Plugin
 *
 * Renders mention nodes with user avatar and name as inline chips.
 * Also exports utilities for enhancing static HTML with mention rendering.
 */
import { Plugin } from 'prosemirror-state';
import type { Node as PMNode } from 'prosemirror-model';
import type { EditorView, NodeView } from 'prosemirror-view';
import { isAllowedImageSrc } from '@/composables/useSanitise';
import { assetUrl } from '@nosdesk/core/transport';
import * as pool from '@nosdesk/core/sync/pool';
import { personName, unseenPersonLabel, type NamedPerson } from '@nosdesk/core/utils/personName';

// Navigation handler for mention clicks
let mentionNavigationHandler: ((uuid: string) => void) | null = null;

/**
 * Set the navigation handler for mention clicks
 */
export function setMentionNavigationHandler(handler: (uuid: string) => void): void {
  mentionNavigationHandler = handler;
}

/**
 * Get initials from a name for the avatar fallback
 */
function getInitials(name: string): string {
  if (!name) return '?';
  const parts = name.trim().split(/\s+/);
  if (parts.length === 1) {
    return parts[0].charAt(0).toUpperCase();
  }
  return (parts[0].charAt(0) + parts[parts.length - 1].charAt(0)).toUpperCase();
}

/**
 * Generate a consistent color from a string (uuid or name)
 */
function stringToColor(str: string): string {
  if (!str) return '#6366f1';
  let hash = 0;
  for (let i = 0; i < str.length; i++) {
    hash = str.charCodeAt(i) + ((hash << 5) - hash);
  }
  const colors = [
    '#6366f1', // indigo
    '#8b5cf6', // violet
    '#ec4899', // pink
    '#f43f5e', // rose
    '#f97316', // orange
    '#eab308', // yellow
    '#22c55e', // green
    '#14b8a6', // teal
    '#06b6d4', // cyan
    '#3b82f6', // blue
  ];
  return colors[Math.abs(hash) % colors.length];
}

interface MentionedPerson extends NamedPerson {
  avatar_url?: string | null
  avatar_thumb?: string | null
}

/**
 * Who a mention names, as they are now. A mention stores only the person's
 * key; their name and photo come from the workspace's people in the sync
 * pool, so a renamed person reads with their new name and an erased one as
 * "Erased person". Older mentions also stored a name and photo: those are
 * the fallback for someone the pool doesn't hold. With neither (a requester's
 * pool holds only the people they may know of), the mention reads "Someone".
 */
export function mentionDisplay(
  uuid: string,
  storedName: string | null,
  storedAvatarUrl: string | null,
): { name: string; avatarUrl: string | null } {
  const person = pool.get<MentionedPerson>('user', uuid);
  if (person) {
    return {
      name: personName(person, storedName ?? ''),
      avatarUrl: person.erased_at ? null : person.avatar_thumb || person.avatar_url || null,
    };
  }
  return { name: storedName || unseenPersonLabel(), avatarUrl: storedAvatarUrl };
}

/**
 * Create the inner content for a mention chip (avatar + name)
 */
function createMentionContent(uuid: string, name: string, avatarUrl: string | null): DocumentFragment {
  const fragment = document.createDocumentFragment();

  // Create avatar element
  const avatar = document.createElement('span');
  avatar.className = 'mention-avatar';

  const appendFallback = () => {
    const fallback = document.createElement('span');
    fallback.className = 'mention-avatar-fallback';
    fallback.textContent = getInitials(name);
    fallback.style.backgroundColor = stringToColor(uuid);
    avatar.appendChild(fallback);
  };

  // The avatar URL rides in the mention node's attrs, so it comes out of the
  // collaborative document and any collaborator can set it. An off-origin
  // src would make every viewer's browser fetch an attacker-chosen URL,
  // leaking their IP and a read-receipt timestamp. Same allowlist the
  // markdown/comment paths use.
  if (avatarUrl && isAllowedImageSrc(avatarUrl)) {
    const img = document.createElement('img');
    // Resolved for the platform: a stored avatar path loads in the mobile app too.
    // eslint-disable-next-line no-restricted-syntax
    img.src = assetUrl(avatarUrl);
    img.alt = name;
    img.className = 'mention-avatar-img';
    img.onerror = () => {
      img.style.display = 'none';
      appendFallback();
    };
    avatar.appendChild(img);
  } else {
    appendFallback();
  }

  // Create name element
  const nameSpan = document.createElement('span');
  nameSpan.className = 'mention-name';
  nameSpan.textContent = name;

  fragment.appendChild(avatar);
  fragment.appendChild(nameSpan);

  return fragment;
}

/**
 * Enhance all mention elements in a container with avatar rendering.
 * Call this after rendering HTML that contains mention spans.
 */
export function enhanceMentions(container: HTMLElement): void {
  // Find all mention elements (both legacy .mention and new .mention-chip)
  const mentions = container.querySelectorAll('[data-uuid]:not([data-enhanced])');

  mentions.forEach((el) => {
    const element = el as HTMLElement;
    const uuid = element.getAttribute('data-uuid');
    if (!uuid) return;
    const { name, avatarUrl } = mentionDisplay(
      uuid,
      element.getAttribute('data-name') || element.textContent?.replace('@', '') || null,
      element.getAttribute('data-avatar-url') || null,
    );

    // Mark as enhanced to avoid re-processing
    element.setAttribute('data-enhanced', 'true');

    // Clear existing content and add chip styling
    element.textContent = '';
    element.className = 'mention-chip';

    // Add the avatar and name
    element.appendChild(createMentionContent(uuid, name, avatarUrl));

    // Add click handler
    element.addEventListener('click', (e) => {
      e.preventDefault();
      e.stopPropagation();
      if (mentionNavigationHandler) {
        mentionNavigationHandler(uuid);
      }
    });
  });
}

class MentionNodeView implements NodeView {
  dom: HTMLElement;

  constructor(node: PMNode, _view: EditorView, _getPos: () => number | undefined) {
    const { uuid } = node.attrs;
    const { name, avatarUrl } = mentionDisplay(uuid, node.attrs.name || null, node.attrs.avatarUrl || null);

    // Create the container. The node stores the key alone; the name and
    // photo are shown, never written back.
    this.dom = document.createElement('span');
    this.dom.className = 'mention-chip';
    this.dom.setAttribute('data-mention', 'true');
    this.dom.setAttribute('data-uuid', uuid);
    this.dom.contentEditable = 'false';

    // Add avatar and name using shared function
    this.dom.appendChild(createMentionContent(uuid, name, avatarUrl));

    // Add click handler for navigation
    this.dom.addEventListener('click', (e) => {
      e.preventDefault();
      e.stopPropagation();
      if (mentionNavigationHandler) {
        mentionNavigationHandler(uuid);
      }
    });
  }

  // Prevent editing inside the mention
  stopEvent() {
    return true;
  }

  // Node is immutable, ignore selection changes
  ignoreMutation() {
    return true;
  }
}

/**
 * Create the mention view plugin
 */
export function createMentionViewPlugin(): Plugin {
  return new Plugin({
    props: {
      nodeViews: {
        mention: (node, view, getPos) => new MentionNodeView(node, view, getPos),
      },
    },
  });
}

export default createMentionViewPlugin;

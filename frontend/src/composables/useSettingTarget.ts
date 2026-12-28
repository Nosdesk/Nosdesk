/**
 * Lands a settings link on its row: `/admin/regional#regional-time-zone`
 * scrolls to the element with `data-setting-anchor="regional-time-zone"` (or,
 * for Setup's sections, `id="setup-email"`), marks it for a moment and moves
 * focus to it, so a screen reader reads the row it arrived at.
 *
 * Rows often draw after their data loads, so it waits for the element (up to
 * `timeoutMs`) rather than looking once. A row that never appears (a section
 * this person can't see here) leaves the page as it is: the link still
 * reached the right page.
 *
 * Call it from the layout that owns the scrolling area: AdminLayout for
 * admin pages, ProfileSettingsView for personal settings.
 */
import { onBeforeUnmount, ref, watch } from 'vue'
import { useRoute } from 'vue-router'

export const SETTING_TARGET_CLASS = 'setting-target'

/**
 * Bumped to land again on the address already open: a person who scrolled
 * away, or changed tab (which only replaces the address), picks the same
 * result, and a push to the current address is no navigation at all.
 */
export const settingTargetRequests = ref(0)

export function requestSettingTarget(): void {
  settingTargetRequests.value++
}
const MARK_MS = 2400

function cssEscape(value: string): string {
  return typeof CSS !== 'undefined' && CSS.escape ? CSS.escape(value) : value.replace(/["\\]/g, '\\$&')
}

/** The element an anchor names, or null. */
export function findSettingAnchor(anchor: string, root: ParentNode = document): HTMLElement | null {
  if (!anchor) return null
  return (
    root.querySelector<HTMLElement>(`[data-setting-anchor="${cssEscape(anchor)}"]`) ??
    (root instanceof Document ? root.getElementById(anchor) : root.querySelector<HTMLElement>(`#${cssEscape(anchor)}`))
  )
}

/** Wait for an anchor's element to exist. Resolves null after `timeoutMs`. */
export function waitForSettingAnchor(anchor: string, timeoutMs = 4000): Promise<HTMLElement | null> {
  const found = findSettingAnchor(anchor)
  if (found || typeof MutationObserver === 'undefined') return Promise.resolve(found)
  return new Promise((resolve) => {
    const observer = new MutationObserver(() => {
      const el = findSettingAnchor(anchor)
      if (el) finish(el)
    })
    const timer = setTimeout(() => finish(null), timeoutMs)
    function finish(el: HTMLElement | null) {
      observer.disconnect()
      clearTimeout(timer)
      resolve(el)
    }
    observer.observe(document.body, { childList: true, subtree: true })
  })
}

/** Scroll to the row, mark it and move focus to it. */
export function markSettingTarget(el: HTMLElement): () => void {
  const reduce = typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
  el.scrollIntoView?.({ block: 'center', behavior: reduce ? 'auto' : 'smooth' })
  if (!el.hasAttribute('tabindex')) el.setAttribute('tabindex', '-1')
  el.focus({ preventScroll: true })
  el.classList.add(SETTING_TARGET_CLASS)
  const timer = setTimeout(() => el.classList.remove(SETTING_TARGET_CLASS), MARK_MS)
  return () => {
    clearTimeout(timer)
    el.classList.remove(SETTING_TARGET_CLASS)
  }
}

export function useSettingTarget(options: { timeoutMs?: number } = {}): void {
  const route = useRoute()
  let undo: (() => void) | null = null
  let run = 0

  watch(
    [() => route.hash, settingTargetRequests],
    async ([hash]) => {
      const anchor = decodeURIComponent(hash.replace(/^#/, ''))
      const mine = ++run
      undo?.()
      undo = null
      if (!anchor) return
      const el = await waitForSettingAnchor(anchor, options.timeoutMs)
      if (!el || mine !== run) return
      undo = markSettingTarget(el)
    },
    { immediate: true },
  )

  onBeforeUnmount(() => {
    run++
    undo?.()
  })
}

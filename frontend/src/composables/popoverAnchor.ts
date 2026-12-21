/**
 * Anchor and placement vocabulary for `<Popover>` and the surfaces built
 * on it (`ResponsiveMenu`, `HoverCard`, `BaseDropdown`). Positioning
 * itself is Reka UI's (floating-ui); these types are the consumer-facing
 * contract that predates it and did not need to change.
 */
export type PopoverPlacement =
  | 'top-start'
  | 'top-end'
  | 'top'
  | 'bottom-start'
  | 'bottom-end'
  | 'bottom'
  | 'right-start'
  | 'right-end'
  | 'right'

export interface PopoverAnchorElement {
  type: 'element'
  /** Function (not ref) so consumers can return a `getBoundingClientRect`-able
   * source, usually `() => triggerRef.value`. */
  element: () => HTMLElement | null
}

/** A fixed viewport coordinate: right-click menus, click-anchored action
 * menus. Stale on scroll; consumers usually close the popover instead of
 * repositioning (`reactToScroll="close"`). */
export interface PopoverAnchorPoint {
  type: 'point'
  x: number
  y: number
}

/** A rect read again each time the surface is placed: a caret or a text
 * range, which has no element of its own. It keeps its height, so a surface
 * that flips above it clears the line. */
export interface PopoverAnchorRect {
  type: 'rect'
  /** Null when there is nothing to point at (the text is gone). */
  rect: () => DOMRect | null
  /** The element the rect is in, for scroll and resize tracking. */
  contextElement: () => Element | null
}

export type PopoverAnchor = PopoverAnchorElement | PopoverAnchorPoint | PopoverAnchorRect

/** What floating-ui measures: a virtual element, positioned by its rect. */
export interface FloatingReference {
  getBoundingClientRect: () => DOMRect
  /** The real element behind it, for scroll and resize tracking. */
  contextElement?: Element
}

/**
 * Turn an anchor + placement into what Reka's popper wants: a floating
 * reference and a side/align pair. Shared by `Popover` and `ResponsiveMenu`.
 *
 * The reference is never undefined. Reka's DropdownMenuContent passes it on
 * through MenuContent, which fixes the props it forwards when it first
 * renders and leaves out undefined ones. A trigger that mounts after its
 * menu (the ticket header's does while the sync pool fills) would never
 * reach the popper, which then stays parked off-screen. So an element
 * anchor becomes a virtual element that looks the element up each time
 * floating-ui measures it.
 */
export function floatingFrom(anchor: PopoverAnchor, placement: PopoverPlacement) {
  const side: 'top' | 'bottom' | 'right' = placement.startsWith('top') ? 'top' : placement.startsWith('right') ? 'right' : 'bottom'
  const align: 'start' | 'center' | 'end' = placement.endsWith('-start')
    ? 'start'
    : placement.endsWith('-end')
      ? 'end'
      : 'center'
  return { side, align, reference: referenceFor(anchor) }
}

function referenceFor(anchor: PopoverAnchor): FloatingReference {
  switch (anchor.type) {
    case 'element':
      return {
        getBoundingClientRect: () => anchor.element()?.getBoundingClientRect() ?? new DOMRect(),
        get contextElement() {
          return anchor.element() ?? undefined
        },
      }
    case 'rect':
      return {
        getBoundingClientRect: () => anchor.rect() ?? new DOMRect(),
        get contextElement() {
          return anchor.contextElement() ?? undefined
        },
      }
    case 'point':
      return { getBoundingClientRect: () => new DOMRect(anchor.x, anchor.y, 0, 0) }
  }
}

/** Anchor element for outside-dismiss filtering and focus restore. */
export function anchorElementOf(anchor: PopoverAnchor): HTMLElement | null {
  return anchor.type === 'element' ? anchor.element() : null
}

const FOCUSABLE =
  'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'

/**
 * Where focus goes back to when a surface closes from the keyboard: the
 * anchor itself when it is focusable, else the first focusable control
 * inside it (consumers often anchor to a wrapper for width matching).
 */
export function restoreFocusTo(anchor: PopoverAnchor): void {
  const el = anchorElementOf(anchor)
  if (!el) return
  const target = el.matches(FOCUSABLE) ? el : el.querySelector<HTMLElement>(FOCUSABLE)
  target?.focus?.()
}

/**
 * Whether focus has already left a closing surface for somewhere else, as
 * when a menu pick focuses the editor or opens a dialog. Focus still inside
 * the surface, or dropped to the body, has not moved on, and goes back to
 * the anchor.
 */
export function focusMovedOn(surface: EventTarget | null): boolean {
  const active = document.activeElement
  if (!active || active === document.body) return false
  return !(surface instanceof Node && surface.contains(active))
}

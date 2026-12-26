/**
 * Central icon registry. Adding a new icon? Read this first.
 *
 * Principles (Tonsky's "Tahoe icons" rules, slightly adapted):
 *
 * 1. One action -> one icon, app-wide. Cut, copy, paste, delete,
 *    save, etc. should look the same in every menu and toolbar.
 *    If you need a new icon for an action that already has one
 *    elsewhere, reuse the existing key — don't add a parallel.
 *
 * 2. Paired opposites use complementary metaphors. Open/close,
 *    star/unstar, subscribe/unsubscribe, archive/restore. The
 *    icon either flips visibly (filled vs outline) or carries a
 *    distinct but related glyph. Do not use the same icon for
 *    both sides of the pair.
 *
 * 3. Reserve icons for frequent or complex actions. If a menu
 *    has 12 items and they all carry icons, none of them stand
 *    out. Decorative icons that don't aid recognition belong
 *    in the bin.
 *
 * 4. Clear metaphors only. If you can't find a familiar visual
 *    for an action, ship it without an icon. A confusing icon
 *    is worse than no icon.
 *
 * 5. No text-as-icon. No system-element confusion (cursors,
 *    OS arrows, ellipsis-as-action).
 *
 * Path conventions:
 *   - 24x24 viewBox
 *   - stroke-based unless an icon is conventionally filled
 *     (star, three-dot menu)
 *   - Use the consumer's `currentColor` — never hard-code colors
 *
 * Add new entries below in alphabetical order. The `IconName`
 * type is derived automatically.
 */

export interface IconDef {
  /** SVG path `d` attribute. May contain multiple subpaths. */
  d: string
  /** When true, render as `fill="currentColor"` instead of stroke. */
  filled?: boolean
}

export const ICON_REGISTRY = {
  /** Three horizontal sliders, "your account preferences". Used
   * on the user-menu Account row. Sliders read as "adjust the
   * things that belong to you", which is more specific than a
   * generic gear and crucially doesn't duplicate the View Profile
   * affordance directly above (which already represents identity). */
  account: {
    d: 'M10.5 6h9.75M10.5 6a1.5 1.5 0 11-3 0m3 0a1.5 1.5 0 10-3 0M3.75 6H7.5m3 12h9.75m-9.75 0a1.5 1.5 0 01-3 0m3 0a1.5 1.5 0 00-3 0m-3.75 0H7.5m9-6h3.75m-3.75 0a1.5 1.5 0 01-3 0m3 0a1.5 1.5 0 00-3 0m-9.75 0h9.75',
  },
  add: { d: 'M12 4.5v15m7.5-7.5h-15' },
  /** Centred lines, "align the column's text to the centre" (table cells). */
  alignCenter: { d: 'M4 6h16M7 12h10M5 18h14' },
  /** Lines flush left, "align text left" (table cells). */
  alignLeft: { d: 'M4 6h16M4 12h10M4 18h14' },
  /** Lines flush right, "align text right" (table cells). */
  alignRight: { d: 'M4 6h16M10 12h10M6 18h14' },
  /** Down arrow, "move down". Same strokes as `arrowUp`. */
  arrowDown: { d: 'M19.5 13.5 12 21m0 0-7.5-7.5M12 21V3' },
  /** Left arrow, "move left". Same strokes as `arrowUp`. */
  arrowLeft: { d: 'M10.5 19.5 3 12m0 0 7.5-7.5M3 12h18' },
  /** Right arrow, "move right". Same strokes as `arrowUp`. */
  arrowRight: { d: 'M13.5 4.5 21 12m0 0-7.5 7.5M21 12H3' },
  /** Up arrow, "send / submit" — the composer's send action. Straight lines
   * (no paper-plane curves) for the sleek, real-time feel. */
  arrowUp: { d: 'M4.5 10.5 12 3m0 0 7.5 7.5M12 3v18' },
  /** 2x2 grid, "administration / system control panel". The
   * established control-panel convention (Vercel, Supabase, most
   * cloud consoles). Reads as "see and manage everything at once",
   * which matches what AdminIndexView actually renders (a grid of
   * admin sections). Distinct from `lock` (ACL on a single thing)
   * and from `settings` (cog = generic configure). */
  admin: {
    d: 'M3.75 6A2.25 2.25 0 016 3.75h2.25A2.25 2.25 0 0110.5 6v2.25a2.25 2.25 0 01-2.25 2.25H6a2.25 2.25 0 01-2.25-2.25V6zM3.75 15.75A2.25 2.25 0 016 13.5h2.25a2.25 2.25 0 012.25 2.25V18a2.25 2.25 0 01-2.25 2.25H6A2.25 2.25 0 013.75 18v-2.25zM13.5 6a2.25 2.25 0 012.25-2.25H18A2.25 2.25 0 0120.25 6v2.25A2.25 2.25 0 0118 10.5h-2.25a2.25 2.25 0 01-2.25-2.25V6zM13.5 15.75a2.25 2.25 0 012.25-2.25H18a2.25 2.25 0 012.25 2.25V18A2.25 2.25 0 0118 20.25h-2.25A2.25 2.25 0 0113.5 18v-2.25z',
  },
  /** Code-bracket inside a window — "API surface / programmatic
   * access". Used on the API tokens admin entry. */
  api: {
    d: 'M8 9l3 3-3 3m5 0h3M5 20h14a2 2 0 002-2V6a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z',
  },
  archive: {
    d: 'M20.25 7.5l-.625 10.632a2.25 2.25 0 01-2.247 2.118H6.622a2.25 2.25 0 01-2.247-2.118L3.75 7.5M10 11.25h4M3.375 7.5h17.25c.621 0 1.125-.504 1.125-1.125v-1.5c0-.621-.504-1.125-1.125-1.125H3.375c-.621 0-1.125.504-1.125 1.125v1.5c0 .621.504 1.125 1.125 1.125z',
  },
  /** @-symbol for "you were mentioned". The classic web idiom; no
   * other glyph reads as unambiguously as @. */
  at: {
    d: 'M16.5 12a4.5 4.5 0 11-9 0 4.5 4.5 0 019 0zm0 0c0 1.657 1.007 3 2.25 3S21 13.657 21 12a9 9 0 10-2.636 6.364M16.5 12V8.25',
  },
  bell: {
    d: 'M14.857 17.082a23.848 23.848 0 005.454-1.31A8.967 8.967 0 0118 9.75v-.7V9A6 6 0 006 9v.75a8.967 8.967 0 01-2.312 6.022c1.733.64 3.56 1.085 5.455 1.31m5.714 0a24.255 24.255 0 01-5.714 0m5.714 0a3 3 0 11-5.714 0',
  },
  /** Two-lobed B, "bold" in the editor toolbar. A letterform, which
   * principle 5 normally forbids; typographic controls are the one
   * place where the letter is the established metaphor (every word
   * processor), so `bold`, `italic`, `text` and `listOrdered` carry
   * this exception. Path is the Lucide glyph the toolbar has always
   * shipped; the Heroicons outline `bold` overdraws itself at
   * stroke 2. */
  bold: { d: 'M6 4h8a4 4 0 010 8H6zM6 12h9a4 4 0 010 8H6z' },
  /** Open book — the "documentation / knowledge base" concept,
   * app-wide. Matches the Documentation nav section so converting a
   * ticket note into a doc page reads as "send this to the docs". */
  book: {
    d: 'M12 6.253v13m0-13C10.832 5.477 9.246 5 7.5 5S4.168 5.477 3 6.253v13C4.168 18.477 5.754 18 7.5 18s3.332.477 4.5 1.253m0-13C13.168 5.477 14.754 5 16.5 5c1.747 0 3.332.477 4.5 1.253v13C19.832 18.477 18.247 18 16.5 18c-1.746 0-3.332.477-4.5 1.253',
  },
  /** Office building, "a client": an organisation the workspace serves
   * (the Clients link, a client hit in search). Heroicons
   * `building-office`. Distinct from `team` (people) and `mapPin` (a
   * place): a client is neither. */
  building: {
    d: 'M3.75 21h16.5M4.5 3h15M5.25 3v18m13.5-18v18M9 6.75h1.5m-1.5 3h1.5m-1.5 3h1.5m3-6H15m-1.5 3H15m-1.5 3H15M9 21v-3.375c0-.621.504-1.125 1.125-1.125h3.75c.621 0 1.125.504 1.125 1.125V21',
  },
  /** Calendar grid with day-tick marks. Used wherever a surface
   * places tickets onto specific days (the Calendar built-in view,
   * due-date picker headers). Distinct from `clock` (a generic
   * time/duration metaphor); calendar always means "this is on a
   * date". */
  calendar: {
    d: 'M6.75 3v2.25M17.25 3v2.25M3 18.75V7.5a2.25 2.25 0 012.25-2.25h13.5A2.25 2.25 0 0121 7.5v11.25m-18 0A2.25 2.25 0 005.25 21h13.5A2.25 2.25 0 0021 18.75m-18 0v-7.5A2.25 2.25 0 015.25 9h13.5A2.25 2.25 0 0121 11.25v7.5',
  },
  /** Camera body with lens, "change this picture". The hover overlay
   * on avatar and banner uploads (UserProfileCard). Distinct from
   * `photo` (a picture placeholder, no capture implied). */
  camera: {
    d: 'M6.827 6.175A2.31 2.31 0 015.186 7.23c-.38.054-.757.112-1.134.175C2.999 7.58 2.25 8.507 2.25 9.574V18a2.25 2.25 0 002.25 2.25h15A2.25 2.25 0 0021.75 18V9.574c0-1.067-.75-1.994-1.802-2.169a47.865 47.865 0 00-1.134-.175 2.31 2.31 0 01-1.64-1.055l-.822-1.316a2.192 2.192 0 00-1.736-1.039 48.774 48.774 0 00-5.232 0 2.192 2.192 0 00-1.736 1.039l-.821 1.316zM16.5 12.75a4.5 4.5 0 11-9 0 4.5 4.5 0 019 0zM18.75 10.5h.008v.008h-.008V10.5z',
  },
  /** Checkmark, used for "mark as read" affordances and confirm
   * states. Reserved for the "this is now done / acknowledged"
   * meaning so it doesn't get confused with selection (which
   * uses `<input type="checkbox">` styling, not this icon). */
  check: { d: 'M4.5 12.75l6 6 9-13.5' },
  /** Outline circle with a checkmark, "success / completed". Distinct
   * from `check` (bare checkmark, "done acknowledged") because the
   * circle reads as a status badge rather than an action result. */
  checkCircle: {
    d: 'M9 12.75L11.25 15 15 9.75M21 12a9 9 0 11-18 0 9 9 0 0118 0z',
  },
  /** Two chevrons pointing left, "collapse the sidebar". Pairs with
   * `chevronDoubleRight` (expand). Single chevrons stay for
   * navigation within a page. */
  chevronDoubleLeft: { d: 'M18.75 4.5l-7.5 7.5 7.5 7.5m-6-15L5.25 12l7.5 7.5' },
  /** Two chevrons pointing right, "expand the sidebar". */
  chevronDoubleRight: { d: 'M5.25 4.5l7.5 7.5-7.5 7.5m6-15l7.5 7.5-7.5 7.5' },
  chevronDown: {
    d: 'M19.5 8.25l-7.5 7.5-7.5-7.5',
  },
  chevronLeft: {
    d: 'M15.75 19.5L8.25 12l7.5-7.5',
  },
  chevronRight: {
    d: 'M8.25 4.5l7.5 7.5-7.5 7.5',
  },
  chevronUp: {
    d: 'M4.5 15.75l7.5-7.5 7.5 7.5',
  },
  /** Outer ring with a centered dot — GitHub's "issue opened"
   * convention. Reads as a timestamp marker ("this came into
   * being on this date"), distinct from `clock` (time-elapsed-
   * since) and `add` (action: create new). Use for created /
   * opened / origin-point timestamps. */
  circleDot: {
    d: 'M21 12a9 9 0 11-18 0 9 9 0 0118 0zM14.5 12a2.5 2.5 0 11-5 0 2.5 2.5 0 015 0z',
  },
  /** Clipboard holding a ticked page, "insert a saved reply". The
   * trigger on the comment composer's saved-replies picker. Not a
   * ticket glyph: tickets are `ticket`, wherever they appear. */
  clipboardCheck: {
    d: 'M11.35 3.836c-.065.21-.1.433-.1.664 0 .414.336.75.75.75h4.5a.75.75 0 00.75-.75 2.25 2.25 0 00-.1-.664m-5.8 0A2.251 2.251 0 0113.5 2.25H15c1.012 0 1.867.668 2.15 1.586m-5.8 0c-.376.023-.75.05-1.124.08C9.095 4.01 8.25 4.973 8.25 6.108V8.25m8.9-4.414c.376.023.75.05 1.124.08 1.131.094 1.976 1.057 1.976 2.192V16.5A2.25 2.25 0 0118 18.75h-2.25m-7.5-10.5H4.875c-.621 0-1.125.504-1.125 1.125v11.25c0 .621.504 1.125 1.125 1.125h9.75c.621 0 1.125-.504 1.125-1.125V18.75m-7.5-10.5h6.375c.621 0 1.125.504 1.125 1.125v9.375m-8.25-3l1.5 1.5 3-3.75',
  },
  /** Plain clock face, "time / scheduled / last-synced". Distinct
   * from `history` (timeline checkmark) which means "an event log
   * exists for this thing"; clock means "this is time-related". */
  clock: {
    d: 'M12 6v6h4.5m4.5 0a9 9 0 11-18 0 9 9 0 0118 0z',
  },
  close: { d: 'M6 18L18 6M6 6l12 12' },
  /** A column with an arrow on its left, "insert a column left". */
  columnLeft: { d: 'M13.5 3h5A1.5 1.5 0 0120 4.5v15a1.5 1.5 0 01-1.5 1.5h-5a1.5 1.5 0 01-1.5-1.5v-15A1.5 1.5 0 0113.5 3zM3 12h6M6 9l-3 3 3 3' },
  /** A column with an arrow on its right, "insert a column right". */
  columnRight: { d: 'M5.5 3h5A1.5 1.5 0 0112 4.5v15a1.5 1.5 0 01-1.5 1.5h-5A1.5 1.5 0 014 19.5v-15A1.5 1.5 0 015.5 3zM21 12h-6M18 9l3 3-3 3' },
  /** Speech bubble for "comment added". Distinct from `at`
   * (mention) so the notification list scans cleanly when both
   * appear in the same group. */
  comment: {
    d: 'M2.25 12.76c0 1.6 1.123 2.994 2.707 3.227 1.068.157 2.148.279 3.238.364.466.037.893.281 1.153.671L12 21l2.652-3.978c.26-.39.687-.634 1.153-.67 1.09-.086 2.17-.208 3.238-.365 1.584-.233 2.707-1.626 2.707-3.228V6.741c0-1.602-1.123-2.995-2.707-3.228A48.394 48.394 0 0012 3c-2.392 0-4.744.175-7.043.513C3.373 3.746 2.25 5.14 2.25 6.741v6.018z',
  },
  /** Generic clipboard, "copy this to clipboard". The plain
   * variant; for the document-with-text-lines flavour used to
   * indicate "copy as markdown" specifically, see `copyMd`. */
  copy: {
    d: 'M8.25 7.5V6.108c0-1.135.845-2.098 1.976-2.192.373-.03.748-.057 1.123-.08M15.75 18H18a2.25 2.25 0 002.25-2.25V6.108c0-1.135-.845-2.098-1.976-2.192a48.424 48.424 0 00-1.123-.08M15.75 18.75v-1.875a3.375 3.375 0 00-3.375-3.375h-1.5a1.125 1.125 0 01-1.125-1.125v-1.5A3.375 3.375 0 006.375 7.5H5.25m11.9-3.664A2.251 2.251 0 0015 2.25h-1.5a2.251 2.251 0 00-2.15 1.586m5.8 0c.065.21.1.433.1.664v.75h-6V4.5c0-.231.035-.454.1-.664M6.75 7.5H4.875c-.621 0-1.125.504-1.125 1.125v12c0 .621.504 1.125 1.125 1.125h9.75c.621 0 1.125-.504 1.125-1.125V16.5a9 9 0 00-9-9z',
  },
  copyMd: {
    d: 'M9 12h6m-6 3.75h6M9 8.25h6M5.625 4.5h12.75c.621 0 1.125.504 1.125 1.125v12.75c0 .621-.504 1.125-1.125 1.125H5.625a1.125 1.125 0 01-1.125-1.125V5.625c0-.621.504-1.125 1.125-1.125z',
  },
  /** Segmented ring around a dot, "cycle / sprint": a bounded run of
   * work that repeats. Linear's convention. Used on the ticket
   * preview pane's cycle row and anywhere a ticket shows the cycle
   * it belongs to. The ring is eight arc dashes so it needs no
   * stroke-dasharray; the dot is a zero-length round-capped stroke.
   * Distinct from `refresh` (two arrows, a value changed). */
  cycle: {
    d: 'M13.33 3.099A9 9 0 0117.353 4.765M19.235 6.647A9 9 0 0120.901 10.67M20.901 13.33A9 9 0 0119.235 17.353M17.353 19.235A9 9 0 0113.33 20.901M10.67 20.901A9 9 0 016.647 19.235M4.765 17.353A9 9 0 013.099 13.33M3.099 10.67A9 9 0 014.765 6.647M6.647 4.765A9 9 0 0110.67 3.099M12 12h.01',
  },
  /** Stacked-cylinder, "database / data source". Used on the
   * Data Import admin entry; reads as "store" without the
   * folder ambiguity. */
  database: {
    d: 'M4 7v10c0 2.21 3.582 4 8 4s8-1.79 8-4V7M4 7c0 2.21 3.582 4 8 4s8-1.79 8-4M4 7c0-2.21 3.582-4 8-4s8 1.79 8 4m0 5c0 2.21-3.582 4-8 4s-8-1.79-8-4',
  },
  /** Open folder showing nested contents — "directory listing /
   *  CSV". Distinct from `folder` (closed) and `inbox` (mailbox);
   *  used for the CSV import card. */
  directory: {
    d: 'M5 19a2 2 0 01-2-2V7a2 2 0 012-2h4l2 2h4a2 2 0 012 2v1M5 19h14a2 2 0 002-2v-5a2 2 0 00-2-2H9a2 2 0 00-2 2v5a2 2 0 01-2 2z',
  },
  /** Computer-desktop monitor, "device / endpoint". Used for
   * session rows, device pickers, and any "this is a managed
   * machine" affordance. Distinct from `at` (account/identity)
   * and from any user/person glyph. */
  device: {
    d: 'M9 17.25v1.007a3 3 0 01-.879 2.122L7.5 21h9l-.621-.621A3 3 0 0115 18.257V17.25m6-12V15a2.25 2.25 0 01-2.25 2.25H5.25A2.25 2.25 0 013 15V5.25m18 0A2.25 2.25 0 0018.75 3H5.25A2.25 2.25 0 003 5.25m18 0V12a2.25 2.25 0 01-2.25 2.25H5.25A2.25 2.25 0 013 12V5.25',
  },
  /** Plain document with horizontal text lines — "documentation
   * page" listings. Distinct from `documentEdit` (with pencil
   * overlay = "page was edited") and `copyMd` (used for the
   * copy-as-markdown action). */
  document: {
    d: 'M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z',
  },
  /** Document with a pencil overlay — "page was edited". Sister to
   * `rename` (pencil-only) but applied to a doc surface so it
   * reads as "doc updated" rather than "rename action". */
  documentEdit: {
    d: 'M16.862 4.487l1.687-1.688a1.875 1.875 0 112.652 2.652L10.582 16.07a4.5 4.5 0 01-1.897 1.13L6 18l.8-2.685a4.5 4.5 0 011.13-1.897l8.932-8.931zm0 0L19.5 7.125M18 14v4.75A2.25 2.25 0 0115.75 21H5.25A2.25 2.25 0 013 18.75V8.25A2.25 2.25 0 015.25 6H10',
  },
  download: {
    d: 'M3 16.5v2.25A2.25 2.25 0 005.25 21h13.5A2.25 2.25 0 0021 18.75V16.5M16.5 12L12 16.5m0 0L7.5 12m4.5 4.5V3',
  },
  duplicate: {
    d: 'M15.75 17.25v3.375c0 .621-.504 1.125-1.125 1.125h-9.75a1.125 1.125 0 01-1.125-1.125V7.875c0-.621.504-1.125 1.125-1.125H6.75a9.06 9.06 0 011.5.124m7.5 10.376h3.375c.621 0 1.125-.504 1.125-1.125V11.25c0-4.46-3.243-8.161-7.5-8.876a9.06 9.06 0 00-1.5-.124H9.375c-.621 0-1.125.504-1.125 1.125v3.5m7.5 10.375H9.375a1.125 1.125 0 01-1.125-1.125v-9.25m12 6.625v-1.875a3.375 3.375 0 00-3.375-3.375h-1.5a1.125 1.125 0 01-1.125-1.125v-1.5a3.375 3.375 0 00-3.375-3.375H9.75',
  },
  email: {
    d: 'M21.75 6.75v10.5a2.25 2.25 0 01-2.25 2.25h-15a2.25 2.25 0 01-2.25-2.25V6.75m19.5 0A2.25 2.25 0 0019.5 4.5h-15a2.25 2.25 0 00-2.25 2.25m19.5 0v.243a2.25 2.25 0 01-1.07 1.916l-7.5 4.615a2.25 2.25 0 01-2.36 0L3.32 8.91a2.25 2.25 0 01-1.07-1.916V6.75',
  },
  /** Eraser, "clear the contents" and keep the container (table cells). */
  eraser: { d: 'M20 20H9l-5-5a2 2 0 010-2.8l8.6-8.6a2 2 0 012.8 0l4.6 4.6a2 2 0 010 2.8L13 18M6.5 12.5l5 5' },
  /** Circled exclamation mark, "an error message": the leading glyph
   * of inline error banners (ErrorBanner). Distinct from `warning`
   * (triangle: caution, you may proceed) and from `xCircle` (a
   * single item that failed, the opposite of `checkCircle`). */
  exclamationCircle: {
    d: 'M12 9v3.75m9-.75a9 9 0 11-18 0 9 9 0 0118 0zm-9 3.75h.008v.008H12v-.008z',
  },
  /** Eye, paired with `eyeOff` for password-visibility toggles.
   * Filled-on / strike-through-off mirrors the convention used in
   * every credential field across the codebase. */
  eye: {
    d: 'M2.036 12.322a1.012 1.012 0 010-.639C3.423 7.51 7.36 4.5 12 4.5c4.638 0 8.573 3.007 9.963 7.178.07.207.07.431 0 .639C20.577 16.49 16.64 19.5 12 19.5c-4.638 0-8.573-3.007-9.963-7.178zM15 12a3 3 0 11-6 0 3 3 0 016 0z',
  },
  eyeOff: {
    d: 'M3.98 8.223A10.477 10.477 0 001.934 12C3.226 16.338 7.244 19.5 12 19.5c.993 0 1.953-.138 2.863-.395M6.228 6.228A10.45 10.45 0 0112 4.5c4.756 0 8.773 3.162 10.065 7.498a10.523 10.523 0 01-4.293 5.774M6.228 6.228L3 3m3.228 3.228l3.65 3.65m7.894 7.894L21 21m-3.228-3.228l-3.65-3.65m0 0a3 3 0 10-4.243-4.243m4.242 4.242L9.88 9.88',
  },
  /** Frowning face, "this doesn't exist / nothing to show here". The
   * not-found state for documents, groups and public pages. Hero
   * glyph: usually rendered at `xl` or `2xl` in tertiary color. */
  faceFrown: {
    d: 'M15.182 16.318A4.486 4.486 0 0012.016 15a4.486 4.486 0 00-3.198 1.318M21 12a9 9 0 11-18 0 9 9 0 0118 0zM9.75 9.75c0 .414-.168.75-.375.75S9 10.164 9 9.75 9.168 9 9.375 9s.375.336.375.75zm-.375 0h.008v.015h-.008V9.75zm5.625 0c0 .414-.168.75-.375.75s-.375-.336-.375-.75.168-.75.375-.75.375.336.375.75zm-.375 0h.008v.015h-.008V9.75z',
  },
  /** Plain page with a folded corner and no text lines, "a file":
   * any attachment whose type has no better glyph (attachment
   * previews, the file-type fallback, failed-download states).
   * Distinct from `document` (text lines = a documentation page). */
  file: {
    d: 'M19.5 14.25v-2.625a3.375 3.375 0 00-3.375-3.375h-1.5A1.125 1.125 0 0113.5 7.125v-1.5a3.375 3.375 0 00-3.375-3.375H8.25m2.25 0H5.625c-.621 0-1.125.504-1.125 1.125v17.25c0 .621.504 1.125 1.125 1.125h12.75c.621 0 1.125-.504 1.125-1.125V11.25a9 9 0 00-9-9z',
  },
  /** Fingerprint whorl, "passkey / biometric sign-in". The passkey
   * setup card and the MFA method chooser. Distinct from `key`
   * (a credential object you hold) and `lock` (access is gated). */
  fingerprint: {
    d: 'M7.864 4.243A7.5 7.5 0 0119.5 10.5c0 2.92-.556 5.709-1.568 8.268M5.742 6.364A7.465 7.465 0 004.5 10.5a7.464 7.464 0 01-1.15 3.993m1.989 3.559A11.209 11.209 0 008.25 10.5a3.75 3.75 0 117.5 0c0 .527-.021 1.049-.064 1.565M12 10.5a14.94 14.94 0 01-3.6 9.75m6.633-4.596a18.666 18.666 0 01-2.485 5.33',
  },
  /** Pennant on a pole, "flag this for follow-up". Used on the ticket
   * menu's Flag for docs. */
  flag: {
    d: 'M3 21v-4m0 0V5a2 2 0 012-2h6.5l1 1H21l-3 6 3 6h-8.5l-1-1H5a2 2 0 00-2 2zm9-13.5V9',
  },
  /** Manila folder, "container / collection". Distinct from
   *  `inbox` (mailbox) and `archive` (sealed box). */
  folder: {
    d: 'M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z',
  },
  /** Four arrows pointing out from the center, "enter fullscreen".
   * Pairs with `fullscreenExit`. Video player controls. */
  fullscreen: {
    d: 'M3.75 3.75v4.5m0-4.5h4.5m-4.5 0L9 9M3.75 20.25v-4.5m0 4.5h4.5m-4.5 0L9 15M20.25 3.75h-4.5m4.5 0v4.5m0-4.5L15 9m5.25 11.25h-4.5m4.5 0v-4.5m0 4.5L15 15',
  },
  /** Four arrows pointing in to the center, "leave fullscreen". */
  fullscreenExit: {
    d: 'M9 9V4.5M9 9H4.5M9 9L3.75 3.75M9 15v4.5M9 15H4.5M9 15l-5.25 5.25M15 9h4.5M15 9V4.5M15 9l5.25-5.25M15 15h4.5M15 15v4.5m0-4.5l5.25 5.25',
  },
  /** Globe with meridians, "public / visible to everyone": the
   * collection visibility badge and any "anyone can see this" cue.
   * Not the locale icon; language and region settings use
   * `language` so the tab and its section card match. */
  globe: {
    d: 'M12 21a9.004 9.004 0 008.716-6.747M12 21a9.004 9.004 0 01-8.716-6.747M12 21c2.485 0 4.5-4.03 4.5-9S14.485 3 12 3m0 18c-2.485 0-4.5-4.03-4.5-9S9.515 3 12 3m0 0a8.997 8.997 0 017.843 4.582M12 3a8.997 8.997 0 00-7.843 4.582m15.686 0A11.953 11.953 0 0112 10.5c-2.998 0-5.74-1.1-7.843-2.918m15.686 0A8.959 8.959 0 0121 12c0 .778-.099 1.533-.284 2.253m0 0A17.919 17.919 0 0112 16.5c-3.162 0-6.133-.815-8.716-2.247m0 0A9.015 9.015 0 013 12c0-1.605.42-3.113 1.157-4.418',
  },
  /** Two columns of three dots, "drag handle". Sortable rows
   * (categories, dashboard widgets). Filled at the same r=1.5 and
   * row positions as `more` so the dot family matches. Not an
   * action: it marks where to grab, so it never opens anything. */
  grip: {
    d: 'M9 4.5a1.5 1.5 0 110 3 1.5 1.5 0 010-3zm6 0a1.5 1.5 0 110 3 1.5 1.5 0 010-3zm-6 6a1.5 1.5 0 110 3 1.5 1.5 0 010-3zm6 0a1.5 1.5 0 110 3 1.5 1.5 0 010-3zm-6 6a1.5 1.5 0 110 3 1.5 1.5 0 010-3zm6 0a1.5 1.5 0 110 3 1.5 1.5 0 010-3z',
    filled: true,
  },
  /** A table whose first column carries a bar, "header column". */
  headerColumn: { d: 'M5 4h14a2 2 0 012 2v12a2 2 0 01-2 2H5a2 2 0 01-2-2V6a2 2 0 012-2zM9 4v16M15 4v16M6 8v8' },
  /** A table whose first row carries a bar, "header row". */
  headerRow: { d: 'M5 4h14a2 2 0 012 2v12a2 2 0 01-2 2H5a2 2 0 01-2-2V6a2 2 0 012-2zM3 10h18M3 15h18M7 7h10' },
  /** Help: the Help page (Heroicons `question-mark-circle`). */
  help: {
    d: 'M9.879 7.519c1.171-1.025 3.071-1.025 4.242 0 1.172 1.025 1.172 2.687 0 3.712-.203.179-.43.326-.67.442-.745.361-1.45.999-1.45 1.827v.75M21 12a9 9 0 11-18 0 9 9 0 0118 0zm-9 5.25h.008v.008H12v-.008z',
  },
  /** Location marker (Heroicons `map-pin`). */
  mapPin: {
    d: 'M15 10.5a3 3 0 11-6 0 3 3 0 016 0z M19.5 10.5c0 7.142-7.5 11.25-7.5 11.25S4.5 17.642 4.5 10.5a7.5 7.5 0 1115 0z',
  },
  /** "Activity / revision history": every consumer opens a log of
   * past events (document history, ticket activity, asset lifecycle,
   * webhook deliveries, rule runs, the dashboard compare toggle).
   * The glyph is Heroicons `check-badge`, a scalloped badge with a
   * tick, which says "verified" rather than "past". Kept as is for
   * now; swapping it is a visual decision, not a consumer one. */
  history: {
    d: 'M9 12.75L11.25 15 15 9.75M21 12c0 1.268-.63 2.39-1.593 3.068a3.745 3.745 0 01-1.043 3.296 3.745 3.745 0 01-3.296 1.043A3.745 3.745 0 0112 21c-1.268 0-2.39-.63-3.068-1.593a3.746 3.746 0 01-3.296-1.043 3.745 3.745 0 01-1.043-3.296A3.745 3.745 0 013 12c0-1.268.63-2.39 1.593-3.068a3.745 3.745 0 011.043-3.296 3.746 3.746 0 013.296-1.043A3.746 3.746 0 0112 3c1.268 0 2.39.63 3.068 1.593a3.746 3.746 0 013.296 1.043 3.746 3.746 0 011.043 3.296A3.745 3.745 0 0121 12z',
  },
  /** House with a door, "home / the root". The Home nav link and the
   * documentation tree's root entry in the move dialog. */
  home: {
    d: 'M2.25 12l8.954-8.955c.44-.439 1.152-.439 1.591 0L21.75 12M4.5 9.75v10.125c0 .621.504 1.125 1.125 1.125H9.75v-4.875c0-.621.504-1.125 1.125-1.125h2.25c.621 0 1.125.504 1.125 1.125V21h4.125c.621 0 1.125-.504 1.125-1.125V9.75M8.25 21h8.25',
  },
  /** Circled "i", informational/help context. Distinct from
   * `warning` (triangle/exclamation = something is wrong) and
   * from `checkCircle` (success). Used for non-blocking hints. */
  info: {
    d: 'M11.25 11.25l.041-.02a.75.75 0 011.063.852l-.708 2.836a.75.75 0 001.063.853l.041-.021M21 12a9 9 0 11-18 0 9 9 0 0118 0zm-9-3.75h.008v.008H12V8.25z',
  },
  insights: {
    d: 'M3 13.125C3 12.504 3.504 12 4.125 12h2.25c.621 0 1.125.504 1.125 1.125v6.75C7.5 20.496 6.996 21 6.375 21h-2.25A1.125 1.125 0 013 19.875v-6.75zM9.75 8.625c0-.621.504-1.125 1.125-1.125h2.25c.621 0 1.125.504 1.125 1.125v11.25c0 .621-.504 1.125-1.125 1.125h-2.25a1.125 1.125 0 01-1.125-1.125V8.625zM16.5 4.125c0-.621.504-1.125 1.125-1.125h2.25C20.496 3 21 3.504 21 4.125v15.75c0 .621-.504 1.125-1.125 1.125h-2.25a1.125 1.125 0 01-1.125-1.125V4.125z',
  },
  /** Open inbox tray with a sort divider — "incoming items
   * awaiting categorisation". Used for the Triage built-in view
   * tab, and any future "incoming queue" surface. Distinct from
   * `list` (a flat list of resolved items) and from `bell`
   * (a notification arrival, not a queue). */
  inbox: {
    d: 'M2.25 13.5h3.86a2.25 2.25 0 012.012 1.244l.256.512a2.25 2.25 0 002.013 1.244h3.218a2.25 2.25 0 002.013-1.244l.256-.512a2.25 2.25 0 012.013-1.244h3.859m-19.5.338V18a2.25 2.25 0 002.25 2.25h15A2.25 2.25 0 0021.75 18v-4.162c0-.224-.034-.447-.1-.661L19.24 5.338a2.25 2.25 0 00-2.15-1.588H6.911a2.25 2.25 0 00-2.15 1.588L2.35 13.177a2.252 2.252 0 00-.1.661z',
  },
  /** Slanted I with serifs, "italic" in the editor toolbar. See
   * `bold` for the letterform exception. */
  italic: { d: 'M5.248 20.246H9.05m0 0h3.696m-3.696 0l5.893-16.502m0 0h-3.697m3.697 0h3.803' },
  /** Modern key with rounded grip, "passkey / API token / signing
   * key". Reserved for credential-grade objects; for the access-
   * control concept (locked, has an ACL) use `lock`. */
  key: {
    d: 'M15.75 5.25a3 3 0 013 3m3 0a6 6 0 01-7.029 5.912c-.563-.097-1.159.026-1.563.43L10.5 17.25H8.25v2.25H6v2.25H2.25v-2.818c0-.597.237-1.17.659-1.591l6.499-6.499c.404-.404.527-1 .43-1.563A6 6 0 1121.75 8.25z',
  },
  /** Two scripts side by side, "language and region": the Language
   * tab in profile settings and its localization section card. The
   * one icon for locale; `globe` means public, not language. */
  language: {
    d: 'M10.5 21l5.25-11.25L21 21m-9-3h7.5M3 5.621a48.474 48.474 0 016-.371m0 0c1.12 0 2.233.038 3.334.114M9 5.25V3m3.334 2.364C11.176 10.658 7.69 15.08 3 17.502m9.334-12.138c.896.061 1.785.147 2.666.257m-4.589 8.495a18.023 18.023 0 01-3.827-5.802',
  },
  /** Lightning bolt, "automation / fast / rule trigger". Used on
   *  the Assignment Rules admin entry. */
  lightning: {
    d: 'M13 10V3L4 14h7v7l9-11h-7z',
  },
  link: {
    d: 'M13.19 8.688a4.5 4.5 0 011.242 7.244l-4.5 4.5a4.5 4.5 0 01-6.364-6.364l1.757-1.757m13.35-.622l1.757-1.757a4.5 4.5 0 00-6.364-6.364l-4.5 4.5a4.5 4.5 0 001.242 7.244',
  },
  /** Three horizontal rules with leading bullets — "rows of items
   * displayed sequentially". Used for the list-shape view tab in
   * the tickets header, and anywhere else a "render as a flat
   * list" choice surfaces. Distinct from `account` (sliders, three
   * horizontal lines without bullets) which represents adjustable
   * preferences, and from `more` (three vertical dots) which is a
   * menu trigger. */
  list: {
    d: 'M8.25 6.75h12M8.25 12h12M8.25 17.25h12M3.75 6.75h.007v.008H3.75V6.75zm.375 0a.375.375 0 11-.75 0 .375.375 0 01.75 0zM3.75 12h.007v.008H3.75V12zm.375 0a.375.375 0 11-.75 0 .375.375 0 01.75 0zM3.75 17.25h.007v.008H3.75v-.008zm.375 0a.375.375 0 11-.75 0 .375.375 0 01.75 0z',
  },
  /** Three rules led by "1" and "2", "numbered list" in the editor
   * toolbar. Sister of `list` (bulleted). See `bold` for the
   * letterform exception; the digits are what tell the two apart. */
  listOrdered: { d: 'M10 6h11M10 12h11M10 18h11M4 6h1v4M4 10h2M6 18H4c0-1 2-2 2-3s-1-1.5-2-1' },
  /** Closed padlock, used wherever an item is restricted, secured,
   * or its access is being managed. Single icon for "this is
   * gated" semantics across permissions panels, locked records,
   * and password/auth surfaces. */
  lock: {
    d: 'M16.5 10.5V6.75a4.5 4.5 0 10-9 0v3.75m-.75 11.25h10.5a2.25 2.25 0 002.25-2.25v-6.75a2.25 2.25 0 00-2.25-2.25H6.75a2.25 2.25 0 00-2.25 2.25v6.75a2.25 2.25 0 002.25 2.25z',
  },
  /** Single user silhouette (head + shoulders) — "me / mine". The
   * first-person variant of `team` (multiple silhouettes); used
   * for surfaces scoped to the current user (My Open built-in
   * view tab, "Assigned to me" filters). Distinct from `account`
   * (sliders representing personal preferences) and from `team`
   * (the multi-user / group concept). */
  me: {
    d: 'M15.75 6a3.75 3.75 0 11-7.5 0 3.75 3.75 0 017.5 0zM4.501 20.118a7.5 7.5 0 0114.998 0A17.933 17.933 0 0112 21.75c-2.676 0-5.216-.584-7.499-1.632z',
  },
  /** Two cells pushed into one, "merge cells". */
  merge: { d: 'M5 4h14a2 2 0 012 2v12a2 2 0 01-2 2H5a2 2 0 01-2-2V6a2 2 0 012-2zM3 12h7M21 12h-7M12 9l2 3-2 3M12 9l-2 3 2 3' },
  /** Microphone on a stand, "record a voice note". The composer's
   * voice recorder trigger. Distinct from `volume` (playback). */
  microphone: {
    d: 'M12 18.75a6 6 0 006-6v-1.5m-6 7.5a6 6 0 01-6-6v-1.5m6 7.5v3.75m-3.75 0h7.5M12 15.75a3 3 0 01-3-3V4.5a3 3 0 116 0v8.25a3 3 0 01-3 3z',
  },
  /** Four equal filled squares with a narrow gutter, the Microsoft
   *  brand mark in monochrome. Used wherever "Microsoft / Entra /
   *  Azure / Intune" needs an identifier without the multi-color
   *  logo. Drawn here on the Heroicons 3.75..20.25 box: 7.5-unit
   *  tiles and a 1.5 gutter (1px at sm, the narrowest that still
   *  separates). Filled on purpose: the mark is solid tiles, and an
   *  outline 2x2 would collide with `admin` (squares-2x2). */
  microsoft: {
    d: 'M3.75 3.75h7.5v7.5h-7.5zM12.75 3.75h7.5v7.5h-7.5zM3.75 12.75h7.5v7.5h-7.5zM12.75 12.75h7.5v7.5h-7.5z',
    filled: true,
  },
  /** Three vertical dots — used for "more actions" affordances.
   * Filled circles at r=1.5 on the 24-viewbox so the visual
   * weight matches the stroke-2 icons in the same row. The
   * earlier r=0.75 dots read as significantly lighter than the
   * surrounding glyphs. */
  more: {
    d: 'M12 4.5a1.5 1.5 0 110 3 1.5 1.5 0 010-3zm0 6a1.5 1.5 0 110 3 1.5 1.5 0 010-3zm0 6a1.5 1.5 0 110 3 1.5 1.5 0 010-3z',
    filled: true,
  },
  /** Three horizontal dots, the "More" tab of the mobile bottom bar.
   * Same action as `more` turned to suit a horizontal tab strip (the
   * iOS tab-bar convention); the vertical `more` stays the trigger
   * for per-row action menus. Same dot size as `more`. */
  moreHorizontal: {
    d: 'M4.5 12a1.5 1.5 0 113 0 1.5 1.5 0 01-3 0zm6 0a1.5 1.5 0 113 0 1.5 1.5 0 01-3 0zm6 0a1.5 1.5 0 113 0 1.5 1.5 0 01-3 0z',
    filled: true,
  },
  move: {
    d: 'M3.75 9.776c.112-.017.227-.026.344-.026h15.812c.117 0 .232.009.344.026m-16.5 0a2.25 2.25 0 00-1.883 2.542l.857 6a2.25 2.25 0 002.227 1.932H19.05a2.25 2.25 0 002.227-1.932l.857-6a2.25 2.25 0 00-1.883-2.542m-16.5 0V6A2.25 2.25 0 016 3.75h3.879a1.5 1.5 0 011.06.44l2.122 2.12a1.5 1.5 0 001.06.44H18A2.25 2.25 0 0120.25 9v.776',
  },
  openExternal: {
    d: 'M13.5 6H5.25A2.25 2.25 0 003 8.25v10.5A2.25 2.25 0 005.25 21h10.5A2.25 2.25 0 0018 18.75V10.5m-10.5 6L21 3m0 0h-5.25M21 3v5.25',
  },
  /** Paperclip — "attachment / file appendage". Reserved for the
   * canonical "this thing has a file attached to it" semantic. */
  paperclip: {
    d: 'M18.375 12.739l-7.693 7.693a4.5 4.5 0 01-6.364-6.364l10.94-10.94A3 3 0 1119.5 7.372L8.552 18.32m.009-.01l-.01.01m5.699-9.941l-7.81 7.81a1.5 1.5 0 002.112 2.13',
  },
  /** Media transport, filled so they read at 16px on an accent fill.
   * `play` carries a small optical offset to the right, since a
   * centred triangle looks left-heavy. */
  pause: { d: 'M6 5h4v14H6zm8 0h4v14h-4z', filled: true },
  play: { d: 'M9 5v14l11-7z', filled: true },
  /** Framed landscape with a sun, "a picture goes here": image
   * attachment placeholders and the logo drop zones in branding
   * settings. Hero glyph, usually `2xl` in tertiary color. */
  photo: {
    d: 'M2.25 15.75l5.159-5.159a2.25 2.25 0 013.182 0l5.159 5.159m-1.5-1.5l1.409-1.409a2.25 2.25 0 013.182 0l2.909 2.909m-18 3.75h16.5a1.5 1.5 0 001.5-1.5V6a1.5 1.5 0 00-1.5-1.5H3.75A1.5 1.5 0 002.25 6v12a1.5 1.5 0 001.5 1.5zm10.5-11.25h.008v.008h-.008V8.25zm.375 0a.375.375 0 11-.75 0 .375.375 0 01.75 0z',
  },
  /** Paint roller, "branding / theme / appearance". Used on the
   *  Branding admin entry. */
  paint: {
    d: 'M7 21a4 4 0 01-4-4V5a2 2 0 012-2h4a2 2 0 012 2v12a4 4 0 01-4 4zm0 0h12a2 2 0 002-2v-4a2 2 0 00-2-2h-2.343M11 7.343l1.657-1.657a2 2 0 012.828 0l2.829 2.829a2 2 0 010 2.828l-8.486 8.485M7 17h.01',
  },
  print: {
    d: 'M6.72 13.829c-.24.03-.48.062-.72.096m.72-.096a42.415 42.415 0 0110.56 0m-10.56 0L6.34 18m10.94-4.171c.24.03.48.062.72.096m-.72-.096L17.66 18m0 0l.229 2.523a1.125 1.125 0 01-1.12 1.227H7.231c-.662 0-1.18-.568-1.12-1.227L6.34 18m11.318 0h1.091A2.25 2.25 0 0021 15.75V9.456c0-1.081-.768-2.015-1.837-2.175a48.055 48.055 0 00-1.913-.247M6.34 18H5.25A2.25 2.25 0 013 15.75V9.456c0-1.081.768-2.015 1.837-2.175a48.041 48.041 0 011.913-.247m10.5 0a48.536 48.536 0 00-10.5 0m10.5 0V3.375c0-.621-.504-1.125-1.125-1.125h-8.25c-.621 0-1.125.504-1.125 1.125v3.659M18 10.5h.008v.008H18V10.5zm-3 0h.008v.008H15V10.5z',
  },
  /** Three top-aligned bars of falling height, a kanban board seen
   * as columns of cards: "project". The Projects nav link, the
   * create-project action and the projects empty state. Lucide's
   * `kanban`; three stroked rectangles merge at stroke 2 on this
   * grid, so the columns are bars. Distinct from `insights` (bars
   * rising from a baseline = a chart) and `folder` (a generic
   * container, which two project views still borrow). */
  project: { d: 'M6 4.5v11.25M12 4.5v6.75M18 4.5v15' },
  /** Interlocking puzzle piece, "plugin / extension / addon".
   *  Used on the Plugins admin entry. */
  puzzle: {
    d: 'M11 4a2 2 0 114 0v1a1 1 0 001 1h3a1 1 0 011 1v3a1 1 0 01-1 1h-1a2 2 0 100 4h1a1 1 0 011 1v3a1 1 0 01-1 1h-3a1 1 0 01-1-1v-1a2 2 0 10-4 0v1a1 1 0 01-1 1H6a1 1 0 01-1-1v-3a1 1 0 00-1-1H3a2 2 0 110-4h1a1 1 0 001-1V7a1 1 0 011-1h3a1 1 0 001-1V4z',
  },
  /** Quarter arc swinging right into an arrowhead, "redo" in the
   * editor toolbar. Mirror of `undo`. */
  redo: { d: 'M21 7v6h-6M3 17a9 9 0 019-9 9 9 0 016 2.3L21 13' },
  /** Two arrows tracing a circle — used for "status changed" and
   * any "value transitioned from X to Y" notification. Reads as
   * cyclical change rather than one-shot action. */
  refresh: {
    d: 'M16.023 9.348h4.992V4.356M2.985 19.644v-4.992m0 0h4.992m-4.992 0l3.181 3.183a8.25 8.25 0 0013.803-3.7M4.031 9.865a8.25 8.25 0 0113.803-3.7l3.181 3.182m0-4.991v4.99',
  },
  rename: {
    d: 'M16.862 4.487l1.687-1.688a1.875 1.875 0 112.652 2.652L6.832 19.82a4.5 4.5 0 01-1.897 1.13l-2.685.8.8-2.685a4.5 4.5 0 011.13-1.897L16.863 4.487z',
  },
  /** Arrow turning back, "reset to the default" (a column's width). */
  reset: { d: 'M3 12a9 9 0 109-9 9.75 9.75 0 00-6.74 2.74L3 8M3 3v5h5' },
  /** Curved arrow looping back, "restore from trash / archive".
   * Distinct from `refresh` (cyclic change) — restore is a
   * specifically reversible "undo this removal" semantic. */
  restore: {
    d: 'M9 15L3 9m0 0l6-6M3 9h12a6 6 0 010 12h-3',
  },
  /** A row with an arrow above it, "insert a row above". */
  rowAbove: { d: 'M4.5 12h15a1.5 1.5 0 011.5 1.5v5a1.5 1.5 0 01-1.5 1.5h-15A1.5 1.5 0 013 18.5v-5A1.5 1.5 0 014.5 12zM12 3v6M9 6l3-3 3 3' },
  /** A row with an arrow below it, "insert a row below". */
  rowBelow: { d: 'M4.5 4h15A1.5 1.5 0 0121 5.5v5a1.5 1.5 0 01-1.5 1.5h-15A1.5 1.5 0 013 10.5v-5A1.5 1.5 0 014.5 4zM12 21v-6M9 18l3 3 3-3' },
  search: {
    d: 'M21 21l-5.197-5.197m0 0A7.5 7.5 0 105.196 5.196a7.5 7.5 0 0010.607 10.607z',
  },
  /** Magnifier with a plus / minus: zoom a document in or out. Same lens
   * as `search`, so the pair reads as "look closer / further". */
  zoomIn: {
    d: 'M21 21l-5.197-5.197m0 0A7.5 7.5 0 105.196 5.196a7.5 7.5 0 0010.607 10.607zM10.5 7.5v6m3-3h-6',
  },
  zoomOut: {
    d: 'M21 21l-5.197-5.197m0 0A7.5 7.5 0 105.196 5.196a7.5 7.5 0 0010.607 10.607zM13.5 10.5h-6',
  },
  /** Circular arrow turning clockwise, "rotate a page a quarter turn".
   * Built from `refresh`'s arc and arrowhead, so the two share a hand. */
  rotate: {
    d: 'M16.023 9.348h4.992V4.356m0 4.992l-3.181-3.183A8.25 8.25 0 1 0 20.25 12',
  },
  /** Paper plane, "send" — outbound action like sending an email,
   * test message, or composed comment. Reserved for transmit-now
   * semantics, not for "save" or "submit form" generic actions. */
  send: {
    d: 'M6 12L3.269 3.125A59.769 59.769 0 0121.485 12 59.768 59.768 0 013.27 20.875L5.999 12zm0 0h7.5',
  },
  /** Cog (six-tooth gear), generic "configuration / settings" for
   * surfaces that aren't the user-account menu (which uses
   * `account` sliders) or the admin control panel (which uses
   * `admin` grid). Reach for this when the meaning is literally
   * "open the settings panel for this thing". */
  settings: {
    d: 'M9.594 3.94c.09-.542.56-.94 1.11-.94h2.593c.55 0 1.02.398 1.11.94l.213 1.281c.063.374.313.686.645.87.074.04.147.083.22.127.325.196.72.257 1.075.124l1.217-.456a1.125 1.125 0 011.37.49l1.296 2.247a1.125 1.125 0 01-.26 1.431l-1.003.827c-.293.241-.438.613-.43.992a6.759 6.759 0 010 .255c-.008.378.137.75.43.991l1.005.828c.424.35.534.954.26 1.43l-1.298 2.247a1.125 1.125 0 01-1.369.491l-1.217-.456c-.355-.133-.75-.072-1.076.124a6.57 6.57 0 01-.22.128c-.331.183-.581.495-.644.869l-.213 1.28c-.09.543-.56.941-1.11.941h-2.594c-.55 0-1.019-.398-1.11-.94l-.213-1.281c-.062-.374-.312-.686-.644-.87a6.52 6.52 0 01-.22-.127c-.325-.196-.72-.257-1.076-.124l-1.217.456a1.125 1.125 0 01-1.369-.49l-1.297-2.247a1.125 1.125 0 01.26-1.431l1.004-.827c.292-.24.437-.613.43-.991a6.932 6.932 0 010-.255c.007-.38-.138-.751-.43-.992l-1.004-.827a1.125 1.125 0 01-.26-1.43l1.297-2.247a1.125 1.125 0 011.37-.491l1.216.456c.356.133.751.072 1.076-.124.072-.044.146-.087.22-.128.332-.183.582-.495.644-.869l.213-1.281zM15 12a3 3 0 11-6 0 3 3 0 016 0z',
  },
  /** Shield with a tick, "protected / verified": the Security tab,
   * the passkey-enrolled confirmation and a plugin's verified badge.
   * Distinct from `lock` (access to this thing is gated) and from
   * `checkCircle` (an operation succeeded). */
  shieldCheck: {
    d: 'M9 12.75L11.25 15 15 9.75m-3-7.036A11.959 11.959 0 013.598 6 11.99 11.99 0 003 9.749c0 5.592 3.824 10.29 9 11.623 5.176-1.332 9-6.03 9-11.622 0-1.31-.21-2.571-.598-3.751h-.152c-3.196 0-6.1-1.248-8.25-3.285z',
  },
  /** Arrow entering a door-shaped frame, "sign in" (the SSO button
   * on the login page). Pairs with `signOut`, where the arrow
   * leaves the frame. */
  signIn: {
    d: 'M8.25 9V5.25A2.25 2.25 0 0110.5 3h6a2.25 2.25 0 012.25 2.25v13.5A2.25 2.25 0 0116.5 21h-6a2.25 2.25 0 01-2.25-2.25V15M12 9l3 3m0 0l-3 3m3-3H2.25',
  },
  /** Arrow leaving a door-shaped frame, "sign out / use a different
   * account". Login page account switcher and the user menu. */
  signOut: {
    d: 'M15.75 9V5.25A2.25 2.25 0 0013.5 3h-6a2.25 2.25 0 00-2.25 2.25v13.5A2.25 2.25 0 007.5 21h6a2.25 2.25 0 002.25-2.25V15m3 0l3-3m0 0l-3-3m3 3H9',
  },
  /** Three four-point stars, "nothing set yet, something nice will
   * appear": the favicon placeholder in branding settings. Not an
   * AI or magic cue; nothing in the app means that. */
  sparkles: {
    d: 'M9.813 15.904L9 18.75l-.813-2.846a4.5 4.5 0 00-3.09-3.09L2.25 12l2.846-.813a4.5 4.5 0 003.09-3.09L9 5.25l.813 2.846a4.5 4.5 0 003.09 3.09L15.75 12l-2.846.813a4.5 4.5 0 00-3.09 3.09zM18.259 8.715L18 9.75l-.259-1.035a3.375 3.375 0 00-2.455-2.456L14.25 6l1.036-.259a3.375 3.375 0 002.455-2.456L18 2.25l.259 1.035a3.375 3.375 0 002.456 2.456L21.75 6l-1.035.259a3.375 3.375 0 00-2.456 2.456zM16.894 20.567L16.5 21.75l-.394-1.183a2.25 2.25 0 00-1.423-1.423L13.5 18.75l1.183-.394a2.25 2.25 0 001.423-1.423l.394-1.183.394 1.183a2.25 2.25 0 001.423 1.423l1.183.394-1.183.394a2.25 2.25 0 00-1.423 1.423z',
  },
  /** One cell pulled into two, "split cell". Pairs with `merge`. */
  split: { d: 'M5 4h14a2 2 0 012 2v12a2 2 0 01-2 2H5a2 2 0 01-2-2V6a2 2 0 012-2zM12 4v16M8 12H5M19 12h-3M7 9l-2 3 2 3M17 9l2 3-2 3' },
  /** Window with a list on the left and an empty pane on the right,
   * "show the preview pane" (the tickets list split-view toggle).
   * Distinct from `split` (one table cell into two) and from
   * `columnLeft` / `columnRight` (insert a column). */
  splitView: { d: 'M4.75 4.25h14.5A1.75 1.75 0 0121 6v12a1.75 1.75 0 01-1.75 1.75H4.75A1.75 1.75 0 013 18V6a1.75 1.75 0 011.75-1.75zM13.75 4.25v15.5M6 8.25h5M6 12h5M6 15.75h5' },
  /** Outline star, "star / pin this". Its active side is `starFilled`,
   * so a toggle shows its state (principle 2). */
  star: {
    d: 'M11.48 3.499a.562.562 0 011.04 0l2.125 5.111a.563.563 0 00.475.345l5.518.442c.499.04.701.663.321.988l-4.204 3.602a.563.563 0 00-.182.557l1.285 5.385a.562.562 0 01-.84.61l-4.725-2.885a.562.562 0 00-.586 0L6.982 20.54a.562.562 0 01-.84-.61l1.285-5.386a.562.562 0 00-.182-.557l-4.204-3.602a.562.562 0 01.321-.988l5.518-.442a.563.563 0 00.475-.345L11.48 3.5z',
  },
  /** Filled star, the active side of `star`: starred, pinned. */
  starFilled: {
    d: 'M11.48 3.499a.562.562 0 011.04 0l2.125 5.111a.563.563 0 00.475.345l5.518.442c.499.04.701.663.321.988l-4.204 3.602a.563.563 0 00-.182.557l1.285 5.385a.562.562 0 01-.84.61l-4.725-2.885a.562.562 0 00-.586 0L6.982 20.54a.562.562 0 01-.84-.61l1.285-5.386a.562.562 0 00-.182-.557l-4.204-3.602a.562.562 0 01.321-.988l5.518-.442a.563.563 0 00.475-.345L11.48 3.5z',
    filled: true,
  },
  /** Rounded square, "stop recording / stop playback". Filled like
   * `play` and `pause` so the transport set reads as one. */
  stop: { d: 'M4.5 7.5a3 3 0 013-3h9a3 3 0 013 3v9a3 3 0 01-3 3h-9a3 3 0 01-3-3v-9z', filled: true },
  /** A grid, "table": inserting one and the table menu. */
  table: { d: 'M5 4h14a2 2 0 012 2v12a2 2 0 01-2 2H5a2 2 0 01-2-2V6a2 2 0 012-2zM3 10h18M3 15h18M9 4v16M15 4v16' },
  /** Tilted price-tag with hole, "label / category". Used for
   * category pickers, tagged filters, and badges where the meaning
   * is "this thing has a labelled classification". */
  tag: {
    d: 'M9.568 3H5.25A2.25 2.25 0 003 5.25v4.318c0 .597.237 1.17.659 1.591l9.581 9.581c.699.699 1.78.872 2.607.33a18.095 18.095 0 005.223-5.223c.542-.827.369-1.908-.33-2.607L11.16 3.66A2.25 2.25 0 009.568 3zM6 6h.008v.008H6V6z',
  },
  /** Three overlapping people, "team / group / multiple users".
   * Distinct from `user` (singular). Used for groups pickers,
   * membership rows, and assignment-target affordances. */
  team: {
    d: 'M18 18.72a9.094 9.094 0 003.741-.479 3 3 0 00-4.682-2.72m.94 3.198l.001.031c0 .225-.012.447-.037.666A11.944 11.944 0 0112 21c-2.17 0-4.207-.576-5.963-1.584A6.062 6.062 0 016 18.719m12 0a5.971 5.971 0 00-.941-3.197m0 0A5.995 5.995 0 0012 12.75a5.995 5.995 0 00-5.058 2.772m0 0a3 3 0 00-4.681 2.72 8.986 8.986 0 003.74.477m.94-3.197a5.971 5.971 0 00-.94 3.197M15 6.75a3 3 0 11-6 0 3 3 0 016 0zm6 3a2.25 2.25 0 11-4.5 0 2.25 2.25 0 014.5 0zm-13.5 0a2.25 2.25 0 11-4.5 0 2.25 2.25 0 014.5 0z',
  },
  /** Serifed T with a baseline, "text style" (the editor's paragraph
   * and heading menu). See `bold` for the letterform exception. */
  text: { d: 'M4 7V4h16v3M9 20h6M12 4v16' },
  /** Stub-and-tear ticket, "ticket / linked issue". Used for ticket
   * badges, count chips, and any "this references a ticket" cue.
   * Distinct from `at` (mention) and `comment` (thread). */
  ticket: {
    d: 'M16.5 6v.75m0 3v.75m0 3v.75m0 3V18m-9-5.25h5.25M7.5 15h3M3.375 5.25c-.621 0-1.125.504-1.125 1.125v3.026a2.999 2.999 0 010 5.198v3.026c0 .621.504 1.125 1.125 1.125h17.25c.621 0 1.125-.504 1.125-1.125v-3.026a2.999 2.999 0 010-5.198V6.375c0-.621-.504-1.125-1.125-1.125H3.375z',
  },
  trash: {
    d: 'M14.74 9l-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 01-2.244 2.077H8.084a2.25 2.25 0 01-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 00-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 013.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 00-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 00-7.5 0',
  },
  /** Quarter arc swinging left into an arrowhead, "undo" in the
   * editor toolbar. Deliberately not the Heroicons u-turn arrow,
   * which is already `restore` (undo a removal); `reset` (full
   * circle) means "back to the default". */
  undo: { d: 'M3 7v6h6M21 17a9 9 0 00-9-9 9 9 0 00-6 2.3L3 13' },
  /** Arrow up out of a tray: sending files in. Import entries use it;
   * `download` is the reverse, for exports. */
  upload: {
    d: 'M3 16.5v2.25A2.25 2.25 0 005.25 21h13.5A2.25 2.25 0 0021 18.75V16.5m-13.5-9L12 3m0 0l4.5 4.5M12 3v13.5',
  },
  /** Single person silhouette, the generic "user / member" glyph.
   * Distinct from `userPlus` (assignment notification) and from
   * `account` (settings). Used for empty user-pickers, role
   * placeholders, and assignee fallbacks. */
  user: {
    d: 'M15.75 6a3.75 3.75 0 11-7.5 0 3.75 3.75 0 017.5 0zM4.501 20.118a7.5 7.5 0 0114.998 0A17.933 17.933 0 0112 21.75c-2.676 0-5.216-.584-7.499-1.632z',
  },
  /** Person with a + badge — "you were assigned" notifications.
   * Distinct from `add` (generic plus) because the assignment
   * meaning ("a person became responsible") is worth its own
   * recognisable glyph. */
  userPlus: {
    d: 'M18 9v3m0 0v3m0-3h3m-3 0h-3m-2-5a4 4 0 11-8 0 4 4 0 018 0zM3 20a6 6 0 0112 0v1H3v-1z',
  },
  /** Camcorder body with a lens flare, "a video file". The video
   * attachment row. Distinct from `camera` (change a picture). */
  video: {
    d: 'M15.75 10.5l4.72-4.72a.75.75 0 011.28.53v11.38a.75.75 0 01-1.28.53l-4.72-4.72M4.5 18.75h9a2.25 2.25 0 002.25-2.25v-9a2.25 2.25 0 00-2.25-2.25h-9A2.25 2.25 0 002.25 7.5v9a2.25 2.25 0 002.25 2.25z',
  },
  /** Speaker with two sound waves, "volume up / loud". The video
   * player's mute toggle shows one of `volume`, `volumeLow` and
   * `volumeOff` for the current level; the three share the speaker
   * so only the waves change. */
  volume: {
    d: 'M19.114 5.636a9 9 0 010 12.728M16.463 8.288a5.25 5.25 0 010 7.424M6.75 8.25l4.72-4.72a.75.75 0 011.28.53v15.88a.75.75 0 01-1.28.53l-4.72-4.72H4.51c-.88 0-1.704-.507-1.938-1.354A9.009 9.009 0 012.25 12c0-.83.112-1.633.322-2.396C2.806 8.756 3.63 8.25 4.51 8.25H6.75z',
  },
  /** Speaker with one sound wave, "volume low". `volume` minus its
   * outer wave. */
  volumeLow: {
    d: 'M16.463 8.288a5.25 5.25 0 010 7.424M6.75 8.25l4.72-4.72a.75.75 0 011.28.53v15.88a.75.75 0 01-1.28.53l-4.72-4.72H4.51c-.88 0-1.704-.507-1.938-1.354A9.009 9.009 0 012.25 12c0-.83.112-1.633.322-2.396C2.806 8.756 3.63 8.25 4.51 8.25H6.75z',
  },
  /** Speaker with an X, "muted". */
  volumeOff: {
    d: 'M17.25 9.75L19.5 12m0 0l2.25 2.25M19.5 12l2.25-2.25M19.5 12l-2.25 2.25m-10.5-6l4.72-4.72a.75.75 0 011.28.53v15.88a.75.75 0 01-1.28.53l-4.72-4.72H4.51c-.88 0-1.704-.507-1.938-1.354A9.009 9.009 0 012.25 12c0-.83.112-1.633.322-2.396C2.806 8.756 3.63 8.25 4.51 8.25H6.75z',
  },
  /** Triangle with exclamation mark, "warning / something is
   * wrong / requires attention". Distinct from `info` (circle = a
   * neutral hint) and from any error-state colouring (the icon
   * itself is colour-neutral; consumers tint via currentColor). */
  warning: {
    d: 'M12 9v3.75m-9.303 3.376c-.866 1.5.217 3.374 1.948 3.374h14.71c1.73 0 2.813-1.874 1.948-3.374L13.949 3.378c-.866-1.5-3.032-1.5-3.898 0L2.697 16.126zM12 15.75h.007v.008H12v-.008z',
  },
  /** Circled X, "error / failed". Paired opposite of `checkCircle`
   * (success). Distinct from `close` (dismiss action) and from
   * `warning` (caution). */
  xCircle: {
    d: 'M9.75 9.75l4.5 4.5m0-4.5l-4.5 4.5M21 12a9 9 0 11-18 0 9 9 0 0118 0z',
  },

  /* ---------------------------------------------------------------
   * Asset-kind hardware glyphs. Kept as one labelled group (rather
   * than scattered alphabetically) because they're a cohesive set
   * resolved by `kindIconName` from a kind's stored `icon`. Without
   * these, every IT kind falls back to the generic `device` glyph.
   * ------------------------------------------------------------- */
  /** Open laptop: a screen with rounded top corners sitting on a
   *  hinge line, with a shallow wedge base flaring to a wider foot.
   *  Heroicons has no laptop, so this is drawn to its grid (screen
   *  3.75..20.25, foot 2.25..21.75, 1.5 radii, half-unit points);
   *  the attached wedge follows Lucide's `laptop` and is what
   *  separates it from `device` and `monitor` at sm. */
  laptop: {
    d: 'M5.25 4.5h13.5A1.5 1.5 0 0120.25 6v9.75H3.75V6A1.5 1.5 0 015.25 4.5zM3.75 15.75l-1.5 3h19.5l-1.5-3',
  },
  /** Two stacked rack units with a sloped hood and a status light on
   *  each (Heroicons `server-stack`). Replaces Heroicons `server`,
   *  whose single trapezoid read as a bucket at sm. */
  server: {
    d: 'M5.25 14.25h13.5m-13.5 0a3 3 0 01-3-3m3 3a3 3 0 100 6h13.5a3 3 0 100-6m-16.5-3a3 3 0 013-3h13.5a3 3 0 013 3m-19.5 0a4.5 4.5 0 01.9-2.7L5.737 5.1a3.375 3.375 0 012.7-1.35h7.126c1.062 0 2.062.5 2.7 1.35l2.587 3.45a4.5 4.5 0 01.9 2.7m0 0a3 3 0 01-3 3m0 3h.008v.008h-.008v-.008zm0-6h.008v.008h-.008v-.008zm-3 6h.008v.008h-.008v-.008zm0-6h.008v.008h-.008v-.008z',
  },
  /** Mobile handset (Heroicons `device-phone-mobile`). */
  phone: {
    d: 'M10.5 1.5H8.25A2.25 2.25 0 006 3.75v16.5a2.25 2.25 0 002.25 2.25h7.5A2.25 2.25 0 0018 20.25V3.75a2.25 2.25 0 00-2.25-2.25H13.5m-3 0V3h3V1.5m-3 0h3m-3 18.75h3',
  },
  /** External display: a wide bezel-less screen on two short legs and
   *  a foot bar (Heroicons `tv`, verbatim). The previous path was a
   *  hand-altered variant whose screen started at y=1.5 and sat high
   *  in the box; the real one spans y 3.75..20.25 like its neighbors.
   *  Two legs (not `device`'s single flared neck) keep it apart. */
  monitor: {
    d: 'M6 20.25h12m-7.5-3v3m3-3v3m-10.125-3h17.25c.621 0 1.125-.504 1.125-1.125V4.875c0-.621-.504-1.125-1.125-1.125H3.375c-.621 0-1.125.504-1.125 1.125v11.25c0 .621.504 1.125 1.125 1.125z',
  },
  /** Network signal / connectivity (Heroicons `signal`). */
  network: {
    d: 'M9.348 14.652a3.75 3.75 0 010-5.304m5.304 0a3.75 3.75 0 010 5.304m-7.425 2.121a6.75 6.75 0 010-9.546m9.546 0a6.75 6.75 0 010 9.546M5.106 18.894c-3.808-3.807-3.808-9.98 0-13.788m13.788 0c3.808 3.807 3.808 9.98 0 13.788M12.75 12a.75.75 0 11-1.5 0 .75.75 0 011.5 0z',
  },
  /** Wheeled vehicle (Heroicons `truck`). */
  vehicle: {
    d: 'M8.25 18.75a1.5 1.5 0 01-3 0m3 0a1.5 1.5 0 00-3 0m3 0h6m-9 0H3.375a1.125 1.125 0 01-1.125-1.125V14.25m17.25 4.5a1.5 1.5 0 01-3 0m3 0a1.5 1.5 0 00-3 0m3 0h1.125c.621 0 1.129-.504 1.09-1.124a17.902 17.902 0 00-3.213-9.193 2.056 2.056 0 00-1.58-.86H14.25M16.5 18.75h-2.25m0-11.177v-.958c0-.568-.422-1.048-.987-1.106a48.554 48.554 0 00-10.026 0 1.106 1.106 0 00-.987 1.106v7.635m12-6.677v6.677m0 4.5v-4.5m0 0h-12',
  },
  /** Tools / equipment (Heroicons `wrench-screwdriver`). */
  equipment: {
    d: 'M11.42 15.17L17.25 21A2.652 2.652 0 0021 17.25l-5.877-5.877M11.42 15.17l2.496-3.03c.317-.384.74-.626 1.208-.766M11.42 15.17l-4.655 5.653a2.548 2.548 0 11-3.586-3.586l6.837-5.63m5.108-.233c.55-.164 1.163-.188 1.743-.14a4.5 4.5 0 004.486-6.336l-3.276 3.277a3.004 3.004 0 01-2.25-2.25l3.276-3.276a4.5 4.5 0 00-6.336 4.486c.091 1.076-.071 2.264-.904 2.95l-.102.085m-1.745 1.437L5.909 7.5H4.5L2.25 3.75l1.5-1.5L7.5 4.5v1.409l4.26 4.26m-1.745 1.437l1.745-1.437',
  },
  /** Droplet, "consumable": stock that is used up (Lucide 0.479.0
   *  `droplet`). The established convention for consumables in asset
   *  tools such as Snipe-IT. */
  consumable: {
    d: 'M12 22a7 7 0 007-7c0-2-1-3.9-3-5.5s-3.5-4-4-6.5c-.5 2.5-2 4.9-4 6.5C6 11.1 5 13 5 15a7 7 0 007 7z',
  },
  /** A sheet of stock with a ruler beside it: the sheet (3..12 x 3.75..20.25, 1.5 corner radii)
   *  has both long edges bent into the same gentle S, so it reads as
   *  a flexible sheet rather than a box: the left edge runs
   *  (3,18.75) to (3,5.25) through controls (6,15) and (0,9), the
   *  right edge (12,5.25) to (12,18.75) through (9,9) and (15,15).
   *  Two dashed cut lines cross it (y 9.75 and 14.25, 1-unit dashes
   *  3 apart, each line centered between the bent edges so the round
   *  caps stay off them); the ruler (15..21, same height) stands
   *  separately on the right with five graduation ticks (2.25 long,
   *  3-unit pitch) on its inner edge. The material is the subject
   *  and the ruler measures it. "Material" is stock tracked by length
   *  or weight (cable by the meter, pipe lengths, sheet goods). At sm
   *  the dashes and ticks soften into texture, which reads better
   *  than a simplified version. Replaces `cube`, `square-3-stack-3d`,
   *  a cable roll and a lone ruler (which read as the material). */
  material: {
    d: 'M4.5 3.75h6a1.5 1.5 0 011.5 1.5C9 9 15 15 12 18.75a1.5 1.5 0 01-1.5 1.5h-6A1.5 1.5 0 013 18.75C6 15 0 9 3 5.25a1.5 1.5 0 011.5-1.5zM4.25 9.75h1M8.25 9.75h1M5.75 14.25h1M9.75 14.25h1M16.5 3.75h3A1.5 1.5 0 0121 5.25v13.5a1.5 1.5 0 01-1.5 1.5h-3a1.5 1.5 0 01-1.5-1.5V5.25a1.5 1.5 0 011.5-1.5zM15 6.75h2.25M15 9.75h2.25M15 12.75h2.25M15 15.75h2.25M15 18.75h2.25',
  },

  /* ---------------------------------------------------------------
   * Platform marks. Used by the active-sessions list and the asset
   * OS badge to show which OS a sign-in or device belongs to. A
   * session row carries an OS we can detect from the user-agent but
   * no reliable form factor (nothing in a Windows or Linux UA says
   * laptop vs desktop), so the icon encodes the thing we actually
   * know. These are the real vendor marks, not redrawn
   * approximations: at badge size an almost-right logo reads worse
   * than either a real mark or a neutral glyph.
   * ------------------------------------------------------------- */
  /** Android robot head. Google's mark, licensed CC BY 3.0
   * (path via simple-icons `android`). */
  android: {
    d: 'M18.4395 5.5586c-.675 1.1664-1.352 2.3318-2.0274 3.498-.0366-.0155-.0742-.0286-.1113-.043-1.8249-.6957-3.484-.8-4.42-.787-1.8551.0185-3.3544.4643-4.2597.8203-.084-.1494-1.7526-3.021-2.0215-3.4864a1.1451 1.1451 0 0 0-.1406-.1914c-.3312-.364-.9054-.4859-1.379-.203-.475.282-.7136.9361-.3886 1.5019 1.9466 3.3696-.0966-.2158 1.9473 3.3593.0172.031-.4946.2642-1.3926 1.0177C2.8987 12.176.452 14.772 0 18.9902h24c-.119-1.1108-.3686-2.099-.7461-3.0683-.7438-1.9118-1.8435-3.2928-2.7402-4.1836a12.1048 12.1048 0 0 0-2.1309-1.6875c.6594-1.122 1.312-2.2559 1.9649-3.3848.2077-.3615.1886-.7956-.0079-1.1191a1.1001 1.1001 0 0 0-.8515-.5332c-.5225-.0536-.9392.3128-1.0488.5449zm-.0391 8.461c.3944.5926.324 1.3306-.1563 1.6503-.4799.3197-1.188.0985-1.582-.4941-.3944-.5927-.324-1.3307.1563-1.6504.4727-.315 1.1812-.1086 1.582.4941zM7.207 13.5273c.4803.3197.5506 1.0577.1563 1.6504-.394.5926-1.1038.8138-1.584.4941-.48-.3197-.5503-1.0577-.1563-1.6504.4008-.6021 1.1087-.8106 1.584-.4941z',
    filled: true,
  },
  /** Apple mark, for macOS and iOS. Same path the asset OS badge
   * has always shipped. */
  apple: {
    d: 'M18.71 19.5c-.83 1.24-1.71 2.45-3.05 2.47-1.34.03-1.77-.79-3.29-.79-1.53 0-2 .77-3.27.82-1.31.05-2.3-1.32-3.14-2.53C4.25 17 2.94 12.45 4.7 9.39c.87-1.52 2.43-2.48 4.12-2.51 1.28-.02 2.5.87 3.29.87.78 0 2.26-1.07 3.81-.91.65.03 2.47.26 3.64 1.98-.09.06-2.17 1.28-2.15 3.81.03 3.02 2.65 4.03 2.68 4.04-.03.07-.42 1.44-1.38 2.83M13 3.5c.73-.83 1.94-1.46 2.94-1.5.13 1.17-.34 2.35-1.04 3.19-.69.85-1.83 1.51-2.95 1.42-.15-1.15.41-2.35 1.05-3.11z',
    filled: true,
  },
  /** Tux, the Linux mark, by Larry Ewing and The GIMP (path via
   * simple-icons `linux`). By far the registry's largest path;
   * accepted because nothing simpler says "Linux" at a glance. */
  linux: {
    d: 'M12.504 0c-.155 0-.315.008-.48.021-4.226.333-3.105 4.807-3.17 6.298-.076 1.092-.3 1.953-1.05 3.02-.885 1.051-2.127 2.75-2.716 4.521-.278.832-.41 1.684-.287 2.489a.424.424 0 00-.11.135c-.26.268-.45.6-.663.839-.199.199-.485.267-.797.4-.313.136-.658.269-.864.68-.09.189-.136.394-.132.602 0 .199.027.4.055.536.058.399.116.728.04.97-.249.68-.28 1.145-.106 1.484.174.334.535.47.94.601.81.2 1.91.135 2.774.6.926.466 1.866.67 2.616.47.526-.116.97-.464 1.208-.946.587-.003 1.23-.269 2.26-.334.699-.058 1.574.267 2.577.2.025.134.063.198.114.333l.003.003c.391.778 1.113 1.132 1.884 1.071.771-.06 1.592-.536 2.257-1.306.631-.765 1.683-1.084 2.378-1.503.348-.199.629-.469.649-.853.023-.4-.2-.811-.714-1.376v-.097l-.003-.003c-.17-.2-.25-.535-.338-.926-.085-.401-.182-.786-.492-1.046h-.003c-.059-.054-.123-.067-.188-.135a.357.357 0 00-.19-.064c.431-1.278.264-2.55-.173-3.694-.533-1.41-1.465-2.638-2.175-3.483-.796-1.005-1.576-1.957-1.56-3.368.026-2.152.236-6.133-3.544-6.139zm.529 3.405h.013c.213 0 .396.062.584.198.19.135.33.332.438.533.105.259.158.459.166.724 0-.02.006-.04.006-.06v.105a.086.086 0 01-.004-.021l-.004-.024a1.807 1.807 0 01-.15.706.953.953 0 01-.213.335.71.71 0 00-.088-.042c-.104-.045-.198-.064-.284-.133a1.312 1.312 0 00-.22-.066c.05-.06.146-.133.183-.198.053-.128.082-.264.088-.402v-.02a1.21 1.21 0 00-.061-.4c-.045-.134-.101-.2-.183-.333-.084-.066-.167-.132-.267-.132h-.016c-.093 0-.176.03-.262.132a.8.8 0 00-.205.334 1.18 1.18 0 00-.09.4v.019c.002.089.008.179.02.267-.193-.067-.438-.135-.607-.202a1.635 1.635 0 01-.018-.2v-.02a1.772 1.772 0 01.15-.768c.082-.22.232-.406.43-.533a.985.985 0 01.594-.2zm-2.962.059h.036c.142 0 .27.048.399.135.146.129.264.288.344.465.09.199.14.4.153.667v.004c.007.134.006.2-.002.266v.08c-.03.007-.056.018-.083.024-.152.055-.274.135-.393.2.012-.09.013-.18.003-.267v-.015c-.012-.133-.04-.2-.082-.333a.613.613 0 00-.166-.267.248.248 0 00-.183-.064h-.021c-.071.006-.13.04-.186.132a.552.552 0 00-.12.27.944.944 0 00-.023.33v.015c.012.135.037.2.08.334.046.134.098.2.166.268.01.009.02.018.034.024-.07.057-.117.07-.176.136a.304.304 0 01-.131.068 2.62 2.62 0 01-.275-.402 1.772 1.772 0 01-.155-.667 1.759 1.759 0 01.08-.668 1.43 1.43 0 01.283-.535c.128-.133.26-.2.418-.2zm1.37 1.706c.332 0 .733.065 1.216.399.293.2.523.269 1.052.468h.003c.255.136.405.266.478.399v-.131a.571.571 0 01.016.47c-.123.31-.516.643-1.063.842v.002c-.268.135-.501.333-.775.465-.276.135-.588.292-1.012.267a1.139 1.139 0 01-.448-.067 3.566 3.566 0 01-.322-.198c-.195-.135-.363-.332-.612-.465v-.005h-.005c-.4-.246-.616-.512-.686-.71-.07-.268-.005-.47.193-.6.224-.135.38-.271.483-.336.104-.074.143-.102.176-.131h.002v-.003c.169-.202.436-.47.839-.601.139-.036.294-.065.466-.065zm2.8 2.142c.358 1.417 1.196 3.475 1.735 4.473.286.534.855 1.659 1.102 3.024.156-.005.33.018.513.064.646-1.671-.546-3.467-1.089-3.966-.22-.2-.232-.335-.123-.335.59.534 1.365 1.572 1.646 2.757.13.535.16 1.104.021 1.67.067.028.135.06.205.067 1.032.534 1.413.938 1.23 1.537v-.043c-.06-.003-.12 0-.18 0h-.016c.151-.467-.182-.825-1.065-1.224-.915-.4-1.646-.336-1.77.465-.008.043-.013.066-.018.135-.068.023-.139.053-.209.064-.43.268-.662.669-.793 1.187-.13.533-.17 1.156-.205 1.869v.003c-.02.334-.17.838-.319 1.35-1.5 1.072-3.58 1.538-5.348.334a2.645 2.645 0 00-.402-.533 1.45 1.45 0 00-.275-.333c.182 0 .338-.03.465-.067a.615.615 0 00.314-.334c.108-.267 0-.697-.345-1.163-.345-.467-.931-.995-1.788-1.521-.63-.4-.986-.87-1.15-1.396-.165-.534-.143-1.085-.015-1.645.245-1.07.873-2.11 1.274-2.763.107-.065.037.135-.408.974-.396.751-1.14 2.497-.122 3.854a8.123 8.123 0 01.647-2.876c.564-1.278 1.743-3.504 1.836-5.268.048.036.217.135.289.202.218.133.38.333.59.465.21.201.477.335.876.335.039.003.075.006.11.006.412 0 .73-.134.997-.268.29-.134.52-.334.74-.4h.005c.467-.135.835-.402 1.044-.7zm2.185 8.958c.037.6.343 1.245.882 1.377.588.134 1.434-.333 1.791-.765l.211-.01c.315-.007.577.01.847.268l.003.003c.208.199.305.53.391.876.085.4.154.78.409 1.066.486.527.645.906.636 1.14l.003-.007v.018l-.003-.012c-.015.262-.185.396-.498.595-.63.401-1.746.712-2.457 1.57-.618.737-1.37 1.14-2.036 1.191-.664.053-1.237-.2-1.574-.898l-.005-.003c-.21-.4-.12-1.025.056-1.69.176-.668.428-1.344.463-1.897.037-.714.076-1.335.195-1.814.12-.465.308-.797.641-.984l.045-.022zm-10.814.049h.01c.053 0 .105.005.157.014.376.055.706.333 1.023.752l.91 1.664.003.003c.243.533.754 1.064 1.189 1.637.434.598.77 1.131.729 1.57v.006c-.057.744-.48 1.148-1.125 1.294-.645.135-1.52.002-2.395-.464-.968-.536-2.118-.469-2.857-.602-.369-.066-.61-.2-.723-.4-.11-.2-.113-.602.123-1.23v-.004l.002-.003c.117-.334.03-.752-.027-1.118-.055-.401-.083-.71.043-.94.16-.334.396-.4.69-.533.294-.135.64-.202.915-.47h.002v-.002c.256-.268.445-.601.668-.838.19-.201.38-.336.663-.336zm7.159-9.074c-.435.201-.945.535-1.488.535-.542 0-.97-.267-1.28-.466-.154-.134-.28-.268-.373-.335-.164-.134-.144-.333-.074-.333.109.016.129.134.199.2.096.066.215.2.36.333.292.2.68.467 1.167.467.485 0 1.053-.267 1.398-.466.195-.135.445-.334.648-.467.156-.136.149-.267.279-.267.128.016.034.134-.147.332a8.097 8.097 0 01-.69.468zm-1.082-1.583V5.64c-.006-.02.013-.042.029-.05.074-.043.18-.027.26.004.063 0 .16.067.15.135-.006.049-.085.066-.135.066-.055 0-.092-.043-.141-.068-.052-.018-.146-.008-.163-.065zm-.551 0c-.02.058-.113.049-.166.066-.047.025-.086.068-.14.068-.05 0-.13-.02-.136-.068-.01-.066.088-.133.15-.133.08-.031.184-.047.259-.005.019.009.036.03.03.05v.02h.003z',
    filled: true,
  },
  /** Windows flag. Distinct from `microsoft` (the four-square
   * services mark kept for Entra / Graph / Intune affordances). */
  windows: {
    d: 'M0 3.449L9.75 2.1v9.451H0m10.949-9.602L24 0v11.4H10.949M0 12.6h9.75v9.451L0 20.699M10.949 12.6H24V24l-12.9-1.801',
    filled: true,
  },
} satisfies Record<string, IconDef>

export type IconName = keyof typeof ICON_REGISTRY

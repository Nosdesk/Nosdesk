// The welcome's type roles, in one place, all on the product's tokens:
//   the writing line   text-2xl/3xl semibold (one, on the first ticket)
//   a title or value   text-sm medium, primary
//   a state line       text-sm, secondary
//   a label            text-xs-plus, tertiary
// One signal per meaning: the accent fill is the one action that makes
// something; an action in words is primary text with an underline.

/** A title, or a value that names itself (an address, a link). */
export const TITLE = 'text-sm leading-snug font-medium text-primary [overflow-wrap:anywhere]'
/** A state line: a fact in words. */
export const LINE = 'text-sm leading-normal text-secondary [overflow-wrap:anywhere]'
/** What a value is. */
export const LABEL = 'text-xs-plus leading-normal text-tertiary'
/** An action written as words. */
export const ACTION =
  'cursor-pointer rounded-sm text-left text-sm font-medium text-primary underline! decoration-strong decoration-1 underline-offset-4 transition-colors hover:decoration-current focus-visible:decoration-current disabled:cursor-default disabled:opacity-60'

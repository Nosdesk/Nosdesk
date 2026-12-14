/**
 * Converting totals for display. A converted figure is approximate, carries
 * its rate date and sits beside the per-currency totals; it is never sent
 * back or stored. `factor` is the server's rule
 * (`backend/src/services/exchange_rates.rs`), and both read the case table
 * in `backend/tests/fixtures/exchange_rates_convert.json`.
 */
import type { ExchangeRate } from '../services/exchangeRatesService'
import { getDateConfig } from './dateUtils'

const EURO = 'EUR'

/** What converting one unit multiplies by, and the date of the oldest rate
 *  it rests on. */
export interface Factor {
  factor: number
  date: string | null
  /** Whether it rests on a fetched rate, which can go stale. */
  fetched: boolean
}

/**
 * How much one unit of `from` is in `to`: 1 for the same currency; a rate
 * the workspace entered for the pair, either way round; else through the
 * euro from the reference rates; else none. Entered rates never chain.
 */
export function factor(rates: readonly ExchangeRate[], from: string, to: string): Factor | null {
  if (from === to) return { factor: 1, date: null, fetched: false }
  const manual = (base: string, quote: string) =>
    rates.find((r) => r.source === 'manual' && r.base === base && r.quote === quote)
  const direct = manual(from, to)
  if (direct) return { factor: direct.rate, date: direct.date, fetched: false }
  const inverse = manual(to, from)
  if (inverse) return { factor: 1 / inverse.rate, date: inverse.date, fetched: false }
  const perEuro = (code: string): { rate: number; date: string | null } | null => {
    if (code === EURO) return { rate: 1, date: null }
    const r = rates.find((x) => x.source === 'ecb' && x.base === EURO && x.quote === code)
    return r ? { rate: r.rate, date: r.date } : null
  }
  const a = perEuro(from)
  const b = perEuro(to)
  if (!a || !b) return null
  const dates = [a.date, b.date].filter((d): d is string => d !== null).sort()
  return { factor: b.rate / a.rate, date: dates[0] ?? null, fetched: true }
}

/** A total in one currency, as the server sends it. */
export interface CurrencyAmount {
  currency: string
  /** A decimal string, or null for a code the server couldn't format. */
  amount: string | null
}

/** The sum of several currencies in one, for display. */
export interface ApproxTotal {
  value: number
  currency: string
  /** The oldest rate it rests on, or null when none was needed. */
  date: string | null
  /** A fetched rate it rests on is older than the stale limit. */
  stale: boolean
}

/** Whole days from `date` to `today`, both YYYY-MM-DD. */
function daysBetween(date: string, today: string): number {
  return Math.round((Date.parse(`${today}T00:00:00Z`) - Date.parse(`${date}T00:00:00Z`)) / 86_400_000)
}

/** Whether a fetched rate dated `date` reads as not updated by `today`
 *  (both YYYY-MM-DD): older than `staleAfterDays`, as the server counts. */
export function isStale(date: string, today: string, staleAfterDays: number): boolean {
  return daysBetween(date, today) > staleAfterDays
}

/**
 * `totals` summed in `target`, or null when there is nothing to convert
 * (every total is already in `target`) or any currency has no rate: a
 * partial sum would be a wrong total, so the per-currency list stands alone.
 */
export function approxTotal(
  totals: readonly CurrencyAmount[],
  rates: readonly ExchangeRate[],
  target: string | null | undefined,
  staleAfterDays: number,
  today: string,
): ApproxTotal | null {
  if (!target || totals.length === 0 || totals.every((t) => t.currency === target)) return null
  let value = 0
  let date: string | null = null
  let stale = false
  for (const total of totals) {
    const amount = total.amount === null ? NaN : Number(total.amount)
    if (!Number.isFinite(amount)) return null
    const f = factor(rates, total.currency, target)
    if (!f) return null
    value += amount * f.factor
    if (f.date && (date === null || f.date < date)) date = f.date
    if (f.fetched && f.date && isStale(f.date, today, staleAfterDays)) stale = true
  }
  return { value, currency: target, date, stale }
}

/** An approximate amount: whole units from 100 up, else up to two decimals. */
export function formatApprox(value: number, currency: string, locale?: string): string {
  const digits = Math.abs(value) >= 100 ? 0 : 2
  try {
    return new Intl.NumberFormat(locale ?? getDateConfig().defaultLocale, {
      style: 'currency',
      currency,
      minimumFractionDigits: 0,
      maximumFractionDigits: digits,
    }).format(value)
  } catch {
    return `${value.toFixed(digits)} ${currency}`
  }
}

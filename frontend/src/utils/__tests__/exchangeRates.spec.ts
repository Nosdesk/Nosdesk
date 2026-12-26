import { describe, expect, it } from 'vitest'
import type { ExchangeRate } from '@nosdesk/core/services/exchangeRatesService'
import { approxTotal, factor, formatApprox } from '@nosdesk/core/utils/exchangeRates'
// The shared case table, which the server's tests read too
// (services/exchange_rates.rs), so both sides convert alike.
import tableJson from '../../../../backend/tests/fixtures/exchange_rates_convert.json?raw'

interface Case {
  name: string
  from: string
  to: string
  factor: number | null
  date: string | null
  fetched: boolean | null
}

const table = JSON.parse(tableJson) as { rates: ExchangeRate[]; cases: Case[] }

describe('factor', () => {
  it.each(table.cases.map((c) => [c.name, c] as const))('%s', (_name, c) => {
    const got = factor(table.rates, c.from, c.to)
    if (c.factor === null) {
      expect(got).toBeNull()
      return
    }
    expect(got).not.toBeNull()
    expect(got!.factor).toBeCloseTo(c.factor, 9)
    expect(got!.date).toBe(c.date)
    if (c.fetched !== null) expect(got!.fetched).toBe(c.fetched)
  })
})

describe('approxTotal', () => {
  const rates = table.rates

  it('sums every currency in the target, dated by the oldest rate', () => {
    const total = approxTotal(
      [
        { currency: 'USD', amount: '80.00' },
        { currency: 'AUD', amount: '100.00' },
        { currency: 'GBP', amount: '10.00' },
      ],
      rates,
      'AUD',
      7,
      '2026-12-10',
    )
    // US$80 at the entered 1.5 is A$120; £10 through the euro is A$20.
    expect(total).not.toBeNull()
    expect(total!.value).toBeCloseTo(240, 9)
    expect(total!.currency).toBe('AUD')
    expect(total!.date).toBe('2026-12-01')
    expect(total!.stale).toBe(false)
    expect(total!.missing).toEqual([])
  })

  it('says a fetched rate older than the limit is not updated', () => {
    const total = approxTotal([{ currency: 'GBP', amount: '10' }], rates, 'USD', 7, '2026-12-14')
    expect(total!.stale).toBe(true)
    // An entered rate is the admin's figure and never goes stale.
    const entered = approxTotal([{ currency: 'USD', amount: '10' }], rates, 'AUD', 7, '2027-06-01')
    expect(entered!.stale).toBe(false)
  })

  it('sums what converts and lists what no rate converts', () => {
    const total = approxTotal(
      [
        { currency: 'AUD', amount: '100' },
        { currency: 'USD', amount: '80' },
        { currency: 'JPY', amount: '5000' },
        { currency: 'CHF', amount: null },
      ],
      rates,
      'AUD',
      7,
      '2026-12-12',
    )
    expect(total).not.toBeNull()
    expect(total!.value).toBeCloseTo(220, 9)
    expect(total!.missing).toEqual([
      { currency: 'JPY', amount: '5000' },
      { currency: 'CHF', amount: null },
    ])
  })

  it('gives nothing when no other currency converts', () => {
    // Only the target's own total would be left, which the list shows.
    expect(
      approxTotal(
        [
          { currency: 'AUD', amount: '100' },
          { currency: 'JPY', amount: '5000' },
        ],
        rates,
        'AUD',
        7,
        '2026-12-12',
      ),
    ).toBeNull()
    expect(approxTotal([{ currency: 'USD', amount: null }], rates, 'AUD', 7, '2026-12-12')).toBeNull()
  })

  it('gives nothing when every total is already in the target or there is none', () => {
    expect(approxTotal([{ currency: 'AUD', amount: '100' }], rates, 'AUD', 7, '2026-12-12')).toBeNull()
    expect(approxTotal([{ currency: 'USD', amount: '1' }], rates, null, 7, '2026-12-12')).toBeNull()
    expect(approxTotal([], rates, 'AUD', 7, '2026-12-12')).toBeNull()
  })
})

describe('formatApprox', () => {
  it('rounds to whole units from 100 up', () => {
    expect(formatApprox(1345.4, 'AUD', 'en-AU')).toBe('$1,345')
    expect(formatApprox(12.345, 'USD', 'en-US')).toBe('$12.35')
  })
})

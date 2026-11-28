import { describe, it, expect } from 'vitest'
import dayjs from 'dayjs'
import { startOfWeek, daysUntil, isOverdue } from '../date'

describe('startOfWeek', () => {
  it('周四返回本周周一', () => {
    expect(startOfWeek(dayjs('2026-11-26')).format('YYYY-MM-DD')).toBe('2026-11-23')
  })

  it('周日返回本周周一（而非下周）', () => {
    expect(startOfWeek(dayjs('2026-11-29')).format('YYYY-MM-DD')).toBe('2026-11-23')
  })

  it('周一返回自身', () => {
    expect(startOfWeek(dayjs('2026-11-23')).format('YYYY-MM-DD')).toBe('2026-11-23')
  })
})

describe('daysUntil', () => {
  const now = dayjs('2026-11-26')

  it('未来日期为正', () => {
    expect(daysUntil(dayjs('2026-11-28'), now)).toBe(2)
  })

  it('过去日期为负', () => {
    expect(daysUntil(dayjs('2026-11-25'), now)).toBe(-1)
  })

  it('当天为 0', () => {
    expect(daysUntil(dayjs('2026-11-26'), now)).toBe(0)
  })
})

describe('isOverdue', () => {
  const now = dayjs('2026-11-26')

  it('过去日期过期', () => {
    expect(isOverdue(dayjs('2026-11-25'), now)).toBe(true)
  })

  it('当天未过期', () => {
    expect(isOverdue(dayjs('2026-11-26'), now)).toBe(false)
  })
})

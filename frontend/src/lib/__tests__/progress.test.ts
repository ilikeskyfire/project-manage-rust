import { describe, it, expect } from 'vitest'
import { percent, ratio } from '../progress'

describe('percent', () => {
  it('正常四舍五入', () => {
    expect(percent(2, 4)).toBe(50)
    expect(percent(6, 11)).toBe(55)
  })

  it('total 为 0 返回 0', () => {
    expect(percent(0, 0)).toBe(0)
  })

  it('done 为 0', () => {
    expect(percent(0, 10)).toBe(0)
  })
})

describe('ratio', () => {
  it('返回完成数/总数', () => {
    expect(ratio(6, 11)).toBe('6/11')
  })
})

import { describe, it, expect } from 'vitest'
import { initials, avatarGradient } from '../avatar'

describe('initials', () => {
  it('返回首个字符', () => {
    expect(initials('林深')).toBe('林')
  })

  it('空名返回兜底', () => {
    expect(initials('')).toBe('?')
    expect(initials('   ')).toBe('?')
  })
})

describe('avatarGradient', () => {
  it('生成渐变背景', () => {
    expect(avatarGradient('#E4552B')).toContain('linear-gradient')
  })
})

import { describe, it, expect } from 'vitest'
import { render, screen } from '@testing-library/react'
import { EmptyState } from '../EmptyState'

describe('EmptyState', () => {
  it('渲染标题与描述', () => {
    render(<EmptyState title="还没有项目" description="新建或导入一个项目" />)

    expect(screen.getByText('还没有项目')).toBeInTheDocument()
    expect(screen.getByText('新建或导入一个项目')).toBeInTheDocument()
  })

  it('有 action 时渲染动作区', () => {
    render(<EmptyState title="空" action={<button type="button">新建</button>} />)

    expect(screen.getByRole('button', { name: '新建' })).toBeInTheDocument()
  })
})

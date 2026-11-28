import { describe, it, expect } from 'vitest'
import { render, screen } from '@testing-library/react'
import { TaskCard } from '../TaskCard'
import type { Task } from '../../../types/api'

const baseTask: Task = {
  id: 'tsk_1',
  projectId: 'prj_1',
  statusId: 'sts_2',
  title: '登录态失效处理',
  description: '',
  priority: 'high',
  labels: ['前端'],
  dueDate: '2026-11-28',
  assigneeId: null,
  completedAt: null,
  createdAt: '',
  updatedAt: '',
  subtasks: [
    { id: 'sub_1', title: '复现', done: true, order: 0 },
    { id: 'sub_2', title: '修复', done: false, order: 1 },
  ],
}

describe('TaskCard', () => {
  it('渲染标题、标签与子任务进度', () => {
    render(<TaskCard task={baseTask} />)

    expect(screen.getByText('登录态失效处理')).toBeInTheDocument()
    expect(screen.getByText('前端')).toBeInTheDocument()
    expect(screen.getByText('1/2')).toBeInTheDocument()
  })

  it('过期任务显示红色提示', () => {
    render(<TaskCard task={{ ...baseTask, dueDate: '2026-11-20' }} />)

    expect(screen.getByText(/已过期/)).toBeInTheDocument()
  })
})

import { describe, it, expect } from 'vitest'
import { render, screen } from '@testing-library/react'
import { ProjectCard } from '../ProjectCard'
import type { Project } from '../../../types/api'

const project: Project = {
  id: 'prj_1',
  name: 'DevHub 官网改版',
  tagline: '让团队每天少开一个会',
  description: '重构官网与工作台',
  logo: 'icon-leaf',
  cover: 'gradient-1',
  types: ['web'],
  stacks: ['react', 'node'],
  platforms: ['web'],
  openTaskCount: 6,
  progress: 25,
  createdAt: '',
  updatedAt: '',
}

describe('ProjectCard', () => {
  it('渲染名称、tagline、类型标签、进度与待办数', () => {
    render(<ProjectCard project={project} />)

    expect(screen.getByText('DevHub 官网改版')).toBeInTheDocument()
    expect(screen.getByText('让团队每天少开一个会')).toBeInTheDocument()
    expect(screen.getByText('Web')).toBeInTheDocument()
    expect(screen.getByText('6 个待办')).toBeInTheDocument()
    expect(screen.getByText('25%')).toBeInTheDocument()
  })

  it('类型超过 3 个时显示 +N', () => {
    render(<ProjectCard project={{ ...project, types: ['web', 'mobile', 'desktop', 'backend'] }} />)

    expect(screen.getByText('+1')).toBeInTheDocument()
  })
})

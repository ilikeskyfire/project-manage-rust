import { describe, it, expect } from 'vitest'
import { screen } from '@testing-library/react'
import { MemoryRouter } from 'react-router-dom'
import { AppShell } from '../AppShell'
import { renderWithProviders } from '../../../test/utils'
import type { User } from '../../../types/api'

const user: User = {
  id: 'usr_1',
  name: '林深',
  jobTitle: '项目经理',
  email: 'linshen@devhub.local',
  avatarColor: '#E4552B',
}

describe('AppShell', () => {
  it('渲染侧栏、顶栏用户与内容区', () => {
    renderWithProviders(
      <MemoryRouter>
        <AppShell user={user}>内容区</AppShell>
      </MemoryRouter>,
    )

    expect(screen.getByText('DevHub')).toBeInTheDocument()
    expect(screen.getByText('林深')).toBeInTheDocument()
    expect(screen.getByText('内容区')).toBeInTheDocument()
  })
})

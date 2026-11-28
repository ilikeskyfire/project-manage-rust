import { describe, it, expect, vi } from 'vitest'
import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { UserMenu } from '../UserMenu'
import type { User } from '../../../types/api'

const user: User = {
  id: 'usr_1',
  name: '林深',
  jobTitle: '项目经理',
  email: 'linshen@devhub.local',
  avatarColor: '#E4552B',
}

describe('UserMenu', () => {
  it('渲染头像首字与昵称', () => {
    render(<UserMenu user={user} />)

    expect(screen.getByText('林深')).toBeInTheDocument()
  })

  it('点击展开菜单三项', async () => {
    render(<UserMenu user={user} />)

    await userEvent.click(screen.getByRole('button', { name: '用户菜单' }))

    expect(screen.getByText('个人资料')).toBeInTheDocument()
    expect(screen.getByText('重置演示数据')).toBeInTheDocument()
    expect(screen.getByText('退出登录')).toBeInTheDocument()
  })

  it('点击退出登录触发回调', async () => {
    const onLogout = vi.fn()
    render(<UserMenu user={user} onLogout={onLogout} />)

    await userEvent.click(screen.getByRole('button', { name: '用户菜单' }))
    await userEvent.click(screen.getByText('退出登录'))

    expect(onLogout).toHaveBeenCalledTimes(1)
  })

  it('点击重置触发回调', async () => {
    const onReset = vi.fn()
    render(<UserMenu user={user} onReset={onReset} />)

    await userEvent.click(screen.getByRole('button', { name: '用户菜单' }))
    await userEvent.click(screen.getByText('重置演示数据'))

    expect(onReset).toHaveBeenCalledTimes(1)
  })
})

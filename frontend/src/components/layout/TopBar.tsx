import { useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { useQueryClient } from '@tanstack/react-query'
import { UserMenu } from './UserMenu'
import { NotificationBell } from '../feature/NotificationBell'
import { ConfirmDialog } from '../ui/ConfirmDialog'
import { resetData } from '../../api/dev'
import { CURRENT_USER_KEY } from '../../api/client'
import { useUsers } from '../../hooks/useMe'
import type { User } from '../../types/api'

export function TopBar({ user }: { user: User }) {
  const qc = useQueryClient()
  const nav = useNavigate()
  const users = useUsers().data?.items ?? []
  const [confirmOpen, setConfirmOpen] = useState(false)

  function handleSwitch(userId: string): void {
    localStorage.setItem(CURRENT_USER_KEY, userId)
    qc.clear()
    window.location.reload()
  }

  async function handleReset(): Promise<void> {
    await resetData()
    qc.clear()
    nav('/')
    setConfirmOpen(false)
  }

  function handleLogout(): void {
    window.alert('演示环境不提供退出登录')
  }

  return (
    <header className="flex h-16 shrink-0 items-center justify-between border-b border-line bg-surface px-8">
      <div className="text-sm text-ink-2">工作台</div>
      <div className="flex items-center gap-3">
        <NotificationBell />
        <select
          value={user.id}
          onChange={(e) => handleSwitch(e.target.value)}
          aria-label="切换用户"
          className="rounded-control border border-line bg-surface px-2 py-1 text-xs text-ink-2"
        >
          {users.map((u) => (
            <option key={u.id} value={u.id}>
              {u.name} · {u.jobTitle}
            </option>
          ))}
        </select>
        <UserMenu user={user} onReset={() => setConfirmOpen(true)} onLogout={handleLogout} />
      </div>

      <ConfirmDialog
        open={confirmOpen}
        title="重置演示数据"
        description="所有改动将被清除，恢复到初始演示数据。确定继续？"
        confirmLabel="重置"
        onConfirm={handleReset}
        onCancel={() => setConfirmOpen(false)}
      />
    </header>
  )
}

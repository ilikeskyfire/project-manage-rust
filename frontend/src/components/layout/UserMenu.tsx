import { useEffect, useRef, useState } from 'react'
import { initials, avatarGradient } from '../../lib/avatar'
import { cn } from '../../lib/cn'
import type { User } from '../../types/api'

export interface UserMenuProps {
  user: User
  onProfile?: () => void
  onOrg?: () => void
  onReset?: () => void
  onLogout?: () => void
}

export function UserMenu({ user, onProfile, onOrg, onReset, onLogout }: UserMenuProps) {
  const [open, setOpen] = useState(false)
  const ref = useRef<HTMLDivElement>(null)

  useEffect(() => {
    function onClick(e: MouseEvent): void {
      if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false)
    }
    document.addEventListener('mousedown', onClick)
    return () => document.removeEventListener('mousedown', onClick)
  }, [])

  return (
    <div ref={ref} className="relative">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        aria-label="用户菜单"
        className="flex items-center gap-2 rounded-full px-1 py-1 hover:bg-line"
      >
        <span
          className="flex h-8 w-8 items-center justify-center rounded-full text-sm font-medium text-white"
          style={{ background: avatarGradient(user.avatarColor) }}
        >
          {initials(user.name)}
        </span>
        <span className="hidden text-sm text-ink md:inline">{user.name}</span>
      </button>

      {open && (
        <div className="absolute right-0 top-full z-20 mt-2 w-48 rounded-card border border-line bg-surface shadow-modal">
          <div className="border-b border-line px-4 py-3">
            <div className="text-sm font-medium text-ink">{user.name}</div>
            <div className="text-xs text-ink-2">{user.jobTitle}</div>
          </div>
          <MenuItem label="组织设置" onClick={onOrg} />
          <MenuItem label="个人资料" onClick={onProfile} />
          <MenuItem label="重置演示数据" onClick={onReset} />
          <MenuItem label="退出登录" onClick={onLogout} />
        </div>
      )}
    </div>
  )
}

function MenuItem({ label, onClick }: { label: string; onClick?: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cn('block w-full px-4 py-2 text-left text-sm text-ink hover:bg-bg')}
    >
      {label}
    </button>
  )
}

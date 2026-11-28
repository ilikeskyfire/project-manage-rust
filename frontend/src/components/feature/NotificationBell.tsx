import { useEffect, useRef, useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { useMarkAllNotificationsRead, useMarkNotificationRead, useNotifications } from '../../hooks/useNotifications'

export function NotificationBell() {
  const nav = useNavigate()
  const { data } = useNotifications()
  const markRead = useMarkNotificationRead()
  const markAllRead = useMarkAllNotificationsRead()
  const [open, setOpen] = useState(false)
  const ref = useRef<HTMLDivElement>(null)

  useEffect(() => {
    function onClick(e: MouseEvent): void {
      if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false)
    }
    document.addEventListener('mousedown', onClick)
    return () => document.removeEventListener('mousedown', onClick)
  }, [])

  const items = data?.items ?? []
  const unread = data?.unreadCount ?? 0

  function handleClick(link: string, id: string): void {
    markRead.mutate(id)
    setOpen(false)
    nav(link)
  }

  return (
    <div ref={ref} className="relative">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        aria-label="通知"
        className="relative rounded-control px-3 py-1.5 text-sm text-ink-2 hover:bg-bg"
      >
        通知
        {unread > 0 && (
          <span className="absolute -right-0.5 -top-0.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-critical px-1 text-[10px] text-white">
            {unread > 99 ? '99+' : unread}
          </span>
        )}
      </button>

      {open && (
        <div className="absolute right-0 top-full z-20 mt-2 w-80 animate-pop-in rounded-card border border-line bg-surface shadow-modal">
          <div className="flex items-center justify-between border-b border-line px-4 py-2">
            <span className="text-sm font-medium text-ink">通知</span>
            {unread > 0 && (
              <button type="button" onClick={() => markAllRead.mutate()} className="text-xs text-primary">
                全部已读
              </button>
            )}
          </div>
          <div className="max-h-80 overflow-auto">
            {items.length === 0 ? (
              <div className="px-4 py-8 text-center text-sm text-ink-3">暂无通知</div>
            ) : (
              items.map((n) => (
                <button
                  key={n.id}
                  type="button"
                  onClick={() => handleClick(n.link, n.id)}
                  className="block w-full border-b border-line px-4 py-3 text-left hover:bg-bg"
                >
                  <div className="flex items-center gap-2">
                    {!n.readAt && <span className="h-2 w-2 shrink-0 rounded-full bg-primary" />}
                    <span className="text-sm text-ink">{n.title}</span>
                  </div>
                  <div className="mt-0.5 truncate text-xs text-ink-3">{n.content}</div>
                </button>
              ))
            )}
          </div>
        </div>
      )}
    </div>
  )
}

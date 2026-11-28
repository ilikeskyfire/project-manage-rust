import type { ReactNode } from 'react'

export function EmptyState({
  title,
  description,
  action,
}: {
  title: string
  description?: string
  action?: ReactNode
}) {
  return (
    <div className="flex flex-col items-center justify-center px-6 py-16 text-center">
      <div className="text-sm font-medium text-ink">{title}</div>
      {description && <div className="mt-1 text-xs text-ink-2">{description}</div>}
      {action && <div className="mt-4">{action}</div>}
    </div>
  )
}

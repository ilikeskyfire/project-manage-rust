import dayjs from 'dayjs'
import { cn } from '../../lib/cn'
import { isOverdue } from '../../lib/date'
import { ratio } from '../../lib/progress'
import type { Task } from '../../types/api'

export function TaskCard({ task, onEdit }: { task: Task; onEdit?: (task: Task) => void }) {
  const done = task.subtasks.filter((s) => s.done).length
  const overdue = task.dueDate != null && isOverdue(dayjs(task.dueDate))

  return (
    <div
      className="cursor-pointer rounded-control border border-line bg-surface p-3 transition-colors hover:border-primary/40"
      onClick={() => onEdit?.(task)}
    >
      <div className="text-sm text-ink">{task.title}</div>

      {task.dueDate && (
        <div className={cn('mt-1 text-xs', overdue ? 'text-critical' : 'text-ink-3')}>
          {dayjs(task.dueDate).format('M月D日')}
          {overdue && ' · 已过期'}
        </div>
      )}

      {task.labels.length > 0 && (
        <div className="mt-2 flex flex-wrap gap-1">
          {task.labels.map((l) => (
            <span key={l} className="rounded-tag bg-bg px-1.5 py-0.5 text-xs text-ink-2">
              {l}
            </span>
          ))}
        </div>
      )}

      {task.subtasks.length > 0 && (
        <div className="mt-2 text-xs text-ink-3">{ratio(done, task.subtasks.length)}</div>
      )}
    </div>
  )
}

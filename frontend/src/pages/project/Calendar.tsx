import { useState } from 'react'
import { useParams } from 'react-router-dom'
import dayjs from 'dayjs'
import { cn } from '../../lib/cn'
import { startOfWeek } from '../../lib/date'
import { useTasks } from '../../hooks/useTasks'
import { useMilestones } from '../../hooks/useRoadmap'

const WEEKDAYS = ['一', '二', '三', '四', '五', '六', '日']

export default function Calendar() {
  const { projectId } = useParams()
  const [month, setMonth] = useState(dayjs().startOf('month'))
  const tasks = useTasks(projectId!).data?.items ?? []
  const milestones = useMilestones(projectId!).data?.items ?? []

  const events = new Map<string, { title: string; type: 'task' | 'milestone' }[]>()
  for (const t of tasks) {
    if (t.dueDate) {
      const key = dayjs(t.dueDate).format('YYYY-MM-DD')
      events.set(key, [...(events.get(key) ?? []), { title: t.title, type: 'task' }])
    }
  }
  for (const m of milestones) {
    const key = dayjs(m.date).format('YYYY-MM-DD')
    events.set(key, [...(events.get(key) ?? []), { title: m.title, type: 'milestone' }])
  }

  const start = startOfWeek(month)
  const days = Array.from({ length: 42 }, (_, i) => start.add(i, 'day'))

  return (
    <div>
      <div className="flex items-center justify-between">
        <h1 className="text-[26px] font-semibold text-ink">日历</h1>
        <div className="flex items-center gap-2">
          <button type="button" onClick={() => setMonth(month.subtract(1, 'month'))} className="rounded-control border border-line px-2 py-1 text-sm text-ink-2 hover:bg-bg">
            ‹
          </button>
          <span className="text-sm font-medium text-ink">{month.format('YYYY年M月')}</span>
          <button type="button" onClick={() => setMonth(month.add(1, 'month'))} className="rounded-control border border-line px-2 py-1 text-sm text-ink-2 hover:bg-bg">
            ›
          </button>
          <button type="button" onClick={() => setMonth(dayjs().startOf('month'))} className="rounded-control border border-line px-3 py-1 text-sm text-ink-2 hover:bg-bg">
            今天
          </button>
        </div>
      </div>

      <div className="mt-4 overflow-hidden rounded-card border border-line bg-surface">
        <div className="grid grid-cols-7 border-b border-line">
          {WEEKDAYS.map((d) => (
            <div key={d} className="px-2 py-2 text-center text-xs text-ink-3">
              {d}
            </div>
          ))}
        </div>
        <div className="grid grid-cols-7">
          {days.map((day) => {
            const key = day.format('YYYY-MM-DD')
            const dayEvents = events.get(key) ?? []
            const isToday = day.isSame(dayjs(), 'day')
            const inMonth = day.month() === month.month()
            return (
              <div key={key} className={cn('min-h-20 border-b border-r border-line p-1.5', !inMonth && 'bg-bg/50')}>
                <div
                  className={cn(
                    'text-xs',
                    isToday ? 'flex h-5 w-5 items-center justify-center rounded-full bg-primary text-white' : 'text-ink-2',
                  )}
                >
                  {day.date()}
                </div>
                <div className="mt-1 space-y-0.5">
                  {dayEvents.slice(0, 2).map((e, i) => (
                    <div
                      key={i}
                      className={cn(
                        'truncate rounded px-1 py-0.5 text-[11px]',
                        e.type === 'task' ? 'bg-doing/15 text-doing' : 'bg-testing/20 text-testing',
                      )}
                    >
                      {e.title}
                    </div>
                  ))}
                  {dayEvents.length > 2 && <div className="text-[11px] text-ink-3">+{dayEvents.length - 2}</div>}
                </div>
              </div>
            )
          })}
        </div>
      </div>
    </div>
  )
}

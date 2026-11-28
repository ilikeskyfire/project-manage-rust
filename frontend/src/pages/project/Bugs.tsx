import { useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import { cn } from '../../lib/cn'
import { useBugs, useUpdateBug } from '../../hooks/useBugs'
import { useMyRole } from '../../hooks/useMembers'
import { hasPermission } from '../../lib/constants'
import type { Bug, BugSeverity } from '../../types/api'

const SEVERITIES: { value: BugSeverity; label: string; color: string }[] = [
  { value: 'critical', label: '致命', color: '#C93C3C' },
  { value: 'major', label: '严重', color: '#E4552B' },
  { value: 'normal', label: '一般', color: '#E8A33D' },
  { value: 'minor', label: '轻微', color: '#5B8DEF' },
]

const BUG_STATUS: Record<string, { label: string; className: string }> = {
  open: { label: '待处理', className: 'bg-testing/20 text-testing' },
  in_progress: { label: '修复中', className: 'bg-doing/20 text-doing' },
  pending_accept: { label: '待验收', className: 'bg-minor/20 text-minor' },
  resolved: { label: '已解决', className: 'bg-done/20 text-done' },
}

export default function Bugs() {
  const { projectId } = useParams()
  const nav = useNavigate()
  const role = useMyRole(projectId!)
  const [severity, setSeverity] = useState<string>()
  const [search, setSearch] = useState('')

  const all = useBugs(projectId!).data?.items ?? []
  const filtered = useBugs(projectId!, { severity, q: search }).data?.items ?? []
  const updateBug = useUpdateBug(projectId!)

  const sevOf = (b: Bug) => SEVERITIES.find((s) => s.value === b.severity)!
  const countBy = (v: BugSeverity) => all.filter((b) => b.severity === v).length
  const resolvedCount = all.filter((b) => b.status === 'resolved').length

  return (
    <div>
      <div className="flex items-center justify-between">
        <h1 className="text-[26px] font-semibold text-ink">Bug 追踪</h1>
        <div className="flex gap-2">
          <a
            href={`/api/projects/${projectId}/bugs/export.xlsx`}
            download
            className="rounded-control border border-line px-3 py-2 text-sm text-ink-2 hover:bg-bg"
          >
            导出 Excel
          </a>
          <button type="button" onClick={() => nav(`/p/${projectId}/bugs/new`)} className="rounded-control bg-primary px-4 py-2 text-sm text-white hover:bg-primary-hover">
            + 记录 Bug
          </button>
        </div>
      </div>

      <div className="mt-4 grid grid-cols-5 gap-3">
        {SEVERITIES.map((s) => (
          <div key={s.value} className="rounded-card border border-line bg-surface p-3 text-center shadow-card">
            <div className="text-xs" style={{ color: s.color }}>{s.label}</div>
            <div className="mt-1 text-xl font-semibold text-ink">{countBy(s.value)}</div>
          </div>
        ))}
        <div className="rounded-card border border-line bg-surface p-3 text-center shadow-card">
          <div className="text-xs text-ink-3">已解决</div>
          <div className="mt-1 text-xl font-semibold text-ink">{resolvedCount}</div>
        </div>
      </div>

      <div className="mt-4 flex flex-wrap gap-2">
        <input value={search} onChange={(e) => setSearch(e.target.value)} placeholder="搜索 Bug…" className="rounded-control border border-line px-3 py-2 text-sm" />
        <button type="button" onClick={() => setSeverity(undefined)} className={cn('rounded-tag border border-line px-3 py-1 text-xs', !severity && 'bg-primary text-white')}>
          全部
        </button>
        {SEVERITIES.map((s) => (
          <button key={s.value} type="button" onClick={() => setSeverity(s.value)} className={cn('rounded-tag border border-line px-3 py-1 text-xs', severity === s.value && 'bg-primary text-white')}>
            {s.label}
          </button>
        ))}
      </div>

      <div className="mt-4 space-y-2">
        {filtered.length === 0 ? (
          <div className="py-12 text-center text-sm text-ink-3">暂无 Bug</div>
        ) : (
          filtered.map((b) => (
            <div
              key={b.id}
              className="flex cursor-pointer items-center gap-3 border-b border-line py-3 hover:bg-bg"
              onClick={() => nav(`/p/${projectId}/bugs/${b.id}`)}
            >
              <span className="h-3 w-3 shrink-0 rounded-full" style={{ background: sevOf(b).color }} />
              <div className="min-w-0 flex-1">
                <div className="truncate text-sm text-ink">{b.title}</div>
                <div className="mt-0.5 text-xs text-ink-3">{b.version || '—'} · {sevOf(b).label}</div>
              </div>
              <span className={cn('rounded-tag px-2 py-0.5 text-xs', BUG_STATUS[b.status]?.className ?? 'bg-bg text-ink-3')}>
                {BUG_STATUS[b.status]?.label ?? b.status}
              </span>
              {b.status === 'pending_accept' && hasPermission(role, 'bug.verify') && (
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation()
                    updateBug.mutate({ bugId: b.id, data: { status: 'resolved' } })
                  }}
                  className="text-xs text-primary"
                >
                  通过
                </button>
              )}
              {b.status === 'pending_accept' && hasPermission(role, 'bug.verify') && (
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation()
                    updateBug.mutate({ bugId: b.id, data: { status: 'in_progress' } })
                  }}
                  className="text-xs text-ink-3"
                >
                  打回
                </button>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  )
}

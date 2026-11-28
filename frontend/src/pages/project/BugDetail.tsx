import { useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import { useQuery } from '@tanstack/react-query'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'
import { cn } from '../../lib/cn'
import { fetchBug } from '../../api/bugs'
import { useDeleteBug } from '../../hooks/useBugs'
import { useMembers } from '../../hooks/useMembers'
import { ConfirmDialog } from '../../components/ui/ConfirmDialog'
import type { BugSeverity } from '../../types/api'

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

export default function BugDetail() {
  const { projectId, bugId } = useParams()
  const nav = useNavigate()
  const members = useMembers(projectId!).data?.items ?? []
  const deleteBug = useDeleteBug(projectId!)
  const [confirmDelete, setConfirmDelete] = useState(false)

  const { data: bug, isLoading } = useQuery({
    queryKey: ['bug', bugId],
    queryFn: () => fetchBug(bugId!),
  })

  if (isLoading) return <div className="text-sm text-ink-2">加载中…</div>
  if (!bug) return <div className="text-sm text-ink-2">Bug 不存在</div>

  const nameOf = (id: string | null) => members.find((m) => m.userId === id)?.name ?? '—'
  const sev = SEVERITIES.find((s) => s.value === bug.severity)

  return (
    <div className="mx-auto max-w-2xl">
      <button
        type="button"
        onClick={() => nav(`/p/${projectId}/bugs`)}
        className="text-sm text-primary"
      >
        ← 返回 Bug 列表
      </button>

      <div className="mt-4 rounded-card border border-line bg-surface p-6 shadow-card">
        <div className="flex items-start justify-between gap-3">
          <div className="min-w-0">
            <h1 className="text-[22px] font-semibold text-ink">{bug.title}</h1>
            <div className="mt-2 flex flex-wrap items-center gap-2 text-xs text-ink-3">
              <span style={{ color: sev?.color }}>{sev?.label}</span>
              <span>·</span>
              <span>{bug.version || '无版本'}</span>
              <span className={cn('rounded-tag px-2 py-0.5', BUG_STATUS[bug.status]?.className ?? 'bg-bg text-ink-3')}>
                {BUG_STATUS[bug.status]?.label ?? bug.status}
              </span>
            </div>
          </div>
          <button
            type="button"
            onClick={() => setConfirmDelete(true)}
            className="shrink-0 rounded-control border border-line px-3 py-2 text-sm text-critical"
          >
            删除
          </button>
        </div>

        <div className="mt-5">
          <div className="text-xs text-ink-3">描述 / 复现步骤</div>
          <div className="prose mt-2 rounded-control border border-line px-4 py-3 text-sm text-ink">
            <ReactMarkdown remarkPlugins={[remarkGfm]}>{bug.description || '暂无描述'}</ReactMarkdown>
          </div>
        </div>

        <div className="mt-4 flex gap-6 text-sm text-ink-2">
          <span>
            指派：<span className="text-ink">{nameOf(bug.assigneeId)}</span>
          </span>
          <span>
            提交：<span className="text-ink">{nameOf(bug.reporterId)}</span>
          </span>
        </div>
      </div>

      <ConfirmDialog
        open={confirmDelete}
        title="删除 Bug"
        description={`确定删除「${bug.title}」？`}
        confirmLabel="删除"
        onConfirm={() => {
          deleteBug.mutate(bug.id)
          setConfirmDelete(false)
          nav(`/p/${projectId}/bugs`)
        }}
        onCancel={() => setConfirmDelete(false)}
      />
    </div>
  )
}

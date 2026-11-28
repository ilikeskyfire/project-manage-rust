import { useEffect, useState } from 'react'
import { cn } from '../../lib/cn'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'
import { TASK_LABELS, TASK_PRIORITIES } from '../../lib/constants'
import { useCreateTask, useUpdateTask } from '../../hooks/useTasks'
import type { Task, TaskPriority, TaskStatus } from '../../types/api'

export interface TaskModalProps {
  open: boolean
  onClose: () => void
  projectId: string
  statuses: TaskStatus[]
  task?: Task | null
  initialStatusId?: string
}

const inputCls = 'w-full rounded-control border border-line bg-surface px-3 py-2 text-sm text-ink outline-none'

export function TaskModal({ open, onClose, projectId, statuses, task, initialStatusId }: TaskModalProps) {
  const [title, setTitle] = useState(task?.title ?? '')
  const [description, setDescription] = useState(task?.description ?? '')
  const [priority, setPriority] = useState<TaskPriority>(task?.priority ?? 'medium')
  const [statusId, setStatusId] = useState(task?.statusId ?? initialStatusId ?? statuses[0]?.id ?? '')
  const [dueDate, setDueDate] = useState(task?.dueDate ?? '')
  const [labels, setLabels] = useState<string[]>(task?.labels ?? [])
  const [descPreview, setDescPreview] = useState(false)
  const [error, setError] = useState('')

  const create = useCreateTask(projectId)
  const update = useUpdateTask(projectId)

  useEffect(() => {
    if (!open) return
    setTitle(task?.title ?? '')
    setDescription(task?.description ?? '')
    setPriority(task?.priority ?? 'medium')
    setStatusId(task?.statusId ?? initialStatusId ?? statuses[0]?.id ?? '')
    setDueDate(task?.dueDate ?? '')
    setLabels(task?.labels ?? [])
    setError('')
  }, [open, task, initialStatusId])

  if (!open) return null

  function toggleLabel(l: string): void {
    setLabels((v) => (v.includes(l) ? v.filter((x) => x !== l) : [...v, l]))
  }

  async function submit(): Promise<void> {
    if (!title.trim()) {
      setError('标题不能为空')
      return
    }
    const data = {
      title: title.trim(),
      description,
      priority,
      statusId,
      dueDate: dueDate || null,
      labels,
    }
    if (task) {
      await update.mutateAsync({ taskId: task.id, data })
    } else {
      await create.mutateAsync(data)
    }
    onClose()
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-ink/40 p-4" onClick={onClose}>
      <div
        className="w-full max-w-lg rounded-card bg-surface p-6 shadow-modal"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
      >
        <h2 className="text-lg font-semibold text-ink">{task ? '编辑任务' : '新建任务'}</h2>

        <div className="mt-4 space-y-4">
          <label className="block">
            <span className="text-xs text-ink-2">标题</span>
            <input className={cn('mt-1', inputCls)} value={title} onChange={(e) => setTitle(e.target.value)} autoFocus />
            {error && <span className="mt-1 block text-xs text-critical">{error}</span>}
          </label>

          <div className="block">
            <div className="flex items-center justify-between">
              <span className="text-xs text-ink-2">描述</span>
              <button type="button" onClick={() => setDescPreview((v) => !v)} className="text-xs text-primary">
                {descPreview ? '编辑' : '预览'}
              </button>
            </div>
            {descPreview ? (
              <div className="prose mt-1 min-h-20 rounded-control border border-line px-3 py-2 text-sm text-ink">
                <ReactMarkdown remarkPlugins={[remarkGfm]}>{description || '暂无描述'}</ReactMarkdown>
              </div>
            ) : (
              <textarea
                className={cn('mt-1 min-h-20', inputCls)}
                value={description}
                onChange={(e) => setDescription(e.target.value)}
              />
            )}
          </div>

          <div className="grid grid-cols-2 gap-3">
            <label className="block">
              <span className="text-xs text-ink-2">状态</span>
              <select className={cn('mt-1', inputCls)} value={statusId} onChange={(e) => setStatusId(e.target.value)}>
                {statuses.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.name}
                  </option>
                ))}
              </select>
            </label>

            <label className="block">
              <span className="text-xs text-ink-2">优先级</span>
              <select
                className={cn('mt-1', inputCls)}
                value={priority}
                onChange={(e) => setPriority(e.target.value as TaskPriority)}
              >
                {TASK_PRIORITIES.map((p) => (
                  <option key={p.value} value={p.value}>
                    {p.label}
                  </option>
                ))}
              </select>
            </label>
          </div>

          <label className="block">
            <span className="text-xs text-ink-2">截止日期</span>
            <input
              type="date"
              className={cn('mt-1', inputCls)}
              value={dueDate}
              onChange={(e) => setDueDate(e.target.value)}
            />
          </label>

          <div>
            <span className="text-xs text-ink-2">标签</span>
            <div className="mt-1 flex flex-wrap gap-2">
              {TASK_LABELS.map((l) => (
                <button
                  key={l}
                  type="button"
                  onClick={() => toggleLabel(l)}
                  className={cn(
                    'rounded-tag border border-line px-3 py-1 text-xs text-ink-2',
                    labels.includes(l) && 'border-primary bg-primary text-white',
                  )}
                >
                  {l}
                </button>
              ))}
            </div>
          </div>
        </div>

        <div className="mt-6 flex justify-end gap-2">
          <button
            type="button"
            onClick={onClose}
            className="rounded-control border border-line px-4 py-2 text-sm text-ink-2 hover:bg-bg"
          >
            取消
          </button>
          <button
            type="button"
            onClick={submit}
            disabled={create.isPending || update.isPending}
            className="rounded-control bg-primary px-4 py-2 text-sm text-white hover:bg-primary-hover disabled:opacity-60"
          >
            保存
          </button>
        </div>
      </div>
    </div>
  )
}

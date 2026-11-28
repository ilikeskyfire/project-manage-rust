import { useState } from 'react'
import { useParams } from 'react-router-dom'
import { cn } from '../../lib/cn'
import { TASK_LABELS } from '../../lib/constants'
import { useStatuses, useTasks, useUpdateTask } from '../../hooks/useTasks'
import { TaskCard } from '../../components/feature/TaskCard'
import { TaskModal } from '../../components/feature/TaskModal'
import type { Task, TaskStatus } from '../../types/api'

function Column({
  status,
  tasks,
  onDrop,
  onAdd,
  onEdit,
}: {
  status: TaskStatus
  tasks: Task[]
  onDrop: (taskId: string) => void
  onAdd: () => void
  onEdit: (task: Task) => void
}) {
  const [over, setOver] = useState(false)

  return (
    <div
      className="w-[280px] shrink-0 rounded-card border border-line bg-bg/60 p-3"
      onDragOver={(e) => {
        e.preventDefault()
        setOver(true)
      }}
      onDragLeave={() => setOver(false)}
      onDrop={(e) => {
        e.preventDefault()
        setOver(false)
        const taskId = e.dataTransfer.getData('text/plain')
        if (taskId) onDrop(taskId)
      }}
    >
      <div className="flex items-center gap-2 px-1">
        <span className="h-2 w-2 rounded-full" style={{ background: status.color }} />
        <span className="text-sm font-medium text-ink">{status.name}</span>
        <span className="text-xs text-ink-3">{tasks.length}</span>
      </div>

      <div className={cn('mt-2 space-y-2', over && 'rounded-control ring-2 ring-primary/40')}>
        {tasks.map((t) => (
          <div
            key={t.id}
            draggable
            onDragStart={(e) => e.dataTransfer.setData('text/plain', t.id)}
          >
            <TaskCard task={t} onEdit={onEdit} />
          </div>
        ))}
      </div>

      <button
        type="button"
        onClick={onAdd}
        className="mt-2 w-full rounded-control px-3 py-2 text-left text-sm text-ink-3 hover:bg-bg"
      >
        + 添加任务
      </button>
    </div>
  )
}

export default function Tasks() {
  const { projectId } = useParams()
  const statuses = useStatuses(projectId!).data?.items ?? []
  const tasks = useTasks(projectId!).data?.items ?? []
  const updateTask = useUpdateTask(projectId!)

  const [search, setSearch] = useState('')
  const [labels, setLabels] = useState<string[]>([])
  const [modalOpen, setModalOpen] = useState(false)
  const [editing, setEditing] = useState<Task | null>(null)
  const [initialStatusId, setInitialStatusId] = useState<string | undefined>()

  const filtered = tasks.filter((t) => {
    const matchSearch = !search.trim() || t.title.includes(search.trim())
    const matchLabels = labels.length === 0 || labels.some((l) => t.labels.includes(l))
    return matchSearch && matchLabels
  })

  function handleDrop(taskId: string, statusId: string): void {
    updateTask.mutate({ taskId, data: { statusId } })
  }

  function openCreate(statusId?: string): void {
    setEditing(null)
    setInitialStatusId(statusId)
    setModalOpen(true)
  }

  function openEdit(task: Task): void {
    setEditing(task)
    setModalOpen(true)
  }

  function closeModal(): void {
    setModalOpen(false)
    setEditing(null)
    setInitialStatusId(undefined)
  }

  const openCount = tasks.filter((t) => !statuses.find((s) => s.id === t.statusId)?.isDone).length

  return (
    <div>
      <div className="flex items-center justify-between">
        <h1 className="text-[26px] font-semibold text-ink">
          任务 <span className="text-sm font-normal text-ink-3">{openCount} 未完成</span>
        </h1>
        <button
          type="button"
          onClick={() => openCreate()}
          className="rounded-control bg-primary px-4 py-2 text-sm text-white hover:bg-primary-hover"
        >
          + 新任务
        </button>
      </div>

      <div className="mt-4 flex flex-wrap items-center gap-2">
        <input
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="搜索任务…"
          className="rounded-control border border-line bg-surface px-3 py-2 text-sm text-ink outline-none"
        />
        {TASK_LABELS.map((l) => (
          <button
            key={l}
            type="button"
            onClick={() => setLabels((v) => (v.includes(l) ? v.filter((x) => x !== l) : [...v, l]))}
            className={cn(
              'rounded-tag border border-line px-3 py-1 text-xs text-ink-2',
              labels.includes(l) && 'border-primary bg-primary text-white',
            )}
          >
            {l}
          </button>
        ))}
      </div>

      <div key={`${labels.join(',')}|${search}`} className="mt-4 flex gap-4 overflow-x-auto pb-4 animate-fade-in-up">
        {statuses.map((status) => (
          <Column
            key={status.id}
            status={status}
            tasks={filtered.filter((t) => t.statusId === status.id)}
            onDrop={(taskId) => handleDrop(taskId, status.id)}
            onAdd={() => openCreate(status.id)}
            onEdit={openEdit}
          />
        ))}
      </div>

      <TaskModal
        open={modalOpen}
        onClose={closeModal}
        projectId={projectId!}
        statuses={statuses}
        task={editing}
        initialStatusId={initialStatusId}
      />
    </div>
  )
}

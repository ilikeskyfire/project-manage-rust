import { useState } from 'react'
import { useParams } from 'react-router-dom'
import dayjs from 'dayjs'
import { cn } from '../../lib/cn'
import { hasPermission } from '../../lib/constants'
import { useMyRole } from '../../hooks/useMembers'
import {
  useCreateMilestone,
  useCreatePhase,
  useMilestones,
  usePhases,
  useUpdatePhase,
} from '../../hooks/useRoadmap'
import type { Phase } from '../../types/api'

const fmt = (d: string) => dayjs(d).format('M月D日')

function PhaseCard({
  phase,
  onToggle,
  onAddItem,
}: {
  phase: Phase
  onToggle: (itemId: string) => void
  onAddItem: (title: string) => void
}) {
  const [newItem, setNewItem] = useState('')
  const done = phase.items.filter((i) => i.done).length

  function addItem(): void {
    const t = newItem.trim()
    if (!t) return
    onAddItem(t)
    setNewItem('')
  }
  return (
    <div className="rounded-card border border-line bg-surface p-4 shadow-card">
      <div className="flex items-start justify-between gap-2">
        <div className="text-sm font-semibold text-ink">{phase.name}</div>
        <div className="shrink-0 text-xs text-ink-3">
          {fmt(phase.startDate)} – {fmt(phase.endDate)}
        </div>
      </div>
      {phase.goalQuestion && <div className="mt-1 text-sm text-ink-2">{phase.goalQuestion}</div>}
      <div className="mt-1 text-xs text-ink-3">
        {done}/{phase.items.length}
      </div>
      <div className="mt-3 space-y-1">
        {phase.items.map((item) => (
          <label key={item.id} className="flex cursor-pointer items-center gap-2 text-sm">
            <input
              type="checkbox"
              checked={item.done}
              onChange={() => onToggle(item.id)}
              className="h-4 w-4 accent-[var(--color-primary)]"
            />
            <span className={item.done ? 'text-ink-3 line-through' : 'text-ink'}>{item.title}</span>
          </label>
        ))}
      </div>
      <div className="mt-2 flex gap-2">
        <input
          value={newItem}
          onChange={(e) => setNewItem(e.target.value)}
          onKeyDown={(e) => e.key === 'Enter' && addItem()}
          placeholder="+ 添加功能或内容"
          className="min-w-0 flex-1 rounded-control border border-line px-2 py-1 text-sm"
        />
        <button type="button" onClick={addItem} className="rounded-control bg-primary px-2 py-1 text-sm text-white">
          添加
        </button>
      </div>
    </div>
  )
}

export default function Roadmap() {
  const { projectId } = useParams()
  const role = useMyRole(projectId!)
  const phases = usePhases(projectId!).data?.items ?? []
  const milestones = useMilestones(projectId!).data?.items ?? []
  const updatePhase = useUpdatePhase(projectId!)
  const createPhase = useCreatePhase(projectId!)
  const createMilestone = useCreateMilestone(projectId!)

  const [showPhaseForm, setShowPhaseForm] = useState(false)
  const [showMilestoneForm, setShowMilestoneForm] = useState(false)
  const [phaseName, setPhaseName] = useState('')
  const [phaseStart, setPhaseStart] = useState('')
  const [phaseEnd, setPhaseEnd] = useState('')
  const [msTitle, setMsTitle] = useState('')
  const [msPhaseIds, setMsPhaseIds] = useState<string[]>([])
  const [phaseError, setPhaseError] = useState('')
  const [msError, setMsError] = useState('')

  function toggleItem(phase: Phase, itemId: string): void {
    const items = phase.items.map((i) => (i.id === itemId ? { ...i, done: !i.done } : i))
    updatePhase.mutate({ phaseId: phase.id, data: { items: items.map((i) => ({ title: i.title, done: i.done })) } })
  }

  function addItem(phase: Phase, title: string): void {
    const items = [...phase.items.map((i) => ({ title: i.title, done: i.done })), { title, done: false }]
    updatePhase.mutate({ phaseId: phase.id, data: { items } })
  }

  async function submitPhase(): Promise<void> {
    if (!phaseName.trim()) { setPhaseError('请填写阶段名称'); return }
    if (!phaseStart || !phaseEnd) { setPhaseError('请选择开始和结束日期'); return }
    try {
      await createPhase.mutateAsync({ name: phaseName.trim(), startDate: phaseStart, endDate: phaseEnd })
      setPhaseName('')
      setPhaseStart('')
      setPhaseEnd('')
      setPhaseError('')
      setShowPhaseForm(false)
    } catch (e) {
      setPhaseError(e instanceof Error ? e.message : '阶段创建失败')
    }
  }

  function toggleMsPhase(id: string): void {
    setMsPhaseIds((v) => (v.includes(id) ? v.filter((x) => x !== id) : [...v, id]))
  }

  async function submitMilestone(): Promise<void> {
    if (!msTitle.trim()) { setMsError('请填写里程碑名称'); return }
    if (msPhaseIds.length === 0) { setMsError('请至少关联一个阶段'); return }
    try {
      await createMilestone.mutateAsync({ title: msTitle.trim(), phaseIds: msPhaseIds })
      setMsTitle('')
      setMsPhaseIds([])
      setMsError('')
      setShowMilestoneForm(false)
    } catch (e) {
      setMsError(e instanceof Error ? e.message : '里程碑创建失败')
    }
  }

  return (
    <div>
      <h1 className="text-[26px] font-semibold text-ink">路线图</h1>

      <div className="mt-6">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-ink">阶段</h2>
          {hasPermission(role, 'phase.manage') && (
            <button type="button" onClick={() => setShowPhaseForm((v) => !v)} className="text-sm text-primary">
              + 添加阶段
            </button>
          )}
        </div>

        {showPhaseForm && (
          <>
            <div className="mt-3 flex flex-wrap gap-2 rounded-card border border-line bg-surface p-3">
              <input value={phaseName} onChange={(e) => setPhaseName(e.target.value)} placeholder="阶段名称" className="rounded-control border border-line px-3 py-1.5 text-sm" />
              <input type="date" value={phaseStart} onChange={(e) => setPhaseStart(e.target.value)} className="rounded-control border border-line px-3 py-1.5 text-sm" />
              <input type="date" value={phaseEnd} onChange={(e) => setPhaseEnd(e.target.value)} className="rounded-control border border-line px-3 py-1.5 text-sm" />
              <button type="button" onClick={submitPhase} className="rounded-control bg-primary px-3 py-1.5 text-sm text-white">保存</button>
              <button type="button" onClick={() => { setShowPhaseForm(false); setPhaseName(''); setPhaseStart(''); setPhaseEnd(''); setPhaseError('') }} className="rounded-control border border-line px-3 py-1.5 text-sm text-ink-2 hover:bg-bg">取消</button>
            </div>
            {phaseError && <div className="mt-1 text-xs text-critical">{phaseError}</div>}
          </>
        )}

        <div className="mt-3 grid gap-4 md:grid-cols-2">
          {phases.map((p) => (
            <PhaseCard key={p.id} phase={p} onToggle={(id) => toggleItem(p, id)} onAddItem={(title) => addItem(p, title)} />
          ))}
        </div>
      </div>

      <div className="mt-8">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-ink">里程碑</h2>
          {hasPermission(role, 'milestone.manage') && (
            <button type="button" onClick={() => setShowMilestoneForm((v) => !v)} className="text-sm text-primary">
              + 添加里程碑
            </button>
          )}
        </div>

        {showMilestoneForm && (
          <>
            <div className="mt-3 rounded-card border border-line bg-surface p-3">
              <div className="flex flex-wrap gap-2">
                <input value={msTitle} onChange={(e) => setMsTitle(e.target.value)} placeholder="里程碑名称" className="rounded-control border border-line px-3 py-1.5 text-sm" />
                <button type="button" onClick={submitMilestone} className="rounded-control bg-primary px-3 py-1.5 text-sm text-white">保存</button>
                <button type="button" onClick={() => { setShowMilestoneForm(false); setMsTitle(''); setMsPhaseIds([]); setMsError('') }} className="rounded-control border border-line px-3 py-1.5 text-sm text-ink-2 hover:bg-bg">取消</button>
              </div>
              <div className="mt-2 flex flex-wrap gap-2">
                <span className="text-xs text-ink-3">关联阶段：</span>
                {phases.map((p) => (
                  <button
                    key={p.id}
                    type="button"
                    onClick={() => toggleMsPhase(p.id)}
                    className={cn(
                      'rounded-control border px-3 py-1 text-xs',
                      msPhaseIds.includes(p.id) ? 'border-primary bg-primary text-white' : 'border-line text-ink-2 hover:bg-bg',
                    )}
                  >
                    {p.name}
                  </button>
                ))}
              </div>
            </div>
            {msError && <div className="mt-1 text-xs text-critical">{msError}</div>}
          </>
        )}

        <div className="mt-3 grid gap-3 md:grid-cols-3">
          {milestones.map((m) => (
            <div key={m.id} className="rounded-card border border-line bg-surface p-4 shadow-card">
              <div className="text-sm font-medium text-ink">{m.title}</div>
              <div className="mt-1 text-xs text-ink-3">{fmt(m.date)}</div>
              {m.phaseIds.length > 0 && (
                <div className="mt-1 text-xs text-primary">
                  {m.phaseIds.map((pid) => phases.find((p) => p.id === pid)?.name).filter(Boolean).join('、')}
                </div>
              )}
              {m.totalCount != null && m.totalCount > 0 && (
                <div className="mt-2 text-xs text-ink-2">
                  {m.doneCount ?? 0}/{m.totalCount}
                </div>
              )}
            </div>
          ))}
        </div>
      </div>
    </div>
  )
}

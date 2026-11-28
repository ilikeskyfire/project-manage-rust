import { useState } from 'react'
import { useParams } from 'react-router-dom'
import { useOverview } from '../../hooks/useOverview'
import { ProgressRing } from '../../components/ui/ProgressRing'
import { EmptyState } from '../../components/ui/EmptyState'
import { MemberManager } from '../../components/feature/MemberManager'
import { useMyRole } from '../../hooks/useMembers'
import { hasPermission } from '../../lib/constants'
import { ratio } from '../../lib/progress'

function Stat({ label, value }: { label: string; value: number }) {
  return (
    <div>
      <div className="text-[28px] font-semibold text-primary">{value}</div>
      <div className="mt-1 text-xs text-ink-2">{label}</div>
    </div>
  )
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section>
      <h2 className="text-sm font-semibold text-ink">{title}</h2>
      <div className="mt-1">{children}</div>
    </section>
  )
}

function Row({ title, sub, color }: { title: string; sub?: string | null; color?: string }) {
  return (
    <div className="flex items-center gap-2 border-b border-line py-2.5 text-sm last:border-b-0">
      {color && <span className="h-2 w-2 shrink-0 rounded-full" style={{ background: color }} />}
      <span className="min-w-0 flex-1 truncate text-ink">{title}</span>
      {sub && <span className="shrink-0 text-xs text-ink-2">{sub}</span>}
    </div>
  )
}

const activityColor: Record<string, string> = {
  task: 'var(--color-doing)',
  bug: 'var(--color-critical)',
  doc: 'var(--color-minor)',
  devlog: 'var(--color-done)',
}

export default function Overview() {
  const { projectId } = useParams()
  const { data, isLoading } = useOverview(projectId!)
  const role = useMyRole(projectId!)
  const [memberOpen, setMemberOpen] = useState(false)

  if (isLoading) return <div className="text-sm text-ink-2">加载中…</div>
  if (!data) return <EmptyState title="项目不存在" description="该项目可能已被删除" />

  const { project, currentPhase, stats, runningTasks, pendingBugs, recentActivities, dueSoon, latestDevlog } = data
  const phasePercent = currentPhase
    ? Math.round((currentPhase.itemsDone / Math.max(currentPhase.itemsTotal, 1)) * 100)
    : 0

  return (
    <div>
      <div className="flex items-center justify-between">
        <h1 className="text-[26px] font-semibold text-ink">{project.name}</h1>
        {hasPermission(role, 'member.manage') && (
          <button type="button" onClick={() => setMemberOpen(true)} className="rounded-control border border-line px-3 py-2 text-sm text-ink-2 hover:bg-bg">
            成员管理
          </button>
        )}
      </div>

      {currentPhase && (
        <div className="mt-6 flex items-center gap-6 border-b border-line pb-6">
          <ProgressRing percent={phasePercent} />
          <div className="min-w-0">
            <div className="text-base font-semibold text-ink">{currentPhase.name}</div>
            <div className="mt-1 text-sm text-ink-2">{currentPhase.goalQuestion}</div>
            <div className="mt-2 text-xs text-ink-3">
              剩余 {currentPhase.daysLeft} 天 · 已完成 {ratio(currentPhase.itemsDone, currentPhase.itemsTotal)}
            </div>
          </div>
        </div>
      )}

      <div className="mt-6 grid grid-cols-2 gap-x-6 gap-y-5 border-b border-line pb-6 animate-fade-in-up lg:grid-cols-4" style={{ animationDelay: '0.1s' }}>
        <Stat label="未完成任务" value={stats.openTasks} />
        <Stat label="本周完成" value={stats.weekDone} />
        <Stat label="未解决 Bug" value={stats.openBugs} />
        <Stat label="本周工时" value={stats.weekHours} />
      </div>

      <div className="mt-6 grid grid-cols-1 gap-x-8 gap-y-6 animate-fade-in-up lg:grid-cols-2" style={{ animationDelay: '0.2s' }}>
        <Section title="正在运行">
          {runningTasks.length === 0
            ? <div className="py-2 text-sm text-ink-3">暂无进行中的任务</div>
            : runningTasks.map((t) => <Row key={t.id} title={t.title} sub={t.dueDate} />)}
        </Section>

        <Section title="待处理 Bug">
          {pendingBugs.length === 0
            ? <div className="py-2 text-sm text-ink-3">暂无待处理 Bug</div>
            : pendingBugs.map((b) => <Row key={b.id} title={b.title} sub={b.version} />)}
        </Section>

        <Section title="最新更新">
          {recentActivities.length === 0
            ? <div className="py-2 text-sm text-ink-3">暂无动态</div>
            : recentActivities.map((a) => (
                <Row key={a.id} title={a.title} color={activityColor[a.type] ?? 'var(--color-ink-3)'} />
              ))}
        </Section>

        <Section title="7 天内到期">
          {dueSoon.length === 0
            ? <div className="py-2 text-sm text-ink-3">未来 7 天无到期任务</div>
            : dueSoon.map((t) => <Row key={t.id} title={t.title} sub={t.dueDate} />)}
        </Section>
      </div>

      {latestDevlog && (
        <div className="mt-6 border-t border-line pt-4">
          <div className="text-sm font-semibold text-ink">最新开发日志</div>
          <div className="mt-1 text-sm text-ink">{latestDevlog.title}</div>
          <p className="mt-1 text-xs text-ink-2">{latestDevlog.excerpt}</p>
        </div>
      )}

      {memberOpen && <MemberManager projectId={projectId!} onClose={() => setMemberOpen(false)} />}
    </div>
  )
}

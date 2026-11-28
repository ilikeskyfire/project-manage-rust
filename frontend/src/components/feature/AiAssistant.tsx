import { useState } from 'react'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'
import { cn } from '../../lib/cn'
import { QUICK_PROMPTS, SYSTEM_PROMPT } from '../../lib/aiPrompt'
import { streamChat } from '../../api/ai'
import { useOverview } from '../../hooks/useOverview'
import { useTasks } from '../../hooks/useTasks'
import { useBugs } from '../../hooks/useBugs'
import { useMilestones } from '../../hooks/useRoadmap'
import { useVersions } from '../../hooks/useVersions'
import type { Bug, Milestone, Overview, Task, Version } from '../../types/api'
import dayjs from 'dayjs'

interface Msg {
  role: 'user' | 'ai'
  text: string
}

function buildContext(
  overview: Overview | undefined,
  tasks: Task[],
  bugs: Bug[],
  milestones: Milestone[],
  versions: Version[],
): string {
  const lines: string[] = []

  if (overview?.project) lines.push(`项目：${overview.project.name}`)
  if (overview?.currentPhase) {
    lines.push(
      `当前阶段：${overview.currentPhase.name}（剩余 ${overview.currentPhase.daysLeft} 天，清单 ${overview.currentPhase.itemsDone}/${overview.currentPhase.itemsTotal}）`,
    )
  }
  if (overview?.stats) {
    const s = overview.stats
    lines.push(`统计：未完成任务 ${s.openTasks} 个，本周完成 ${s.weekDone} 个，未解决 Bug ${s.openBugs} 个，本周工时 ${s.weekHours} 小时`)
  }

  if (tasks.length) {
    lines.push(`任务（${tasks.length} 个）：${tasks.map((t) => `${t.title}[${t.priority}]`).join('、')}`)
  }
  if (bugs.length) {
    lines.push(`Bug（${bugs.length} 个）：${bugs.map((b) => `${b.title}[${b.severity}/${b.status}]`).join('、')}`)
  }
  if (milestones.length) {
    lines.push(`里程碑：${milestones.map((m) => `${m.title}(${dayjs(m.date).format('M月D日')})`).join('、')}`)
  }
  if (versions.length) {
    lines.push(`版本：${versions.map((v) => `${v.name}(${v.status === 'released' ? '已发布' : '进行中'})`).join('、')}`)
  }

  return lines.join('\n')
}

export function AiAssistant({
  open,
  onClose,
  projectId,
}: {
  open: boolean
  onClose: () => void
  projectId?: string
}) {
  const [messages, setMessages] = useState<Msg[]>([])
  const [input, setInput] = useState('')
  const [manualReview, setManualReview] = useState(false)
  const [loading, setLoading] = useState(false)
  const [expanded, setExpanded] = useState(false)

  const pid = projectId ?? ''
  const overview = useOverview(pid).data
  const tasks = useTasks(pid).data?.items ?? []
  const bugs = useBugs(pid).data?.items ?? []
  const milestones = useMilestones(pid).data?.items ?? []
  const versions = useVersions(pid).data?.items ?? []

  if (!open) return null

  async function send(prompt: string): Promise<void> {
    const text = prompt.trim()
    if (!text || loading) return
    setInput('')
    setMessages((m) => [...m, { role: 'user', text }])
    setLoading(true)
    try {
      const history = messages.map((m) => ({
        role: m.role === 'user' ? ('user' as const) : ('assistant' as const),
        content: m.text,
      }))

      const context = pid ? buildContext(overview, tasks, bugs, milestones, versions) : ''
      const systemMessages = [
        { role: 'system' as const, content: SYSTEM_PROMPT },
        ...(context ? [{ role: 'system' as const, content: `以下是当前项目的真实数据，请严格基于这些数据作答，不要编造：\n${context}` }] : []),
      ]

      let acc = ''
      setMessages((m) => [...m, { role: 'ai', text: '' }])
      await streamChat([...systemMessages, ...history, { role: 'user', content: text }], (delta) => {
        acc += delta
        setMessages((m) => {
          const copy = [...m]
          copy[copy.length - 1] = { role: 'ai', text: acc }
          return copy
        })
      })
    } catch (e) {
      setMessages((m) => [...m, { role: 'ai', text: e instanceof Error ? e.message : 'AI 调用失败' }])
    } finally {
      setLoading(false)
    }
  }

  return (
    <div
      className={cn(
        'fixed bottom-0 top-0 z-40 flex flex-col border-l border-line bg-surface shadow-modal',
        expanded ? (projectId ? 'left-[260px] right-0' : 'left-0 right-0') : 'right-0 w-[340px]',
      )}
    >
      <div className="flex items-center justify-between border-b border-line px-4 py-3">
        <div>
          <div className="text-sm font-semibold text-ink">AI 助手</div>
          <div className="text-xs text-ink-3">{loading ? '思考中…' : 'DeepSeek · 联网'}</div>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => setExpanded((v) => !v)}
            className="rounded-control px-2 py-1 text-xs text-ink-2 hover:bg-bg"
          >
            {expanded ? '收起' : '展开'}
          </button>
          <button type="button" onClick={onClose} className="rounded-control px-2 py-1 text-ink-3 hover:bg-bg">
            ✕
          </button>
        </div>
      </div>

      <div className="flex-1 space-y-3 overflow-y-auto p-4">
        {messages.length === 0 && (
          <div className="text-xs text-ink-3">问我项目相关的问题，或点击下方快捷指令。</div>
        )}
        {messages.map((m, i) => {
          const isStreaming = loading && i === messages.length - 1 && m.role === 'ai'
          return (
            <div key={i} className={m.role === 'user' ? 'text-right' : 'text-left'}>
              {m.role === 'user' ? (
                <div className="inline-block max-w-[85%] whitespace-pre-wrap rounded-control bg-primary px-3 py-2 text-left text-sm text-white">
                  {m.text}
                </div>
              ) : (
                <div className="relative inline-block max-w-full">
                  <div className={cn('prose max-w-full rounded-control bg-bg px-3 py-2 text-sm text-ink', !isStreaming && 'pr-14')}>
                    <ReactMarkdown remarkPlugins={[remarkGfm]}>{m.text}</ReactMarkdown>
                  </div>
                  {!isStreaming && (
                    <button
                      type="button"
                      onClick={() => navigator.clipboard.writeText(m.text)}
                      title="复制 Markdown 源码"
                      className="absolute right-2 top-2 rounded-control border border-line bg-surface px-2 py-0.5 text-xs text-ink-2 hover:bg-bg"
                    >
                      复制
                    </button>
                  )}
                </div>
              )}
            </div>
          )
        })}
        {loading && <div className="text-xs text-ink-3">思考中…</div>}
      </div>

      <div className="border-t border-line p-3">
        <div className="flex flex-wrap gap-1.5">
          {QUICK_PROMPTS.map((p) => (
            <button key={p} type="button" onClick={() => send(p)} className="rounded-tag border border-line px-2 py-1 text-xs text-ink-2 hover:bg-bg">
              {p}
            </button>
          ))}
        </div>
        <div className="mt-3 flex gap-2">
          <input
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && send(input)}
            placeholder="输入问题…"
            className="min-w-0 flex-1 rounded-control border border-line px-3 py-2 text-sm"
          />
          <button type="button" onClick={() => send(input)} disabled={loading} className="rounded-control bg-primary px-3 py-2 text-sm text-white disabled:opacity-60">
            发送
          </button>
        </div>
        <label className="mt-3 flex items-center gap-2 text-xs text-ink-2">
          <input type="checkbox" checked={manualReview} onChange={(e) => setManualReview(e.target.checked)} />
          人工审核
        </label>
      </div>
    </div>
  )
}

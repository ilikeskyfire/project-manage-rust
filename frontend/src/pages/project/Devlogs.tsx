import { useEffect, useRef, useState } from 'react'
import { useParams } from 'react-router-dom'
import { cn } from '../../lib/cn'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'
import { useCreateDevlog, useDevlogs, useUpdateDevlog } from '../../hooks/useDevlogs'
import dayjs from 'dayjs'

export default function Devlogs() {
  const { projectId } = useParams()
  const logs = useDevlogs(projectId!).data?.items ?? []
  const createLog = useCreateDevlog(projectId!)
  const updateLog = useUpdateDevlog(projectId!)

  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [title, setTitle] = useState('')
  const [date, setDate] = useState(dayjs().format('YYYY-MM-DD'))
  const [link, setLink] = useState('')
  const [content, setContent] = useState('')
  const [saving, setSaving] = useState(false)
  const [preview, setPreview] = useState(true)
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null)

  const selected = logs.find((l) => l.id === selectedId) ?? null

  useEffect(() => {
    if (selected) {
      setTitle(selected.title)
      setDate(dayjs(selected.date).format('YYYY-MM-DD'))
      setLink(selected.link)
      setContent(selected.content)
    }
  }, [selectedId])

  useEffect(() => {
    if (!selectedId) return
    setSaving(true)
    if (timer.current) clearTimeout(timer.current)
    timer.current = setTimeout(async () => {
      await updateLog.mutateAsync({ devlogId: selectedId, data: { title, date, link, content } })
      setSaving(false)
    }, 800)
    return () => {
      if (timer.current) clearTimeout(timer.current)
    }
  }, [title, date, link, content, selectedId])

  async function handleCreate(): Promise<void> {
    const log = await createLog.mutateAsync({ title: '新开发日志', date: dayjs().format('YYYY-MM-DD') })
    setSelectedId(log.id)
    setPreview(false)
  }

  return (
    <div className="flex h-full gap-4">
      <div className="w-60 shrink-0 rounded-card border border-line bg-surface p-3">
        <div className="flex items-center justify-between">
          <span className="text-sm font-semibold text-ink">开发日志</span>
          <button type="button" onClick={handleCreate} className="text-sm text-primary">
            + 新建
          </button>
        </div>
        <div className="mt-2 space-y-1">
          {logs.map((l) => (
            <button
              key={l.id}
              type="button"
              onClick={() => {
                setSelectedId(l.id)
                setPreview(true)
              }}
              className={cn(
                'block w-full rounded-control px-2 py-1.5 text-left text-sm',
                l.id === selectedId ? 'bg-primary-soft text-primary' : 'text-ink-2 hover:bg-bg',
              )}
            >
              <div className="truncate">{l.title}</div>
              <div className="text-xs text-ink-3">{dayjs(l.date).format('M月D日')}</div>
            </button>
          ))}
        </div>
      </div>

      <div className="flex min-w-0 flex-1 flex-col rounded-card border border-line bg-surface">
        {selected ? (
          <>
            <div className="flex items-center gap-2 border-b border-line p-3">
              <input value={title} onChange={(e) => setTitle(e.target.value)} className="min-w-0 flex-1 border-none bg-transparent text-base font-semibold text-ink outline-none" />
              <span className="text-xs text-ink-3">{saving ? '保存中…' : '已保存'}</span>
              <button type="button" onClick={() => setPreview((v) => !v)} className="rounded-control border border-line px-2 py-1 text-xs text-ink-2">
                {preview ? '编辑' : '预览'}
              </button>
            </div>
            <div className="flex gap-2 border-b border-line px-3 py-2">
              <input type="date" value={date} onChange={(e) => setDate(e.target.value)} className="rounded-control border border-line px-2 py-1 text-sm" />
              <input value={link} onChange={(e) => setLink(e.target.value)} placeholder="演示/验收链接" className="min-w-0 flex-1 rounded-control border border-line px-2 py-1 text-sm" />
            </div>
            {preview ? (
              <div className="prose flex-1 overflow-auto p-4 text-sm text-ink">
                <ReactMarkdown remarkPlugins={[remarkGfm]}>{content}</ReactMarkdown>
              </div>
            ) : (
              <textarea
                value={content}
                onChange={(e) => setContent(e.target.value)}
                className="flex-1 resize-none border-none bg-transparent p-4 text-sm text-ink outline-none"
                placeholder="写 Markdown 正文…"
              />
            )}
          </>
        ) : (
          <div className="flex flex-1 items-center justify-center text-sm text-ink-3">选择或新建一篇开发日志</div>
        )}
      </div>
    </div>
  )
}

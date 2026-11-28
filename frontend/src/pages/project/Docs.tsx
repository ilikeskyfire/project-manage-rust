import { useEffect, useRef, useState } from 'react'
import { useParams } from 'react-router-dom'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'
import { cn } from '../../lib/cn'
import { useCreateDoc, useDocs, useUpdateDoc } from '../../hooks/useDocs'

export default function Docs() {
  const { projectId } = useParams()
  const docs = useDocs(projectId!).data?.items ?? []
  const createDoc = useCreateDoc(projectId!)
  const updateDoc = useUpdateDoc(projectId!)

  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [title, setTitle] = useState('')
  const [content, setContent] = useState('')
  const [preview, setPreview] = useState(true)
  const [saving, setSaving] = useState(false)
  const [search, setSearch] = useState('')
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null)

  const selected = docs.find((d) => d.id === selectedId) ?? null
  const filtered = docs.filter((d) => !search.trim() || d.title.includes(search.trim()))

  useEffect(() => {
    if (selected) {
      setTitle(selected.title)
      setContent(selected.content)
    }
  }, [selectedId])

  useEffect(() => {
    if (!selectedId) return
    setSaving(true)
    if (timer.current) clearTimeout(timer.current)
    timer.current = setTimeout(async () => {
      await updateDoc.mutateAsync({ docId: selectedId, data: { title, content } })
      setSaving(false)
    }, 800)
    return () => {
      if (timer.current) clearTimeout(timer.current)
    }
  }, [title, content, selectedId])

  async function handleCreate(): Promise<void> {
    const doc = await createDoc.mutateAsync({ title: '未命名文档' })
    setSelectedId(doc.id)
    setPreview(false)
  }

  return (
    <div className="flex h-full gap-4">
      <div className="w-60 shrink-0 rounded-card border border-line bg-surface p-3">
        <div className="flex items-center justify-between">
          <span className="text-sm font-semibold text-ink">文档</span>
          <button type="button" onClick={handleCreate} className="text-sm text-primary">
            + 新建
          </button>
        </div>
        <input
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="搜索…"
          className="mt-2 w-full rounded-control border border-line px-2 py-1.5 text-sm"
        />
        <div className="mt-2 space-y-1">
          {filtered.map((d) => (
            <button
              key={d.id}
              type="button"
              onClick={() => {
                setSelectedId(d.id)
                setPreview(true)
              }}
              className={cn(
                'block w-full truncate rounded-control px-2 py-1.5 text-left text-sm',
                d.id === selectedId ? 'bg-primary-soft text-primary' : 'text-ink-2 hover:bg-bg',
              )}
            >
              {d.title}
            </button>
          ))}
        </div>
      </div>

      <div className="flex min-w-0 flex-1 flex-col rounded-card border border-line bg-surface">
        {selected ? (
          <>
            <div className="flex items-center gap-2 border-b border-line p-3">
              <input
                value={title}
                onChange={(e) => setTitle(e.target.value)}
                className="min-w-0 flex-1 border-none bg-transparent text-base font-semibold text-ink outline-none"
              />
              <span className="text-xs text-ink-3">{saving ? '保存中…' : '已保存'}</span>
              <button type="button" onClick={() => setPreview((v) => !v)} className="rounded-control border border-line px-2 py-1 text-xs text-ink-2">
                {preview ? '编辑' : '预览'}
              </button>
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
                placeholder="开始写 Markdown…"
              />
            )}
          </>
        ) : (
          <div className="flex flex-1 items-center justify-center text-sm text-ink-3">选择或新建一篇文档</div>
        )}
      </div>
    </div>
  )
}

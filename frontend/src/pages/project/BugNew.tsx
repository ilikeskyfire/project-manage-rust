import { useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'
import { useCreateBug } from '../../hooks/useBugs'
import { useVersions } from '../../hooks/useVersions'
import { useMembers } from '../../hooks/useMembers'
import { uploadImage } from '../../api/upload'
import type { BugSeverity } from '../../types/api'

const SEVERITIES: { value: BugSeverity; label: string }[] = [
  { value: 'critical', label: '致命' },
  { value: 'major', label: '严重' },
  { value: 'normal', label: '一般' },
  { value: 'minor', label: '轻微' },
]

export default function BugNew() {
  const { projectId } = useParams()
  const nav = useNavigate()
  const createBug = useCreateBug(projectId!)
  const versions = useVersions(projectId!).data?.items ?? []
  const members = useMembers(projectId!).data?.items ?? []
  const developers = members.filter((m) => m.role === 'developer')

  const [title, setTitle] = useState('')
  const [description, setDescription] = useState('')
  const [version, setVersion] = useState('')
  const [severity, setSeverity] = useState<BugSeverity>('normal')
  const [assigneeId, setAssigneeId] = useState('')
  const [preview, setPreview] = useState(false)
  const [error, setError] = useState('')
  const [uploading, setUploading] = useState(false)

  async function handlePaste(e: React.ClipboardEvent<HTMLTextAreaElement>): Promise<void> {
    const items = e.clipboardData?.items
    if (!items) return
    for (const item of items) {
      if (item.type.startsWith('image/')) {
        const file = item.getAsFile()
        if (!file) continue
        e.preventDefault()
        setUploading(true)
        try {
          const { url } = await uploadImage(file)
          setDescription((d) => `${d}\n![image](${url})\n`)
        } catch {
          setError('图片上传失败')
        } finally {
          setUploading(false)
        }
      }
    }
  }

  async function submit(): Promise<void> {
    if (!title.trim()) {
      setError('标题不能为空')
      return
    }
    try {
      await createBug.mutateAsync({
        title: title.trim(),
        description,
        version,
        severity,
        assigneeId: assigneeId || null,
      })
      nav(`/p/${projectId}/bugs`)
    } catch (e) {
      setError(e instanceof Error ? e.message : '提交失败')
    }
  }

  return (
    <div className="mx-auto max-w-2xl">
      <h1 className="text-[26px] font-semibold text-ink">记录 Bug</h1>

      <div className="mt-6 space-y-4 rounded-card border border-line bg-surface p-6 shadow-card">
        <div>
          <label className="text-xs text-ink-3">标题</label>
          <input
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="简要描述问题"
            className="mt-1 w-full rounded-control border border-line px-3 py-2 text-sm"
          />
        </div>

        <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
          <div>
            <label className="text-xs text-ink-3">版本</label>
            <select value={version} onChange={(e) => setVersion(e.target.value)} className="mt-1 w-full rounded-control border border-line px-3 py-2 text-sm">
              <option value="">选择版本</option>
              {versions.map((v) => (
                <option key={v.id} value={v.name}>
                  {v.name}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label className="text-xs text-ink-3">严重程度</label>
            <select value={severity} onChange={(e) => setSeverity(e.target.value as BugSeverity)} className="mt-1 w-full rounded-control border border-line px-3 py-2 text-sm">
              {SEVERITIES.map((s) => (
                <option key={s.value} value={s.value}>
                  {s.label}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label className="text-xs text-ink-3">指派开发</label>
            <select value={assigneeId} onChange={(e) => setAssigneeId(e.target.value)} className="mt-1 w-full rounded-control border border-line px-3 py-2 text-sm">
              <option value="">自动指派</option>
              {developers.map((m) => (
                <option key={m.id} value={m.userId}>
                  {m.name}
                </option>
              ))}
            </select>
          </div>
        </div>

        <div>
          <div className="flex items-center justify-between">
            <label className="text-xs text-ink-3">描述 / 复现步骤（支持粘贴图片）</label>
            <button type="button" onClick={() => setPreview((v) => !v)} className="text-xs text-primary">
              {preview ? '编辑' : '预览'}
            </button>
          </div>
          {preview ? (
            <div className="prose mt-1 min-h-40 rounded-control border border-line px-3 py-2 text-sm text-ink">
              <ReactMarkdown remarkPlugins={[remarkGfm]}>{description || '暂无描述'}</ReactMarkdown>
            </div>
          ) : (
            <textarea
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              onPaste={handlePaste}
              placeholder="复现步骤、预期/实际结果… 可直接粘贴截图"
              className="mt-1 min-h-40 w-full rounded-control border border-line px-3 py-2 text-sm"
            />
          )}
          {uploading && <div className="mt-1 text-xs text-primary">图片上传中…</div>}
        </div>

        {error && <div className="text-xs text-critical">{error}</div>}

        <div className="flex justify-end gap-2">
          <button type="button" onClick={() => nav(`/p/${projectId}/bugs`)} className="rounded-control border border-line px-4 py-2 text-sm text-ink-2">
            取消
          </button>
          <button type="button" onClick={submit} className="rounded-control bg-primary px-4 py-2 text-sm text-white">
            提交
          </button>
        </div>
      </div>
    </div>
  )
}

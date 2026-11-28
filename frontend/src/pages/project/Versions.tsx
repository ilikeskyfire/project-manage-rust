import { useState } from 'react'
import { useParams } from 'react-router-dom'
import dayjs from 'dayjs'
import { cn } from '../../lib/cn'
import { useCreateVersion, useDeleteVersion, useUpdateVersion, useVersions } from '../../hooks/useVersions'
import { useMyRole } from '../../hooks/useMembers'
import { hasPermission } from '../../lib/constants'
import { ConfirmDialog } from '../../components/ui/ConfirmDialog'
import type { Version, VersionStatus } from '../../types/api'

export default function Versions() {
  const { projectId } = useParams()
  const role = useMyRole(projectId!)
  const versions = useVersions(projectId!).data?.items ?? []
  const createVersion = useCreateVersion(projectId!)
  const updateVersion = useUpdateVersion(projectId!)
  const deleteVersion = useDeleteVersion(projectId!)

  const [confirmDelete, setConfirmDelete] = useState<Version | null>(null)
  const [showForm, setShowForm] = useState(false)
  const [name, setName] = useState('')
  const [releaseDate, setReleaseDate] = useState('')
  const [status, setStatus] = useState<VersionStatus>('active')
  const [error, setError] = useState('')

  async function submit(): Promise<void> {
    if (!name.trim()) { setError('请填写版本名'); return }
    try {
      await createVersion.mutateAsync({ name: name.trim(), releaseDate: releaseDate || null, status })
      setName('')
      setReleaseDate('')
      setStatus('active')
      setError('')
      setShowForm(false)
    } catch (e) {
      setError(e instanceof Error ? e.message : '创建失败')
    }
  }

  async function toggleStatus(v: Version): Promise<void> {
    await updateVersion.mutateAsync({ versionId: v.id, data: { status: v.status === 'active' ? 'released' : 'active' } })
  }

  return (
    <div>
      <div className="flex items-center justify-between">
        <h1 className="text-[26px] font-semibold text-ink">版本</h1>
        {hasPermission(role, 'version.manage') && (
          <button
            type="button"
            onClick={() => setShowForm((v) => !v)}
            className="rounded-control bg-primary px-4 py-2 text-sm text-white hover:bg-primary-hover"
          >
            + 新增版本
          </button>
        )}
      </div>

      {showForm && (
        <div className="mt-4 rounded-card border border-line bg-surface p-4 shadow-card">
          <div className="flex flex-wrap gap-2">
            <input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="版本名，如 v0.3.0"
              className="rounded-control border border-line px-3 py-2 text-sm"
            />
            <input
              type="date"
              value={releaseDate}
              onChange={(e) => setReleaseDate(e.target.value)}
              className="rounded-control border border-line px-3 py-2 text-sm"
            />
            <select value={status} onChange={(e) => setStatus(e.target.value as VersionStatus)} className="rounded-control border border-line px-3 py-2 text-sm">
              <option value="active">进行中</option>
              <option value="released">已发布</option>
            </select>
            <button type="button" onClick={submit} className="rounded-control bg-primary px-4 py-2 text-sm text-white">
              保存
            </button>
            <button
              type="button"
              onClick={() => { setShowForm(false); setName(''); setReleaseDate(''); setStatus('active'); setError('') }}
              className="rounded-control border border-line px-4 py-2 text-sm text-ink-2 hover:bg-bg"
            >
              取消
            </button>
          </div>
          {error && <div className="mt-2 text-xs text-critical">{error}</div>}
        </div>
      )}

      <div className="mt-4 space-y-2">
        {versions.length === 0 ? (
          <div className="py-12 text-center text-sm text-ink-3">暂无版本</div>
        ) : (
          versions.map((v) => (
            <div key={v.id} className="flex items-center gap-3 rounded-card border border-line bg-surface p-4 shadow-card">
              <div className="min-w-0 flex-1">
                <div className="text-sm font-medium text-ink">{v.name}</div>
                <div className="mt-0.5 text-xs text-ink-3">{v.releaseDate ? dayjs(v.releaseDate).format('YYYY年M月D日') : '未设置发布日期'}</div>
              </div>
              <span className={cn('rounded-tag px-2 py-0.5 text-xs', v.status === 'released' ? 'bg-done/20 text-done' : 'bg-doing/20 text-doing')}>
                {v.status === 'released' ? '已发布' : '进行中'}
              </span>
              {hasPermission(role, 'version.manage') && (
                <button type="button" onClick={() => toggleStatus(v)} className="text-xs text-primary">
                  {v.status === 'released' ? '标记进行中' : '标记已发布'}
                </button>
              )}
              {hasPermission(role, 'version.manage') && (
                <button type="button" onClick={() => setConfirmDelete(v)} className="text-xs text-ink-3 hover:text-critical">
                  删除
                </button>
              )}
            </div>
          ))
        )}
      </div>

      <ConfirmDialog
        open={!!confirmDelete}
        title="删除版本"
        description={confirmDelete ? `确定删除「${confirmDelete.name}」？` : ''}
        confirmLabel="删除"
        onConfirm={() => {
          if (confirmDelete) deleteVersion.mutate(confirmDelete.id)
          setConfirmDelete(null)
        }}
        onCancel={() => setConfirmDelete(null)}
      />
    </div>
  )
}

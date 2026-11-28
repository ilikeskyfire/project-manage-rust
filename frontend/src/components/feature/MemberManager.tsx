import { useState } from 'react'
import { useAddMember, useMembers, useRemoveMember, useUpdateMember } from '../../hooks/useMembers'
import { useUsers } from '../../hooks/useMe'
import { ConfirmDialog } from '../ui/ConfirmDialog'

const ROLES = [
  { value: 'admin', label: '管理员' },
  { value: 'developer', label: '开发' },
  { value: 'tester', label: '测试' },
  { value: 'product', label: '产品' },
]

export function MemberManager({ projectId, onClose }: { projectId: string; onClose: () => void }) {
  const members = useMembers(projectId).data?.items ?? []
  const users = useUsers().data?.items ?? []
  const addMember = useAddMember(projectId)
  const updateMember = useUpdateMember(projectId)
  const removeMember = useRemoveMember(projectId)
  const [userId, setUserId] = useState('')
  const [role, setRole] = useState('developer')
  const [confirmRemove, setConfirmRemove] = useState<string | null>(null)

  const existingIds = new Set(members.map((m) => m.userId))
  const candidates = users.filter((u) => !existingIds.has(u.id))

  function handleAdd(): void {
    if (!userId) return
    addMember.mutate({ userId, role })
    setUserId('')
  }

  return (
    <>
      <div className="fixed inset-0 z-50 flex items-center justify-center bg-ink/40 p-4" onClick={onClose}>
      <div className="w-full max-w-lg animate-pop-in rounded-card bg-surface p-6 shadow-modal" onClick={(e) => e.stopPropagation()}>
        <div className="flex items-center justify-between">
          <h2 className="text-lg font-semibold text-ink">成员管理</h2>
          <button type="button" onClick={onClose} className="text-sm text-ink-3 hover:text-ink">
            关闭
          </button>
        </div>

        <div className="mt-4 flex gap-2">
          <select
            value={userId}
            onChange={(e) => setUserId(e.target.value)}
            className="min-w-0 flex-1 rounded-control border border-line px-3 py-2 text-sm"
          >
            <option value="">选择用户添加</option>
            {candidates.map((u) => (
              <option key={u.id} value={u.id}>
                {u.name}（{u.jobTitle}）
              </option>
            ))}
          </select>
          <select value={role} onChange={(e) => setRole(e.target.value)} className="rounded-control border border-line px-2 py-2 text-sm">
            {ROLES.map((r) => (
              <option key={r.value} value={r.value}>
                {r.label}
              </option>
            ))}
          </select>
          <button type="button" onClick={handleAdd} disabled={!userId} className="rounded-control bg-primary px-3 py-2 text-sm text-white disabled:opacity-40">
            添加
          </button>
        </div>

        <div className="mt-4 space-y-2">
          {members.map((m) => (
            <div key={m.id} className="flex items-center gap-3 rounded-control border border-line px-3 py-2">
              <span
                className="flex h-7 w-7 items-center justify-center rounded-full text-xs text-white"
                style={{ background: m.avatarColor }}
              >
                {m.name.slice(0, 1)}
              </span>
              <span className="text-sm text-ink">{m.name}</span>
              <span className="text-xs text-ink-3">{m.jobTitle}</span>
              <div className="flex-1" />
              <select
                value={m.role}
                onChange={(e) => updateMember.mutate({ memberId: m.id, data: { role: e.target.value } })}
                className="rounded-control border border-line px-2 py-1 text-xs"
              >
                {ROLES.map((r) => (
                  <option key={r.value} value={r.value}>
                    {r.label}
                  </option>
                ))}
              </select>
              <button
                type="button"
                onClick={() => setConfirmRemove(m.id)}
                className="text-xs text-ink-3 hover:text-critical"
              >
                移除
              </button>
            </div>
          ))}
        </div>
      </div>
    </div>

      <ConfirmDialog
        open={!!confirmRemove}
        title="移除成员"
        description="确定将该成员移出项目？"
        confirmLabel="移除"
        onConfirm={() => {
          if (confirmRemove) removeMember.mutate(confirmRemove)
          setConfirmRemove(null)
        }}
        onCancel={() => setConfirmRemove(null)}
      />
    </>
  )
}

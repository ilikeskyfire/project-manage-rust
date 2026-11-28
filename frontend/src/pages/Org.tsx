import { useState } from 'react'
import { Link } from 'react-router-dom'
import {
  useCreatePosition,
  useDeletePosition,
  useMyOrganization,
  useOrgMembers,
  usePositions,
  useRemoveOrgMember,
  useUpdateOrgMember,
} from '../hooks/useOrg'

export default function Org() {
  const { data: myOrg } = useMyOrganization()
  const orgId = myOrg?.organization.id
  const ownerId = myOrg?.organization.ownerId
  const positions = usePositions(orgId).data?.items ?? []
  const members = useOrgMembers(orgId).data?.items ?? []
  const createPosition = useCreatePosition(orgId ?? '')
  const deletePosition = useDeletePosition(orgId ?? '')
  const updateMember = useUpdateOrgMember(orgId ?? '')
  const removeMember = useRemoveOrgMember(orgId ?? '')
  const [newPosition, setNewPosition] = useState('')

  if (!myOrg) {
    return <div className="flex h-full items-center justify-center text-ink-2">加载中…</div>
  }

  const org = myOrg.organization
  const myPosition = myOrg.position

  function handleAddPosition(): void {
    const name = newPosition.trim()
    if (!name) return
    createPosition.mutate(name)
    setNewPosition('')
  }

  function handleDeletePosition(positionId: string): void {
    if (window.confirm('确定删除该岗位？')) {
      deletePosition.mutate(positionId)
    }
  }

  function handleChangePosition(memberId: string, positionId: string): void {
    updateMember.mutate({ memberId, positionId })
  }

  function handleRemoveMember(memberId: string): void {
    if (window.confirm('确定将该成员移出组织？')) {
      removeMember.mutate(memberId)
    }
  }

  return (
    <div className="min-h-full">
      <header className="flex h-16 shrink-0 items-center border-b border-line bg-surface px-8">
        <div className="flex items-center gap-2 text-sm">
          <Link to="/" className="text-ink-2 hover:text-ink">
            ← 工作台
          </Link>
          <span className="text-ink-3">/</span>
          <span className="font-medium text-ink">组织设置</span>
        </div>
      </header>

      <main className="mx-auto max-w-[960px] px-8 py-8">
        <div className="mb-8">
          <h1 className="text-[26px] font-semibold text-ink">{org.name}</h1>
          <div className="mt-1 text-sm text-ink-2">我的岗位：{myPosition.name}</div>
        </div>

        <div className="grid grid-cols-1 gap-8 lg:grid-cols-2">
          <section>
            <h2 className="text-lg font-semibold text-ink">岗位管理</h2>
            <p className="mt-1 text-xs text-ink-3">组织内的固定岗位，成员绑定岗位后进行协作</p>
            <div className="mt-4 flex gap-2">
              <input
                value={newPosition}
                onChange={(e) => setNewPosition(e.target.value)}
                placeholder="新增岗位名称"
                className="min-w-0 flex-1 rounded-control border border-line px-3 py-2 text-sm"
              />
              <button
                type="button"
                onClick={handleAddPosition}
                className="rounded-control bg-primary px-3 py-2 text-sm text-white hover:bg-primary-hover"
              >
                添加
              </button>
            </div>
            <ul className="mt-4 space-y-2">
              {positions.map((p) => (
                <li key={p.id} className="flex items-center gap-3 rounded-control border border-line px-3 py-2">
                  <span className="text-sm text-ink">{p.name}</span>
                  <div className="flex-1" />
                  <button
                    type="button"
                    onClick={() => handleDeletePosition(p.id)}
                    className="text-xs text-ink-3 hover:text-critical"
                  >
                    删除
                  </button>
                </li>
              ))}
            </ul>
          </section>

          <section>
            <h2 className="text-lg font-semibold text-ink">成员管理</h2>
            <p className="mt-1 text-xs text-ink-3">组织成员及其岗位</p>
            <ul className="mt-4 space-y-2">
              {members.map((m) => {
                const isOwner = m.userId === ownerId
                return (
                  <li key={m.id} className="flex items-center gap-3 rounded-control border border-line px-3 py-2">
                    <span
                      className="flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-xs text-white"
                      style={{ background: m.avatarColor }}
                    >
                      {m.name.slice(0, 1)}
                    </span>
                    <div className="min-w-0">
                      <div className="truncate text-sm text-ink">
                        {m.name}
                        {isOwner && <span className="ml-1 text-xs text-ink-3">（创建者）</span>}
                      </div>
                      <div className="truncate text-xs text-ink-3">{m.email}</div>
                    </div>
                    <div className="flex-1" />
                    <select
                      value={m.positionId}
                      disabled={isOwner}
                      onChange={(e) => handleChangePosition(m.id, e.target.value)}
                      className="rounded-control border border-line px-2 py-1 text-xs disabled:opacity-50"
                    >
                      {positions.map((p) => (
                        <option key={p.id} value={p.id}>
                          {p.name}
                        </option>
                      ))}
                    </select>
                    {!isOwner && (
                      <button
                        type="button"
                        onClick={() => handleRemoveMember(m.id)}
                        className="text-xs text-ink-3 hover:text-critical"
                      >
                        移除
                      </button>
                    )}
                  </li>
                )
              })}
            </ul>
          </section>
        </div>
      </main>
    </div>
  )
}

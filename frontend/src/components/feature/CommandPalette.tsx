import { useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { useQuery } from '@tanstack/react-query'
import { useProjects } from '../../hooks/useProjects'
import { searchProject } from '../../api/search'

export function CommandPalette({ open, onClose, projectId }: { open: boolean; onClose: () => void; projectId?: string }) {
  const [q, setQ] = useState('')
  const nav = useNavigate()
  const projects = useProjects().data?.items ?? []
  const { data: searchData } = useQuery({
    queryKey: ['search', projectId, q],
    queryFn: () => searchProject(projectId!, q),
    enabled: !!projectId && q.trim().length > 0,
  })

  if (!open) return null

  const projectFiltered = projects.filter((p) => !q.trim() || p.name.includes(q.trim())).slice(0, 8)
  const groups = searchData?.groups ?? []

  return (
    <div className="fixed inset-0 z-50 bg-ink/30" onClick={onClose}>
      <div className="mx-auto mt-24 w-full max-w-lg rounded-card bg-surface p-3 shadow-modal" onClick={(e) => e.stopPropagation()}>
        <input
          autoFocus
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder={projectId ? '搜索任务 / 文档 / Bug / 日志…' : '搜索项目…'}
          className="w-full rounded-control border border-line px-3 py-2 text-sm outline-none"
        />
        <div className="mt-2 max-h-72 space-y-1 overflow-y-auto">
          {projectId ? (
            groups.length === 0 ? (
              q.trim() ? (
                <div className="px-2 py-3 text-sm text-ink-3">没有匹配结果</div>
              ) : (
                <div className="px-2 py-3 text-sm text-ink-3">输入关键词搜索项目内容</div>
              )
            ) : (
              groups.map((g) => (
                <div key={g.type}>
                  <div className="px-2 pt-2 text-xs text-ink-3">{g.label}</div>
                  {g.items.map((it) => (
                    <button
                      key={it.id}
                      type="button"
                      onClick={() => {
                        nav(`/p/${projectId}/${g.path}`)
                        onClose()
                      }}
                      className="block w-full rounded-control px-2 py-1.5 text-left text-sm text-ink hover:bg-bg"
                    >
                      {it.title}
                    </button>
                  ))}
                </div>
              ))
            )
          ) : (
            <>
              {projectFiltered.length === 0 ? (
                <div className="px-2 py-3 text-sm text-ink-3">没有匹配的项目</div>
              ) : (
                projectFiltered.map((p) => (
                  <button
                    key={p.id}
                    type="button"
                    onClick={() => {
                      nav(`/p/${p.id}/overview`)
                      onClose()
                    }}
                    className="block w-full rounded-control px-2 py-2 text-left text-sm text-ink hover:bg-bg"
                  >
                    {p.name}
                  </button>
                ))
              )}
            </>
          )}
        </div>
      </div>
    </div>
  )
}

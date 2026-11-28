import { useRef, useState } from 'react'
import type { ChangeEvent } from 'react'
import { useNavigate } from 'react-router-dom'
import { useMe } from '../hooks/useMe'
import { useImportProject, useProjects } from '../hooks/useProjects'
import { TopBar } from '../components/layout/TopBar'
import { ProjectCard } from '../components/feature/ProjectCard'
import { ProjectModal } from '../components/feature/ProjectModal'
import { EmptyState } from '../components/ui/EmptyState'

const HTTP_MCP_CONFIG = `{
  "mcpServers": {
    "devhub": {
      "url": "http://localhost:20000/mcp",
      "headers": { "x-user-id": "usr_1" }
    }
  }
}`

const STDIO_MCP_CONFIG = `{
  "mcpServers": {
    "devhub": {
      "command": "devhub-rust",
      "args": ["mcp"],
      "env": { "MCP_USER_ID": "usr_1" }
    }
  }
}`

function ConfigBlock({ title, code }: { title: string; code: string }) {
  const [copied, setCopied] = useState(false)

  function copy(): void {
    navigator.clipboard?.writeText(code)
    setCopied(true)
    setTimeout(() => setCopied(false), 1500)
  }

  return (
    <div className="rounded-control border border-line bg-bg p-4">
      <div className="mb-2 flex items-center justify-between">
        <span className="text-xs font-medium text-ink">{title}</span>
        <button
          type="button"
          onClick={copy}
          className="rounded-control border border-line px-2 py-1 text-xs text-ink-2 hover:text-ink"
        >
          {copied ? '已复制' : '复制'}
        </button>
      </div>
      <pre className="overflow-x-auto whitespace-pre text-xs leading-relaxed text-ink-2">{code}</pre>
    </div>
  )
}

export default function Workspace() {
  const { data: user } = useMe()
  const { data, isLoading } = useProjects()
  const importMutation = useImportProject()
  const [modalOpen, setModalOpen] = useState(false)
  const fileRef = useRef<HTMLInputElement>(null)
  const nav = useNavigate()

  if (!user) {
    return <div className="flex h-full items-center justify-center text-ink-2">加载中…</div>
  }

  const projects = data?.items ?? []
  const summary = data?.summary

  async function handleFileChange(e: ChangeEvent<HTMLInputElement>): Promise<void> {
    const file = e.target.files?.[0]
    if (!file) return
    try {
      const text = await file.text()
      await importMutation.mutateAsync(JSON.parse(text))
    } catch {
      // 导入失败由 Toast/错误态处理（M2 阶段简化）
    } finally {
      e.target.value = ''
    }
  }

  return (
    <div className="min-h-full">
      <TopBar user={user} />

      <main className="mx-auto max-w-[1280px] px-8 py-8">
        <div className="mb-6">
          <div className="text-xs text-ink-3">工作台</div>
          <h1 className="mt-1 text-[26px] font-semibold text-ink">开始你的项目</h1>
          {summary && (
            <div className="mt-2 text-sm text-ink-2">
              {summary.projectCount} 个项目 · {summary.openTaskCount} 个待办任务 · {summary.docCount} 条文档
            </div>
          )}
        </div>

        <div className="mb-6 grid grid-cols-1 gap-4 sm:grid-cols-2">
          <button
            type="button"
            onClick={() => setModalOpen(true)}
            className="rounded-card border border-line bg-surface p-5 text-left shadow-card hover:border-primary/40"
          >
            <div className="text-sm font-medium text-ink">新建项目</div>
            <div className="mt-1 text-xs text-ink-2">创建一个全新的开发项目</div>
          </button>
          <button
            type="button"
            onClick={() => fileRef.current?.click()}
            className="rounded-card border border-line bg-surface p-5 text-left shadow-card hover:border-primary/40"
          >
            <div className="text-sm font-medium text-ink">导入备份</div>
            <div className="mt-1 text-xs text-ink-2">从导出的 JSON 文件恢复项目</div>
          </button>
          <input ref={fileRef} type="file" accept="application/json" className="hidden" onChange={handleFileChange} />
        </div>

        <section className="mb-6 rounded-card border border-line bg-surface p-6 shadow-card">
          <h2 className="text-base font-semibold text-ink">接入 AI Agent（MCP）</h2>
          <p className="mt-1 text-xs text-ink-2">
            把下面配置写入 Cursor / Claude 等 AI 工具的 MCP 配置，即可让 AI 直接查询和创建项目、任务等。默认以
            <code className="mx-1 rounded bg-line px-1">usr_1</code>
            （项目经理）身份执行，可改 <code className="mx-1 rounded bg-line px-1">x-user-id</code> 切换身份。
          </p>
          <div className="mt-4 grid grid-cols-1 gap-4 lg:grid-cols-2">
            <ConfigBlock title="HTTP 接入（推荐）" code={HTTP_MCP_CONFIG} />
            <ConfigBlock title="stdio 接入" code={STDIO_MCP_CONFIG} />
          </div>
        </section>

        {isLoading ? (
          <div className="text-sm text-ink-2">加载中…</div>
        ) : projects.length === 0 ? (
          <EmptyState
            title="还没有项目"
            description="新建或导入一个项目，开始你的第一个里程碑"
            action={
              <button
                type="button"
                onClick={() => setModalOpen(true)}
                className="rounded-control bg-primary px-4 py-2 text-sm text-white hover:bg-primary-hover"
              >
                新建项目
              </button>
            }
          />
        ) : (
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
            {projects.map((p) => (
              <ProjectCard key={p.id} project={p} onClick={() => nav(`/p/${p.id}/overview`)} />
            ))}
          </div>
        )}
      </main>

      <ProjectModal open={modalOpen} onClose={() => setModalOpen(false)} />
    </div>
  )
}

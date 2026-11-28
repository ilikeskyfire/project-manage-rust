import { useEffect, useState } from 'react'
import type { ReactNode } from 'react'
import { Link } from 'react-router-dom'
import { Home, Sparkles } from 'lucide-react'
import { TopBar } from './TopBar'
import { ProjectNav } from './ProjectNav'
import { AiAssistant } from '../feature/AiAssistant'
import { CommandPalette } from '../feature/CommandPalette'
import type { User } from '../../types/api'

export function AppShell({
  user,
  projectId,
  children,
}: {
  user: User
  projectId?: string
  children: ReactNode
}) {
  const [aiOpen, setAiOpen] = useState(false)
  const [searchOpen, setSearchOpen] = useState(false)

  useEffect(() => {
    function onKey(e: KeyboardEvent): void {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault()
        setSearchOpen((v) => !v)
      } else if (e.key === 'F2') {
        e.preventDefault()
        setAiOpen((v) => !v)
      } else if (e.key === 'Escape') {
        setSearchOpen(false)
        setAiOpen(false)
      }
    }
    document.addEventListener('keydown', onKey)
    return () => document.removeEventListener('keydown', onKey)
  }, [])

  return (
    <div className="flex h-full">
      <aside className="w-[260px] shrink-0 bg-[#2b2724]">
        <Link to="/" className="flex h-16 items-center gap-2.5 border-b border-white/10 px-5 text-base font-semibold text-white transition-colors hover:bg-white/5">
          <Home size={18} />
          DevHub
        </Link>
        {projectId ? (
          <ProjectNav projectId={projectId} />
        ) : (
          <nav className="px-5 text-sm text-[#8a8178]">项目导航</nav>
        )}
      </aside>
      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar user={user} />
        <main className="flex-1 overflow-auto px-8 py-8">{children}</main>
      </div>
      <button
        type="button"
        onClick={() => setAiOpen(true)}
        aria-label="打开 AI 助手"
        title="AI 助手"
        className="fixed bottom-6 right-6 z-30 flex h-14 w-14 items-center justify-center rounded-full bg-gradient-to-br from-[#f0703f] to-[#d9481f] text-white shadow-[0_6px_20px_rgba(217,72,31,0.35)] transition-transform duration-200 hover:scale-110"
      >
        <Sparkles size={22} />
      </button>
      <AiAssistant open={aiOpen} onClose={() => setAiOpen(false)} projectId={projectId} />
      <CommandPalette open={searchOpen} onClose={() => setSearchOpen(false)} projectId={projectId} />
    </div>
  )
}

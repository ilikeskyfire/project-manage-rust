import { Outlet, useParams } from 'react-router-dom'
import { useMe } from '../../hooks/useMe'
import { AppShell } from '../../components/layout/AppShell'

export default function ProjectLayout() {
  const { projectId } = useParams()
  const { data: user } = useMe()

  if (!user) {
    return <div className="flex h-full items-center justify-center text-ink-2">加载中…</div>
  }

  return (
    <AppShell user={user} projectId={projectId}>
      <Outlet />
    </AppShell>
  )
}

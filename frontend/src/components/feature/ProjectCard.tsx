import { initials } from '../../lib/avatar'
import { coverBackground } from '../../lib/cover'
import { PROJECT_TYPES } from '../../lib/constants'
import type { Project } from '../../types/api'

function typeLabel(v: string): string {
  return PROJECT_TYPES.find((t) => t.value === v)?.label ?? v
}

function isImage(logo: string): boolean {
  return logo.startsWith('/uploads/') || logo.startsWith('data:') || logo.startsWith('http')
}

export function ProjectCard({ project, onClick }: { project: Project; onClick?: () => void }) {
  const progress = project.progress ?? 0

  return (
    <div
      className="cursor-pointer overflow-hidden rounded-card border border-line bg-surface shadow-card transition-shadow hover:shadow-modal"
      onClick={onClick}
    >
      <div className="relative h-40" style={coverBackground(project.cover)}>
        {project.logo && (
          <div className="absolute bottom-3 left-3 flex h-10 w-10 items-center justify-center overflow-hidden rounded-control bg-white/90 text-base font-medium text-ink">
            {isImage(project.logo) ? (
              <img src={project.logo} alt="" className="h-full w-full object-cover" />
            ) : (
              initials(project.name)
            )}
          </div>
        )}
      </div>

      <div className="p-4">
        <h3 className="truncate text-sm font-semibold text-ink">{project.name}</h3>
        <p className="mt-0.5 truncate text-xs text-ink-2">{project.tagline}</p>

        <div className="mt-2 flex flex-wrap gap-1">
          {project.types.slice(0, 3).map((t) => (
            <span key={t} className="rounded-tag bg-bg px-2 py-0.5 text-xs text-ink-2">
              {typeLabel(t)}
            </span>
          ))}
          {project.types.length > 3 && (
            <span className="rounded-tag bg-bg px-2 py-0.5 text-xs text-ink-3">+{project.types.length - 3}</span>
          )}
        </div>

        {project.description && <p className="mt-2 line-clamp-2 text-xs text-ink-3">{project.description}</p>}

        <div className="mt-3">
          <div className="h-1.5 w-full overflow-hidden rounded-tag bg-bg">
            <div className="h-full rounded-tag bg-primary" style={{ width: `${progress}%` }} />
          </div>
          <div className="mt-2 flex items-center justify-between text-xs text-ink-3">
            <span>{project.openTaskCount ?? 0} 个待办</span>
            <span>{progress}%</span>
          </div>
        </div>
      </div>
    </div>
  )
}

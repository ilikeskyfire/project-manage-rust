import { useState } from 'react'
import type { CreateProjectInput, Platform, Project, ProjectType, TechStack } from '../../types/api'
import {
  COVER_GRADIENTS,
  LOGO_PRESETS,
  PLATFORMS,
  PROJECT_TYPES,
  TECH_STACKS,
} from '../../lib/constants'
import { coverCss } from '../../lib/cover'
import { cn } from '../../lib/cn'
import { useCreateProject } from '../../hooks/useProjects'

export interface ProjectModalProps {
  open: boolean
  onClose: () => void
  onCreated?: (project: Project) => void
}

const labelOf = (list: readonly { value: string; label: string }[], v: string): string =>
  list.find((x) => x.value === v)?.label ?? v

const inputCls = (error?: string): string =>
  cn(
    'w-full rounded-control border bg-surface px-3 py-2 text-sm text-ink outline-none',
    error ? 'border-critical' : 'border-line',
  )

const chipCls = (active: boolean): string =>
  cn(
    'rounded-tag border border-line px-3 py-1 text-xs text-ink-2 transition-colors',
    active && 'border-primary bg-primary text-white',
  )

function toggle<T>(arr: T[], v: T): T[] {
  return arr.includes(v) ? arr.filter((x) => x !== v) : [...arr, v]
}

export function ProjectModal({ open, onClose, onCreated }: ProjectModalProps) {
  const [name, setName] = useState('')
  const [tagline, setTagline] = useState('')
  const [description, setDescription] = useState('')
  const [cover, setCover] = useState(COVER_GRADIENTS[0])
  const [logo, setLogo] = useState<string | null>(null)
  const [types, setTypes] = useState<ProjectType[]>([])
  const [stacks, setStacks] = useState<TechStack[]>([])
  const [platforms, setPlatforms] = useState<Platform[]>([])
  const [errors, setErrors] = useState<Record<string, string>>({})

  const create = useCreateProject()

  if (!open) return null

  function validate(): boolean {
    const e: Record<string, string> = {}
    if (name.trim().length < 2) e.name = '名称至少 2 个字'
    if (!tagline.trim()) e.tagline = '一句话定位不能为空'
    if (types.length === 0) e.types = '至少选择一个项目类型'
    if (stacks.length === 0) e.stacks = '至少选择一个技术栈'
    if (platforms.length === 0) e.platforms = '至少选择一个目标平台'
    setErrors(e)
    return Object.keys(e).length === 0
  }

  async function handleSubmit(): Promise<void> {
    if (!validate()) return
    const data: CreateProjectInput = {
      name: name.trim(),
      tagline: tagline.trim(),
      description,
      logo,
      cover,
      types,
      stacks,
      platforms,
    }
    const project = await create.mutateAsync(data)
    onCreated?.(project)
    onClose()
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-ink/40 p-4"
      onClick={onClose}
      role="dialog"
      aria-modal="true"
    >
      <div
        className="flex max-h-[90vh] w-full max-w-2xl overflow-hidden rounded-card bg-surface shadow-modal"
        onClick={(e) => e.stopPropagation()}
      >
        {/* 左侧预览 */}
        <div className="hidden w-64 shrink-0 flex-col bg-ink p-5 text-white sm:flex">
          <div className="text-xs text-white/60">预览</div>
          <div className="mt-3 text-lg font-semibold">{name || '项目名称'}</div>
          <div className="mt-1 text-xs text-white/70">{tagline || '一句话定位'}</div>
          <div className="mt-4 flex flex-wrap gap-1">
            {types.map((t) => (
              <span key={t} className="rounded-tag bg-white/15 px-2 py-0.5 text-xs">
                {labelOf(PROJECT_TYPES, t)}
              </span>
            ))}
          </div>
          <div className="mt-auto">
            <div className="text-xs text-white/50">封面</div>
            <div className="mt-2 h-20 rounded-control" style={{ background: coverCss(cover) }} />
          </div>
        </div>

        {/* 右侧表单 */}
        <div className="flex-1 overflow-y-auto p-6">
          <h2 className="text-lg font-semibold text-ink">新建项目</h2>

          <div className="mt-4 space-y-4">
            <label className="block">
              <span className="text-xs text-ink-2">项目名称</span>
              <input
                className={cn('mt-1', inputCls(errors.name))}
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="例如：DevHub 官网改版"
              />
              {errors.name && <span className="mt-1 block text-xs text-critical">{errors.name}</span>}
            </label>

            <label className="block">
              <span className="text-xs text-ink-2">一句话定位</span>
              <input
                className={cn('mt-1', inputCls(errors.tagline))}
                value={tagline}
                onChange={(e) => setTagline(e.target.value)}
                placeholder="用一句话说明这个项目"
              />
              {errors.tagline && <span className="mt-1 block text-xs text-critical">{errors.tagline}</span>}
            </label>

            <label className="block">
              <span className="text-xs text-ink-2">项目简介（可选）</span>
              <textarea
                className={cn('mt-1 min-h-20 w-full', inputCls())}
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="补充项目的背景与目标"
              />
            </label>

            <div>
              <span className="text-xs text-ink-2">项目类型</span>
              <div className="mt-1 flex flex-wrap gap-2">
                {PROJECT_TYPES.map((t) => (
                  <button
                    key={t.value}
                    type="button"
                    onClick={() => setTypes((v) => toggle(v, t.value))}
                    className={chipCls(types.includes(t.value))}
                  >
                    {t.label}
                  </button>
                ))}
              </div>
              {errors.types && <span className="mt-1 block text-xs text-critical">{errors.types}</span>}
            </div>

            <div>
              <span className="text-xs text-ink-2">技术栈</span>
              <div className="mt-1 flex flex-wrap gap-2">
                {TECH_STACKS.map((t) => (
                  <button
                    key={t.value}
                    type="button"
                    onClick={() => setStacks((v) => toggle(v, t.value))}
                    className={chipCls(stacks.includes(t.value))}
                  >
                    {t.label}
                  </button>
                ))}
              </div>
              {errors.stacks && <span className="mt-1 block text-xs text-critical">{errors.stacks}</span>}
            </div>

            <div>
              <span className="text-xs text-ink-2">目标平台</span>
              <div className="mt-1 flex flex-wrap gap-2">
                {PLATFORMS.map((p) => (
                  <button
                    key={p.value}
                    type="button"
                    onClick={() => setPlatforms((v) => toggle(v, p.value))}
                    className={chipCls(platforms.includes(p.value))}
                  >
                    {p.label}
                  </button>
                ))}
              </div>
              {errors.platforms && <span className="mt-1 block text-xs text-critical">{errors.platforms}</span>}
            </div>

            <div>
              <span className="text-xs text-ink-2">封面</span>
              <div className="mt-1 flex gap-2">
                {COVER_GRADIENTS.map((g) => (
                  <button
                    key={g}
                    type="button"
                    onClick={() => setCover(g)}
                    aria-label={`封面 ${g}`}
                    className={cn(
                      'h-10 w-16 rounded-control border-2',
                      cover === g ? 'border-primary' : 'border-transparent',
                    )}
                    style={{ background: coverCss(g) }}
                  />
                ))}
              </div>
            </div>

            <div>
              <span className="text-xs text-ink-2">Logo（可选）</span>
              <div className="mt-1 flex flex-wrap gap-2">
                <button type="button" onClick={() => setLogo(null)} className={chipCls(logo === null)}>
                  不使用
                </button>
                {LOGO_PRESETS.slice(0, 8).map((preset) => (
                  <button
                    key={preset}
                    type="button"
                    onClick={() => setLogo(preset)}
                    className={chipCls(logo === preset)}
                  >
                    {preset}
                  </button>
                ))}
              </div>
            </div>
          </div>

          <div className="mt-6 flex justify-end gap-2">
            <button
              type="button"
              onClick={onClose}
              className="rounded-control border border-line px-4 py-2 text-sm text-ink-2 hover:bg-bg"
            >
              取消
            </button>
            <button
              type="button"
              onClick={handleSubmit}
              disabled={create.isPending}
              className="rounded-control bg-primary px-4 py-2 text-sm text-white hover:bg-primary-hover disabled:opacity-60"
            >
              {create.isPending ? '创建中…' : '开始创作'}
            </button>
          </div>
        </div>
      </div>
    </div>
  )
}

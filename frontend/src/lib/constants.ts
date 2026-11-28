export const PROJECT_TYPES = [
  { value: 'web', label: 'Web' },
  { value: 'mobile', label: '移动端' },
  { value: 'desktop', label: '桌面端' },
  { value: 'backend', label: '后端服务' },
  { value: 'data', label: '数据' },
  { value: 'tool', label: '工具' },
  { value: 'ai', label: 'AI' },
  { value: 'other', label: '其他' },
] as const

export const TECH_STACKS = [
  { value: 'react', label: 'React' },
  { value: 'vue', label: 'Vue' },
  { value: 'nextjs', label: 'Next.js' },
  { value: 'node', label: 'Node' },
  { value: 'java', label: 'Java' },
  { value: 'go', label: 'Go' },
  { value: 'python', label: 'Python' },
  { value: 'dotnet', label: '.NET' },
  { value: 'flutter', label: 'Flutter' },
  { value: 'other', label: '其他' },
] as const

export const PLATFORMS = [
  { value: 'web', label: 'Web' },
  { value: 'windows', label: 'Windows' },
  { value: 'macos', label: 'macOS' },
  { value: 'ios', label: 'iOS' },
  { value: 'android', label: 'Android' },
  { value: 'linux', label: 'Linux' },
  { value: 'docker', label: 'Docker' },
  { value: 'miniprogram', label: '小程序' },
] as const

export const COVER_GRADIENTS = ['gradient-1', 'gradient-2', 'gradient-3', 'gradient-4']

export const TASK_LABELS = ['前端', '后端', '设计', '测试', '数据', '运维']

// 与 backend/src/lib/permissions.ts 保持一致的项目内角色 → 权限映射
export const ROLE_PERMISSIONS: Record<string, string[]> = {
  admin: [
    'project.view', 'project.manage', 'member.manage', 'phase.manage', 'milestone.manage',
    'task.manage', 'bug.create', 'bug.verify', 'doc.manage', 'devlog.manage', 'time.manage', 'version.manage',
  ],
  developer: [
    'project.view', 'task.manage', 'bug.create', 'doc.manage', 'devlog.manage', 'time.manage',
  ],
  tester: [
    'project.view', 'task.manage', 'bug.create', 'bug.verify', 'doc.manage', 'devlog.manage', 'time.manage',
  ],
  product: [
    'project.view', 'phase.manage', 'milestone.manage', 'task.manage', 'bug.create',
    'doc.manage', 'devlog.manage', 'time.manage',
  ],
}

export function hasPermission(role: string | null | undefined, permission: string): boolean {
  if (!role) return false
  return (ROLE_PERMISSIONS[role] ?? []).includes(permission)
}

export const TASK_PRIORITIES = [
  { value: 'low', label: '低' },
  { value: 'medium', label: '中' },
  { value: 'high', label: '高' },
] as const

export const LOGO_PRESETS = [
  'icon-leaf',
  'icon-mobile',
  'icon-rocket',
  'icon-code',
  'icon-cloud',
  'icon-star',
  'icon-heart',
  'icon-bolt',
  'icon-moon',
  'icon-sun',
  'icon-globe',
  'icon-box',
  'icon-zap',
  'icon-target',
  'icon-compass',
  'icon-award',
]

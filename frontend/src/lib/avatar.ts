/** 姓名首字（用于头像），空名返回兜底字符 */
export function initials(name: string): string {
  const t = name.trim()
  return t ? t.charAt(0) : '?'
}

/** 头像渐变背景 */
export function avatarGradient(color: string): string {
  return `linear-gradient(135deg, ${color}, ${color}99)`
}

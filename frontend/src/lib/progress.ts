/** 完成百分比（四舍五入），total 为 0 时返回 0 */
export function percent(done: number, total: number): number {
  if (total <= 0) return 0
  return Math.round((done / total) * 100)
}

/** 完成数/总数 文案 */
export function ratio(done: number, total: number): string {
  return `${done}/${total}`
}

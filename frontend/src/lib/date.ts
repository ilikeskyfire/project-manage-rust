import dayjs from 'dayjs'
import 'dayjs/locale/zh-cn.js'

dayjs.locale('zh-cn')

/** 本周开始：周一 00:00 */
export function startOfWeek(d: dayjs.Dayjs): dayjs.Dayjs {
  const dow = d.day() // 0=周日
  const diff = dow === 0 ? -6 : 1 - dow
  return d.startOf('day').add(diff, 'day')
}

/** 目标日期距今天的整天数（负数表示已过期） */
export function daysUntil(target: dayjs.Dayjs, now: dayjs.Dayjs = dayjs()): number {
  return target.startOf('day').diff(now.startOf('day'), 'day')
}

/** 是否已过期（早于今天） */
export function isOverdue(dueDate: dayjs.Dayjs, now: dayjs.Dayjs = dayjs()): boolean {
  return daysUntil(dueDate, now) < 0
}

import { request } from './client'

export function resetData(): Promise<void> {
  return request<void>('/api/dev/reset', { method: 'POST' })
}

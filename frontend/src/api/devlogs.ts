import { request } from './client'
import type { DevLog, DevLogListResponse } from '../types/api'

export function fetchDevlogs(projectId: string, q?: string): Promise<DevLogListResponse> {
  const query = q ? `?q=${encodeURIComponent(q)}` : ''
  return request<DevLogListResponse>(`/api/projects/${projectId}/devlogs${query}`)
}

export function createDevlog(projectId: string, data: unknown): Promise<DevLog> {
  return request<DevLog>(`/api/projects/${projectId}/devlogs`, { method: 'POST', body: JSON.stringify(data) })
}

export function updateDevlog(devlogId: string, data: unknown): Promise<DevLog> {
  return request<DevLog>(`/api/devlogs/${devlogId}`, { method: 'PATCH', body: JSON.stringify(data) })
}

export function deleteDevlog(devlogId: string): Promise<void> {
  return request<void>(`/api/devlogs/${devlogId}`, { method: 'DELETE' })
}

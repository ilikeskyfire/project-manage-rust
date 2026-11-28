import { request } from './client'
import type { Bug, BugListResponse } from '../types/api'

export function fetchBugs(projectId: string, params?: { severity?: string; status?: string; q?: string }): Promise<BugListResponse> {
  const sp = new URLSearchParams()
  if (params?.severity) sp.set('severity', params.severity)
  if (params?.status) sp.set('status', params.status)
  if (params?.q) sp.set('q', params.q)
  const qs = sp.toString() ? `?${sp.toString()}` : ''
  return request<BugListResponse>(`/api/projects/${projectId}/bugs${qs}`)
}

export function createBug(projectId: string, data: unknown): Promise<Bug> {
  return request<Bug>(`/api/projects/${projectId}/bugs`, { method: 'POST', body: JSON.stringify(data) })
}

export function fetchBug(bugId: string): Promise<Bug> {
  return request<Bug>(`/api/bugs/${bugId}`)
}

export function updateBug(bugId: string, data: unknown): Promise<Bug> {
  return request<Bug>(`/api/bugs/${bugId}`, { method: 'PATCH', body: JSON.stringify(data) })
}

export function deleteBug(bugId: string): Promise<void> {
  return request<void>(`/api/bugs/${bugId}`, { method: 'DELETE' })
}

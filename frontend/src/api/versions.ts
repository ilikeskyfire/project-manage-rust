import { request } from './client'
import type { Version, VersionListResponse } from '../types/api'

export function fetchVersions(projectId: string): Promise<VersionListResponse> {
  return request<VersionListResponse>(`/api/projects/${projectId}/versions`)
}

export function createVersion(projectId: string, data: unknown): Promise<Version> {
  return request<Version>(`/api/projects/${projectId}/versions`, { method: 'POST', body: JSON.stringify(data) })
}

export function updateVersion(versionId: string, data: unknown): Promise<Version> {
  return request<Version>(`/api/versions/${versionId}`, { method: 'PATCH', body: JSON.stringify(data) })
}

export function deleteVersion(versionId: string): Promise<void> {
  return request<void>(`/api/versions/${versionId}`, { method: 'DELETE' })
}

import { request } from './client'
import type { Doc, DocListResponse } from '../types/api'

export function fetchDocs(projectId: string, q?: string): Promise<DocListResponse> {
  const query = q ? `?q=${encodeURIComponent(q)}` : ''
  return request<DocListResponse>(`/api/projects/${projectId}/docs${query}`)
}

export function createDoc(projectId: string, data: { title: string }): Promise<Doc> {
  return request<Doc>(`/api/projects/${projectId}/docs`, { method: 'POST', body: JSON.stringify(data) })
}

export function updateDoc(docId: string, data: unknown): Promise<Doc> {
  return request<Doc>(`/api/docs/${docId}`, { method: 'PATCH', body: JSON.stringify(data) })
}

export function deleteDoc(docId: string): Promise<void> {
  return request<void>(`/api/docs/${docId}`, { method: 'DELETE' })
}

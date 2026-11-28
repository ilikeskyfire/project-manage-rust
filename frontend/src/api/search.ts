import { request } from './client'

export interface SearchGroup {
  type: string
  label: string
  path: string
  items: { id: string; title: string }[]
}

export function searchProject(projectId: string, q: string): Promise<{ groups: SearchGroup[] }> {
  return request<{ groups: SearchGroup[] }>(`/api/projects/${projectId}/search?q=${encodeURIComponent(q)}`)
}

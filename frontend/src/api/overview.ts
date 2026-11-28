import { request } from './client'
import type { Overview } from '../types/api'

export function fetchOverview(projectId: string): Promise<Overview> {
  return request<Overview>(`/api/projects/${projectId}/overview`)
}

import { request } from './client'
import type { MemberListResponse, ProjectMember } from '../types/api'

export function fetchMembers(projectId: string): Promise<MemberListResponse> {
  return request<MemberListResponse>(`/api/projects/${projectId}/members`)
}

export function addMember(projectId: string, data: unknown): Promise<ProjectMember> {
  return request<ProjectMember>(`/api/projects/${projectId}/members`, { method: 'POST', body: JSON.stringify(data) })
}

export function updateMember(memberId: string, data: unknown): Promise<ProjectMember> {
  return request<ProjectMember>(`/api/members/${memberId}`, { method: 'PATCH', body: JSON.stringify(data) })
}

export function removeMember(memberId: string): Promise<void> {
  return request<void>(`/api/members/${memberId}`, { method: 'DELETE' })
}

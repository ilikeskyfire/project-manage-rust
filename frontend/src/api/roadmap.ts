import { request } from './client'
import type { Milestone, MilestoneListResponse, Phase, PhaseListResponse } from '../types/api'

export function fetchPhases(projectId: string): Promise<PhaseListResponse> {
  return request<PhaseListResponse>(`/api/projects/${projectId}/phases`)
}

export function createPhase(projectId: string, data: unknown): Promise<Phase> {
  return request<Phase>(`/api/projects/${projectId}/phases`, { method: 'POST', body: JSON.stringify(data) })
}

export function updatePhase(phaseId: string, data: unknown): Promise<Phase> {
  return request<Phase>(`/api/phases/${phaseId}`, { method: 'PATCH', body: JSON.stringify(data) })
}

export function deletePhase(phaseId: string): Promise<void> {
  return request<void>(`/api/phases/${phaseId}`, { method: 'DELETE' })
}

export function fetchMilestones(projectId: string): Promise<MilestoneListResponse> {
  return request<MilestoneListResponse>(`/api/projects/${projectId}/milestones`)
}

export function createMilestone(projectId: string, data: unknown): Promise<Milestone> {
  return request<Milestone>(`/api/projects/${projectId}/milestones`, { method: 'POST', body: JSON.stringify(data) })
}

export function updateMilestone(milestoneId: string, data: unknown): Promise<Milestone> {
  return request<Milestone>(`/api/milestones/${milestoneId}`, { method: 'PATCH', body: JSON.stringify(data) })
}

export function deleteMilestone(milestoneId: string): Promise<void> {
  return request<void>(`/api/milestones/${milestoneId}`, { method: 'DELETE' })
}

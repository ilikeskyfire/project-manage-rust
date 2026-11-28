import { request } from './client'
import type { CreateProjectInput, Project, ProjectListResponse } from '../types/api'

export function fetchProjects(): Promise<ProjectListResponse> {
  return request<ProjectListResponse>('/api/projects')
}

export function createProject(data: CreateProjectInput): Promise<Project> {
  return request<Project>('/api/projects', { method: 'POST', body: JSON.stringify(data) })
}

export function importProject(data: unknown): Promise<Project> {
  return request<Project>('/api/projects/import', { method: 'POST', body: JSON.stringify(data) })
}

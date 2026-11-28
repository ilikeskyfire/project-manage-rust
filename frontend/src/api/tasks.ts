import { request } from './client'
import type { StatusListResponse, Task, TaskListResponse } from '../types/api'

export function fetchTasks(projectId: string): Promise<TaskListResponse> {
  return request<TaskListResponse>(`/api/projects/${projectId}/tasks`)
}

export function fetchStatuses(projectId: string): Promise<StatusListResponse> {
  return request<StatusListResponse>(`/api/projects/${projectId}/task-statuses`)
}

export function createTask(projectId: string, data: unknown): Promise<Task> {
  return request<Task>(`/api/projects/${projectId}/tasks`, { method: 'POST', body: JSON.stringify(data) })
}

export function updateTask(taskId: string, data: unknown): Promise<Task> {
  return request<Task>(`/api/tasks/${taskId}`, { method: 'PATCH', body: JSON.stringify(data) })
}

export function deleteTask(taskId: string): Promise<void> {
  return request<void>(`/api/tasks/${taskId}`, { method: 'DELETE' })
}

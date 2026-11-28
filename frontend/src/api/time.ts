import { request } from './client'
import type { TimeEntry, TimeEntryListResponse } from '../types/api'

export function fetchTimeEntries(projectId: string): Promise<TimeEntryListResponse> {
  return request<TimeEntryListResponse>(`/api/projects/${projectId}/time-entries`)
}

export function createTimeEntry(projectId: string, data: unknown): Promise<TimeEntry> {
  return request<TimeEntry>(`/api/projects/${projectId}/time-entries`, { method: 'POST', body: JSON.stringify(data) })
}

export function deleteTimeEntry(entryId: string): Promise<void> {
  return request<void>(`/api/time-entries/${entryId}`, { method: 'DELETE' })
}

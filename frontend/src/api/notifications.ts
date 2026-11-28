import { request } from './client'
import type { NotificationListResponse } from '../types/api'

export function fetchNotifications(): Promise<NotificationListResponse> {
  return request<NotificationListResponse>('/api/notifications')
}

export function markNotificationRead(id: string): Promise<void> {
  return request<void>(`/api/notifications/${id}/read`, { method: 'PATCH' })
}

export function markAllNotificationsRead(): Promise<void> {
  return request<void>('/api/notifications/read-all', { method: 'POST' })
}

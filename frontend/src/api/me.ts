import { request } from './client'
import type { User, UserListResponse } from '../types/api'

export function fetchMe(): Promise<User> {
  return request<User>('/api/me')
}

export function fetchUsers(): Promise<UserListResponse> {
  return request<UserListResponse>('/api/me/users')
}

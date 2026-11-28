import { request } from './client'
import type {
  MyOrganization,
  OrgMember,
  OrgMemberListResponse,
  OrgPosition,
  OrgPositionListResponse,
} from '../types/api'

export function fetchMyOrganization(): Promise<MyOrganization> {
  return request<MyOrganization>('/api/me/organization')
}

export function fetchPositions(orgId: string): Promise<OrgPositionListResponse> {
  return request<OrgPositionListResponse>(`/api/organizations/${orgId}/positions`)
}

export function createPosition(orgId: string, name: string): Promise<OrgPosition> {
  return request<OrgPosition>(`/api/organizations/${orgId}/positions`, {
    method: 'POST',
    body: JSON.stringify({ name }),
  })
}

export function deletePosition(orgId: string, positionId: string): Promise<void> {
  return request<void>(`/api/organizations/${orgId}/positions/${positionId}`, { method: 'DELETE' })
}

export function fetchOrgMembers(orgId: string): Promise<OrgMemberListResponse> {
  return request<OrgMemberListResponse>(`/api/organizations/${orgId}/members`)
}

export function updateOrgMemberPosition(
  orgId: string,
  memberId: string,
  positionId: string,
): Promise<OrgMember> {
  return request<OrgMember>(`/api/organizations/${orgId}/members/${memberId}`, {
    method: 'PATCH',
    body: JSON.stringify({ positionId }),
  })
}

export function removeOrgMember(orgId: string, memberId: string): Promise<void> {
  return request<void>(`/api/organizations/${orgId}/members/${memberId}`, { method: 'DELETE' })
}

import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import {
  createPosition,
  deletePosition,
  fetchMyOrganization,
  fetchOrgMembers,
  fetchPositions,
  removeOrgMember,
  updateOrgMemberPosition,
} from '../api/org'

export function useMyOrganization() {
  return useQuery({ queryKey: ['org', 'me'], queryFn: fetchMyOrganization })
}

export function usePositions(orgId: string | undefined) {
  return useQuery({
    queryKey: ['org', 'positions', orgId],
    queryFn: () => fetchPositions(orgId as string),
    enabled: !!orgId,
  })
}

export function useOrgMembers(orgId: string | undefined) {
  return useQuery({
    queryKey: ['org', 'members', orgId],
    queryFn: () => fetchOrgMembers(orgId as string),
    enabled: !!orgId,
  })
}

export function useCreatePosition(orgId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (name: string) => createPosition(orgId, name),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['org', 'positions', orgId] }),
  })
}

export function useDeletePosition(orgId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (positionId: string) => deletePosition(orgId, positionId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['org', 'positions', orgId] }),
  })
}

export function useUpdateOrgMember(orgId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ memberId, positionId }: { memberId: string; positionId: string }) =>
      updateOrgMemberPosition(orgId, memberId, positionId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['org', 'members', orgId] }),
  })
}

export function useRemoveOrgMember(orgId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (memberId: string) => removeOrgMember(orgId, memberId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['org', 'members', orgId] }),
  })
}

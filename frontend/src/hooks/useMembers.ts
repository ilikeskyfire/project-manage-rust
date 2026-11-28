import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { addMember, fetchMembers, removeMember, updateMember } from '../api/members'
import { useMe } from './useMe'

export function useMembers(projectId: string) {
  return useQuery({ queryKey: ['members', projectId], queryFn: () => fetchMembers(projectId) })
}

export function useMyRole(projectId: string): string | null {
  const me = useMe()
  const members = useMembers(projectId)
  return members.data?.items.find((m) => m.userId === me.data?.id)?.role ?? null
}

export function useAddMember(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (data: unknown) => addMember(projectId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['members', projectId] }),
  })
}

export function useUpdateMember(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ memberId, data }: { memberId: string; data: unknown }) => updateMember(memberId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['members', projectId] }),
  })
}

export function useRemoveMember(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (memberId: string) => removeMember(memberId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['members', projectId] }),
  })
}

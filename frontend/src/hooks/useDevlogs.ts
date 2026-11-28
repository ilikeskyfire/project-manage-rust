import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createDevlog, deleteDevlog, fetchDevlogs, updateDevlog } from '../api/devlogs'

export function useDevlogs(projectId: string) {
  return useQuery({ queryKey: ['devlogs', projectId], queryFn: () => fetchDevlogs(projectId) })
}

export function useCreateDevlog(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (data: unknown) => createDevlog(projectId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['devlogs', projectId] }),
  })
}

export function useUpdateDevlog(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ devlogId, data }: { devlogId: string; data: unknown }) => updateDevlog(devlogId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['devlogs', projectId] }),
  })
}

export function useDeleteDevlog(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (devlogId: string) => deleteDevlog(devlogId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['devlogs', projectId] }),
  })
}

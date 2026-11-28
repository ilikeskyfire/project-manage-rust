import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createTimeEntry, deleteTimeEntry, fetchTimeEntries } from '../api/time'

export function useTimeEntries(projectId: string) {
  return useQuery({ queryKey: ['time', projectId], queryFn: () => fetchTimeEntries(projectId) })
}

export function useCreateTimeEntry(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (data: unknown) => createTimeEntry(projectId, data),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['time', projectId] })
      qc.invalidateQueries({ queryKey: ['overview', projectId] })
    },
  })
}

export function useDeleteTimeEntry(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (entryId: string) => deleteTimeEntry(entryId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['time', projectId] }),
  })
}

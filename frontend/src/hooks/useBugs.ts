import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createBug, deleteBug, fetchBugs, updateBug } from '../api/bugs'

export function useBugs(projectId: string, filters?: { severity?: string; status?: string; q?: string }) {
  return useQuery({ queryKey: ['bugs', projectId, filters], queryFn: () => fetchBugs(projectId, filters) })
}

export function useCreateBug(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (data: unknown) => createBug(projectId, data),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['bugs', projectId] })
      qc.invalidateQueries({ queryKey: ['tasks', projectId] })
      qc.invalidateQueries({ queryKey: ['overview', projectId] })
    },
  })
}

export function useUpdateBug(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ bugId, data }: { bugId: string; data: unknown }) => updateBug(bugId, data),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['bugs', projectId] })
      qc.invalidateQueries({ queryKey: ['overview', projectId] })
    },
  })
}

export function useDeleteBug(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (bugId: string) => deleteBug(bugId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['bugs', projectId] }),
  })
}

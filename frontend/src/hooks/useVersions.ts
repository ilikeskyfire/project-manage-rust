import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createVersion, deleteVersion, fetchVersions, updateVersion } from '../api/versions'

export function useVersions(projectId: string) {
  return useQuery({ queryKey: ['versions', projectId], queryFn: () => fetchVersions(projectId) })
}

export function useCreateVersion(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (data: unknown) => createVersion(projectId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['versions', projectId] }),
  })
}

export function useUpdateVersion(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ versionId, data }: { versionId: string; data: unknown }) => updateVersion(versionId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['versions', projectId] }),
  })
}

export function useDeleteVersion(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (versionId: string) => deleteVersion(versionId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['versions', projectId] }),
  })
}

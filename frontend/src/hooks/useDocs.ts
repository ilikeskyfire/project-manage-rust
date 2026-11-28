import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createDoc, deleteDoc, fetchDocs, updateDoc } from '../api/docs'

export function useDocs(projectId: string) {
  return useQuery({ queryKey: ['docs', projectId], queryFn: () => fetchDocs(projectId) })
}

export function useCreateDoc(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (data: { title: string }) => createDoc(projectId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['docs', projectId] }),
  })
}

export function useUpdateDoc(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ docId, data }: { docId: string; data: unknown }) => updateDoc(docId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['docs', projectId] }),
  })
}

export function useDeleteDoc(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (docId: string) => deleteDoc(docId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['docs', projectId] }),
  })
}

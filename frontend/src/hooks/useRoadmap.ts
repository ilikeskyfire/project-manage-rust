import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import {
  createMilestone,
  createPhase,
  deleteMilestone,
  deletePhase,
  fetchMilestones,
  fetchPhases,
  updateMilestone,
  updatePhase,
} from '../api/roadmap'

export function usePhases(projectId: string) {
  return useQuery({ queryKey: ['phases', projectId], queryFn: () => fetchPhases(projectId) })
}

export function useMilestones(projectId: string) {
  return useQuery({ queryKey: ['milestones', projectId], queryFn: () => fetchMilestones(projectId) })
}

export function useCreatePhase(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (data: unknown) => createPhase(projectId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['phases', projectId] }),
  })
}

export function useUpdatePhase(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ phaseId, data }: { phaseId: string; data: unknown }) => updatePhase(phaseId, data),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['phases', projectId] })
      qc.invalidateQueries({ queryKey: ['milestones', projectId] })
    },
  })
}

export function useDeletePhase(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (phaseId: string) => deletePhase(phaseId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['phases', projectId] }),
  })
}

export function useCreateMilestone(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (data: unknown) => createMilestone(projectId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['milestones', projectId] }),
  })
}

export function useUpdateMilestone(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ milestoneId, data }: { milestoneId: string; data: unknown }) => updateMilestone(milestoneId, data),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['milestones', projectId] }),
  })
}

export function useDeleteMilestone(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (milestoneId: string) => deleteMilestone(milestoneId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['milestones', projectId] }),
  })
}

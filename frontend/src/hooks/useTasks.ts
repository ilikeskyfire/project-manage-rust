import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createTask, deleteTask, fetchStatuses, fetchTasks, updateTask } from '../api/tasks'

export function useTasks(projectId: string) {
  return useQuery({ queryKey: ['tasks', projectId], queryFn: () => fetchTasks(projectId) })
}

export function useStatuses(projectId: string) {
  return useQuery({ queryKey: ['statuses', projectId], queryFn: () => fetchStatuses(projectId) })
}

export function useCreateTask(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (data: unknown) => createTask(projectId, data),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['tasks', projectId] })
      qc.invalidateQueries({ queryKey: ['overview', projectId] })
    },
  })
}

export function useUpdateTask(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ taskId, data }: { taskId: string; data: unknown }) => updateTask(taskId, data),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['tasks', projectId] })
      qc.invalidateQueries({ queryKey: ['bugs', projectId] })
      qc.invalidateQueries({ queryKey: ['overview', projectId] })
    },
  })
}

export function useDeleteTask(projectId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (taskId: string) => deleteTask(taskId),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['tasks', projectId] })
      qc.invalidateQueries({ queryKey: ['overview', projectId] })
    },
  })
}

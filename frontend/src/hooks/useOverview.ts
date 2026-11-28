import { useQuery } from '@tanstack/react-query'
import { fetchOverview } from '../api/overview'

export function useOverview(projectId: string) {
  return useQuery({ queryKey: ['overview', projectId], queryFn: () => fetchOverview(projectId) })
}

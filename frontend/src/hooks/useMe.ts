import { useQuery } from '@tanstack/react-query'
import { fetchMe, fetchUsers } from '../api/me'

export function useMe() {
  return useQuery({ queryKey: ['me'], queryFn: fetchMe })
}

export function useUsers() {
  return useQuery({ queryKey: ['users'], queryFn: fetchUsers })
}

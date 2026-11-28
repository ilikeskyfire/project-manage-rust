import { request } from './client'

export function uploadImage(file: File): Promise<{ url: string }> {
  const form = new FormData()
  form.append('file', file)
  return request<{ url: string }>('/api/uploads', { method: 'POST', body: form })
}

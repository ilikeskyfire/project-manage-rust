export const CURRENT_USER_KEY = 'devhub-current-user-id'

export class ApiError extends Error {
  constructor(
    public status: number,
    public code: string,
    message: string,
    public details?: unknown,
  ) {
    super(message)
    this.name = 'ApiError'
  }
}

interface ErrorBody {
  error?: { code?: string; message?: string; details?: unknown }
}

export async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const isForm = init?.body instanceof FormData
  const currentUserId = localStorage.getItem(CURRENT_USER_KEY)
  const headers: Record<string, string> = {
    ...(isForm ? {} : { 'Content-Type': 'application/json' }),
    ...(currentUserId ? { 'x-user-id': currentUserId } : {}),
    ...((init?.headers as Record<string, string> | undefined) ?? {}),
  }

  const res = await fetch(path, { ...init, headers })

  if (res.status === 204) {
    return undefined as T
  }

  const data: unknown = await res.json().catch(() => null)

  if (!res.ok) {
    const err = (data as ErrorBody | null)?.error
    throw new ApiError(res.status, err?.code ?? 'UNKNOWN', err?.message ?? res.statusText, err?.details)
  }

  return data as T
}

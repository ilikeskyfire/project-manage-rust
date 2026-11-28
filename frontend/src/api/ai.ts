import { CURRENT_USER_KEY, request } from './client'

export interface ChatMessage {
  role: 'system' | 'user' | 'assistant'
  content: string
}

export function sendChat(messages: ChatMessage[]): Promise<{ reply: string }> {
  return request<{ reply: string }>('/api/ai/chat', { method: 'POST', body: JSON.stringify({ messages }) })
}

/** 流式调用，逐段回调 delta 文本 */
export async function streamChat(messages: ChatMessage[], onDelta: (delta: string) => void): Promise<void> {
  const userId = localStorage.getItem(CURRENT_USER_KEY) ?? ''
  const res = await fetch('/api/ai/chat', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      ...(userId ? { 'x-user-id': userId } : {}),
    },
    body: JSON.stringify({ messages }),
  })

  if (!res.ok || !res.body) {
    throw new Error('AI 调用失败')
  }

  const reader = res.body.getReader()
  const decoder = new TextDecoder()
  let buffer = ''

  while (true) {
    const { done, value } = await reader.read()
    if (done) break
    buffer += decoder.decode(value, { stream: true })
    const lines = buffer.split('\n')
    buffer = lines.pop() ?? ''
    for (const line of lines) {
      const t = line.trim()
      if (!t.startsWith('data:')) continue
      const payload = t.slice(5).trim()
      if (!payload || payload === '[DONE]') continue
      try {
        const json = JSON.parse(payload) as { delta?: string; error?: string }
        if (json.error) throw new Error(json.error)
        if (typeof json.delta === 'string') onDelta(json.delta)
      } catch (e) {
        if (e instanceof Error && !(e instanceof SyntaxError)) throw e
      }
    }
  }
}

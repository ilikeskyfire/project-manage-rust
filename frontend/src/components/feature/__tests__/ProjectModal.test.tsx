import { describe, it, expect, beforeAll, afterAll, afterEach } from 'vitest'
import { screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { setupServer } from 'msw/node'
import { http, HttpResponse } from 'msw'
import { ProjectModal } from '../ProjectModal'
import { renderWithProviders } from '../../../test/utils'

const server = setupServer(
  http.post('/api/projects', async ({ request }) => {
    const body = (await request.json()) as Record<string, unknown>
    return HttpResponse.json({ id: 'prj_new', ...body, createdAt: '', updatedAt: '' }, { status: 201 })
  }),
)

beforeAll(() => server.listen())
afterEach(() => server.resetHandlers())
afterAll(() => server.close())

describe('ProjectModal', () => {
  it('缺少一句话定位时报错', async () => {
    renderWithProviders(<ProjectModal open onClose={() => {}} />)

    await userEvent.click(screen.getByRole('button', { name: '开始创作' }))

    expect(await screen.findByText('一句话定位不能为空')).toBeInTheDocument()
  })

  it('缺少项目类型与技术栈时报错', async () => {
    renderWithProviders(<ProjectModal open onClose={() => {}} />)

    await userEvent.click(screen.getByRole('button', { name: '开始创作' }))

    expect(await screen.findByText('至少选择一个项目类型')).toBeInTheDocument()
    expect(await screen.findByText('至少选择一个技术栈')).toBeInTheDocument()
  })
})

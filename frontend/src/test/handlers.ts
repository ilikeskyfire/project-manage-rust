import { http, HttpResponse } from 'msw'
import user from '../../../test/fixtures/user.json'
import projects from '../../../test/fixtures/projects.json'

export const handlers = [
  http.get('/api/me', () => HttpResponse.json(user)),

  http.get('/api/projects', () =>
    HttpResponse.json({
      items: projects.map((p) => ({
        ...p,
        openTaskCount: 0,
        progress: 0,
      })),
      summary: { projectCount: 2, openTaskCount: 6, docCount: 3 },
    }),
  ),

  http.post('/api/projects', async ({ request }) => {
    const body = (await request.json()) as Record<string, unknown>
    return HttpResponse.json({ id: 'prj_new', ...body, createdAt: '', updatedAt: '' }, { status: 201 })
  }),

  http.post('/api/projects/import', async ({ request }) => {
    const body = (await request.json()) as Record<string, unknown>
    return HttpResponse.json({ id: 'prj_imported', ...body }, { status: 201 })
  }),
]

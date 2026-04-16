import type {
  CreateProjectResponse,
  JobResponse,
  ProjectDto,
} from '@/types/api'

const base = import.meta.env.VITE_API_URL ?? ''

async function request<T>(
  path: string,
  init?: RequestInit,
): Promise<T> {
  const res = await fetch(`${base}${path}`, {
    ...init,
    headers: {
      'Content-Type': 'application/json',
      ...init?.headers,
    },
  })
  if (!res.ok) {
    let message = `Request failed: ${res.status}`
    const raw = await res.text()
    if (raw) {
      try {
        const body = JSON.parse(raw) as { error?: string }
        if (body.error) {
          message = body.error
        } else {
          message = raw
        }
      } catch {
        message = raw
      }
    }
    throw new Error(message)
  }
  return res.json() as Promise<T>
}

export const api = {
  createProject: (prompt: string) =>
    request<CreateProjectResponse>('/api/projects', {
      method: 'POST',
      body: JSON.stringify({ prompt }),
    }),

  getProject: (id: string) => request<ProjectDto>(`/api/projects/${id}`),

  startGeneration: (projectId: string) =>
    request<JobResponse>(`/api/projects/${projectId}/generate`, {
      method: 'POST',
      body: JSON.stringify({}),
    }),

  regenerateSection: (projectId: string, section: string) =>
    request<JobResponse>(`/api/projects/${projectId}/regenerate/${section}`, {
      method: 'POST',
      body: JSON.stringify({}),
    }),
}

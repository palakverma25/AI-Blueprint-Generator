export type ProjectStatus = 'pending' | 'running' | 'completed' | 'failed'

export type ProjectDto = {
  id: string
  prompt: string
  status: ProjectStatus
  error: string | null
  features: unknown | null
  architecture: unknown | null
  dbSchema: unknown | null
  apis: unknown | null
  frontend: unknown | null
  createdAt: string
  updatedAt: string
}

export type CreateProjectResponse = {
  id: string
}

export type JobResponse = {
  jobId: string
}

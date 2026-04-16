import { useMutation } from '@tanstack/react-query'
import { useState } from 'react'
import { useNavigate } from 'react-router-dom'

import { api } from '@/api/client'
import { PromptForm } from '@/components/features/blueprint'
import { AppShell } from '@/components/layout/AppShell'
import { PageHeader } from '@/components/ui'

export function HomePage() {
  const [prompt, setPrompt] = useState('')
  const navigate = useNavigate()

  const generate = useMutation({
    mutationFn: async (text: string) => {
      const { id } = await api.createProject(text)
      await api.startGeneration(id)
      return id
    },
    onSuccess: (id) => {
      navigate(`/project/${id}`)
    },
  })

  return (
    <AppShell>
      <div className="mx-auto max-w-3xl space-y-8">
        <PageHeader
          title="Turn an idea into a blueprint"
          description="A multi-step LLM pipeline produces intent, architecture, database design, APIs, and a frontend outline. Start the Rust backend with Postgres and OPENAI_API_KEY configured."
        />
        <PromptForm
          value={prompt}
          onChange={setPrompt}
          onSubmit={() => generate.mutate(prompt.trim())}
          isLoading={generate.isPending}
          error={generate.error instanceof Error ? generate.error.message : null}
        />
      </div>
    </AppShell>
  )
}

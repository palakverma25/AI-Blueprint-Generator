import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import { Navigate, useNavigate, useParams } from 'react-router-dom'

import { api } from '@/api/client'
import { BlueprintTabs } from '@/components/features/blueprint'
import { AppShell } from '@/components/layout/AppShell'
import { Button, ErrorAlert, PageHeader, Spinner } from '@/components/ui'
import { useProjectQuery } from '@/hooks/useProjectQuery'
import type { RegenerateSection } from '@/types/blueprint'

export function ProjectPage() {
  const { projectId } = useParams()
  const navigate = useNavigate()
  const queryClient = useQueryClient()
  const { data, isLoading, isError, error, refetch } = useProjectQuery(projectId)

  const [regeneratingSection, setRegeneratingSection] =
    useState<RegenerateSection | null>(null)

  const regenerate = useMutation({
    mutationFn: (section: RegenerateSection) =>
      api.regenerateSection(projectId!, section),
    onMutate: (section) => setRegeneratingSection(section),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['project', projectId] })
    },
    onSettled: () => setRegeneratingSection(null),
  })

  if (!projectId) {
    return <Navigate to="/" replace />
  }

  if (isLoading) {
    return (
      <AppShell>
        <div className="flex flex-col items-center justify-center gap-4 py-24 text-zinc-400">
          <Spinner />
          <p className="text-sm">Loading project…</p>
        </div>
      </AppShell>
    )
  }

  if (isError || !data) {
    return (
      <AppShell>
        <div className="mx-auto max-w-lg space-y-4">
          <ErrorAlert title="Could not load project">
            {error instanceof Error ? error.message : 'Unknown error'}
          </ErrorAlert>
          <Button type="button" variant="secondary" onClick={() => navigate('/')}>
            Back home
          </Button>
          <Button type="button" onClick={() => void refetch()}>
            Retry
          </Button>
        </div>
      </AppShell>
    )
  }

  const busy = data.status === 'pending' || data.status === 'running'

  return (
    <AppShell>
      <div className="space-y-8">
        <PageHeader
          title={`Project · ${data.id.slice(0, 8)}…`}
          description={data.prompt}
          action={
            <Button
              type="button"
              variant="secondary"
              className="hidden sm:inline-flex"
              onClick={() => navigate('/')}
            >
              New prompt
            </Button>
          }
        />

        {data.status === 'failed' && data.error ? (
          <ErrorAlert title="Generation failed">{data.error}</ErrorAlert>
        ) : null}

        {busy ? (
          <div className="flex items-center gap-3 rounded-lg border border-zinc-800 bg-zinc-900/50 px-4 py-3 text-sm text-zinc-300">
            <Spinner className="!size-5" />
            <span>Generating blueprint… This page refreshes every few seconds.</span>
          </div>
        ) : null}

        <BlueprintTabs
          project={data}
          onRegenerate={(section) => regenerate.mutate(section)}
          regeneratePending={regenerate.isPending}
          regeneratingSection={
            regenerate.isPending ? regeneratingSection : null
          }
        />

        <div className="sm:hidden">
          <Button
            type="button"
            variant="secondary"
            className="w-full"
            onClick={() => navigate('/')}
          >
            New prompt
          </Button>
        </div>
      </div>
    </AppShell>
  )
}

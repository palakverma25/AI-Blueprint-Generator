import type { ReactNode } from 'react'

import { Button } from '@/components/ui/Button'
import { useClipboard } from '@/hooks/useClipboard'
import { cn } from '@/lib/cn'

type SectionPanelProps = {
  title: string
  description?: string
  children: ReactNode
  rawText?: string
  className?: string
  onRegenerate?: () => void
  regenerateDisabled?: boolean
  isRegenerating?: boolean
}

export function SectionPanel({
  title,
  description,
  children,
  rawText,
  className,
  onRegenerate,
  regenerateDisabled,
  isRegenerating,
}: SectionPanelProps) {
  const { copy, copied } = useClipboard()

  return (
    <section
      className={cn(
        'overflow-hidden rounded-xl border border-zinc-800 bg-zinc-900/40',
        className,
      )}
    >
      <div className="flex flex-wrap items-start justify-between gap-3 border-b border-zinc-800 px-4 py-3 sm:px-5">
        <div>
          <h3 className="text-sm font-semibold text-zinc-100">{title}</h3>
          {description ? (
            <p className="mt-0.5 text-xs text-zinc-500">{description}</p>
          ) : null}
        </div>
        <div className="flex flex-wrap items-center gap-2">
          {onRegenerate ? (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              onClick={onRegenerate}
              disabled={regenerateDisabled}
              isLoading={isRegenerating}
            >
              Regenerate
            </Button>
          ) : null}
          {rawText ? (
            <Button
              type="button"
              variant="secondary"
              size="sm"
              onClick={() => void copy(rawText)}
            >
              {copied ? 'Copied' : 'Copy'}
            </Button>
          ) : null}
        </div>
      </div>
      <div className="max-h-[min(70vh,560px)] overflow-auto p-4 sm:p-5">{children}</div>
    </section>
  )
}

import { cn } from '@/lib/cn'

type SpinnerProps = {
  className?: string
  label?: string
}

export function Spinner({ className, label = 'Loading' }: SpinnerProps) {
  return (
    <span
      role="status"
      aria-label={label}
      className={cn('inline-flex items-center justify-center', className)}
    >
      <span
        className="size-8 animate-spin rounded-full border-2 border-zinc-600 border-t-violet-400"
        aria-hidden
      />
    </span>
  )
}

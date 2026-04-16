import type { ReactNode } from 'react'

import { cn } from '@/lib/cn'

type ErrorAlertProps = {
  title?: string
  children: ReactNode
  className?: string
}

export function ErrorAlert({
  title = 'Something went wrong',
  children,
  className,
}: ErrorAlertProps) {
  return (
    <div
      role="alert"
      className={cn(
        'rounded-lg border border-red-900/80 bg-red-950/40 px-4 py-3 text-sm text-red-200',
        className,
      )}
    >
      <p className="font-medium text-red-100">{title}</p>
      <div className="mt-1 text-red-200/90">{children}</div>
    </div>
  )
}

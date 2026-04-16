import type { ReactNode } from 'react'
import { Link } from 'react-router-dom'

import { cn } from '@/lib/cn'

import { Container } from './Container'

type AppShellProps = {
  children: ReactNode
  className?: string
}

export function AppShell({ children, className }: AppShellProps) {
  return (
    <div className={cn('flex min-h-dvh flex-col bg-zinc-950 text-zinc-100', className)}>
      <header className="border-b border-zinc-800/80 bg-zinc-950/90 backdrop-blur">
        <Container className="flex h-14 items-center justify-between gap-4">
          <Link
            to="/"
            className="text-sm font-semibold tracking-tight text-zinc-100 hover:text-violet-300"
          >
            Blueprint Studio
          </Link>
          <nav className="flex items-center gap-4 text-sm text-zinc-400">
            <Link to="/" className="hover:text-zinc-200">
              New project
            </Link>
          </nav>
        </Container>
      </header>
      <main className="flex-1 py-8 sm:py-10">
        <Container>{children}</Container>
      </main>
      <footer className="border-t border-zinc-800/80 py-6 text-center text-xs text-zinc-500">
        AI blueprint generator — React + Rust stack
      </footer>
    </div>
  )
}

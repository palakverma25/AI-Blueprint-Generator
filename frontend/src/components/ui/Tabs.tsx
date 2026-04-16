import {
  createContext,
  useCallback,
  useContext,
  useId,
  useMemo,
  useState,
  type HTMLAttributes,
  type ReactNode,
} from 'react'

import { cn } from '@/lib/cn'

type TabsContextValue = {
  value: string
  setValue: (id: string) => void
  baseId: string
}

const TabsContext = createContext<TabsContextValue | null>(null)

function useTabsContext() {
  const ctx = useContext(TabsContext)
  if (!ctx) throw new Error('Tabs components must be used within <Tabs>')
  return ctx
}

type TabsProps = {
  defaultValue: string
  value?: string
  onValueChange?: (value: string) => void
  children: ReactNode
  className?: string
}

export function Tabs({
  defaultValue,
  value: controlledValue,
  onValueChange,
  children,
  className,
}: TabsProps) {
  const baseId = useId()
  const [uncontrolled, setUncontrolled] = useState(defaultValue)

  const value = controlledValue ?? uncontrolled
  const setValue = useCallback(
    (next: string) => {
      if (controlledValue === undefined) setUncontrolled(next)
      onValueChange?.(next)
    },
    [controlledValue, onValueChange],
  )

  const ctx = useMemo(
    () => ({ value, setValue, baseId }),
    [value, setValue, baseId],
  )

  return (
    <TabsContext.Provider value={ctx}>
      <div className={cn('flex flex-col gap-4', className)}>{children}</div>
    </TabsContext.Provider>
  )
}

type TabListProps = HTMLAttributes<HTMLDivElement>

export function TabList({ className, ...props }: TabListProps) {
  return (
    <div
      role="tablist"
      className={cn(
        'flex flex-wrap gap-1 rounded-lg border border-zinc-800 bg-zinc-950/80 p-1',
        className,
      )}
      {...props}
    />
  )
}

type TabTriggerProps = {
  value: string
  children: ReactNode
  className?: string
}

export function TabTrigger({ value, children, className }: TabTriggerProps) {
  const { value: active, setValue, baseId } = useTabsContext()
  const selected = active === value
  const tabId = `${baseId}-tab-${value}`
  const panelId = `${baseId}-panel-${value}`

  return (
    <button
      type="button"
      role="tab"
      id={tabId}
      aria-selected={selected}
      aria-controls={panelId}
      tabIndex={selected ? 0 : -1}
      onClick={() => setValue(value)}
      className={cn(
        'rounded-md px-3 py-2 text-sm font-medium transition-colors',
        selected
          ? 'bg-zinc-800 text-zinc-50 shadow-sm'
          : 'text-zinc-400 hover:bg-zinc-900 hover:text-zinc-200',
        className,
      )}
    >
      {children}
    </button>
  )
}

type TabPanelProps = {
  value: string
  children: ReactNode
  className?: string
}

export function TabPanel({ value, children, className }: TabPanelProps) {
  const { value: active, baseId } = useTabsContext()
  const selected = active === value
  const tabId = `${baseId}-tab-${value}`
  const panelId = `${baseId}-panel-${value}`

  return (
    <div
      role="tabpanel"
      id={panelId}
      aria-labelledby={tabId}
      hidden={!selected}
      className={cn(!selected && 'hidden', className)}
    >
      {children}
    </div>
  )
}

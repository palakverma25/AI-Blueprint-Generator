import type { FormEvent } from 'react'

import {
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  ErrorAlert,
  Textarea,
} from '@/components/ui'

type PromptFormProps = {
  value: string
  onChange: (value: string) => void
  onSubmit: () => void
  isLoading?: boolean
  error?: string | null
  placeholder?: string
}

export function PromptForm({
  value,
  onChange,
  onSubmit,
  isLoading,
  error,
  placeholder = 'Describe the app you want to design — e.g. a food delivery service with real-time order tracking and payments.',
}: PromptFormProps) {
  function handleSubmit(e: FormEvent) {
    e.preventDefault()
    onSubmit()
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Describe your product</CardTitle>
        <CardDescription>
          The more specific you are about users, features, and constraints, the better the
          blueprint.
        </CardDescription>
      </CardHeader>
      <CardContent>
        <form className="space-y-4" onSubmit={handleSubmit}>
          <Textarea
            value={value}
            onChange={(e) => onChange(e.target.value)}
            placeholder={placeholder}
            disabled={isLoading}
            aria-label="Product description"
            rows={6}
          />
          {error ? <ErrorAlert>{error}</ErrorAlert> : null}
          <div className="flex justify-end">
            <Button type="submit" isLoading={isLoading} disabled={!value.trim()}>
              Generate blueprint
            </Button>
          </div>
        </form>
      </CardContent>
    </Card>
  )
}

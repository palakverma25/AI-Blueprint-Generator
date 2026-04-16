import Editor from '@monaco-editor/react'

import { stringifyUnknown } from '@/lib/format-json'

type JsonMonacoProps = {
  value: unknown
  height?: string
  language?: 'json' | 'sql'
}

export function JsonMonaco({
  value,
  height = '420px',
  language = 'json',
}: JsonMonacoProps) {
  const text = stringifyUnknown(value)

  return (
    <div className="overflow-hidden rounded-lg border border-zinc-800">
      <Editor
        height={height}
        language={language}
        theme="vs-dark"
        value={text}
        options={{
          readOnly: true,
          minimap: { enabled: false },
          fontSize: 13,
          wordWrap: 'on',
          scrollBeyondLastLine: false,
          automaticLayout: true,
        }}
      />
    </div>
  )
}

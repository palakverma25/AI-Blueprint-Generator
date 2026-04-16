export function stringifyUnknown(value: unknown): string {
  if (value == null) return '// (empty — run generate when the backend is ready)'
  if (typeof value === 'string') return value
  try {
    return JSON.stringify(value, null, 2)
  } catch {
    return String(value)
  }
}

/** API section path segment for `POST .../regenerate/:section` */
export type RegenerateSection =
  | 'features'
  | 'architecture'
  | 'db_schema'
  | 'apis'
  | 'frontend'

export type BlueprintTabId = 'features' | 'architecture' | 'dbSchema' | 'apis' | 'frontend'

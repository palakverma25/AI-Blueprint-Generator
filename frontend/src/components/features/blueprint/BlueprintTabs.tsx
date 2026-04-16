import { TabList, TabPanel, Tabs, TabTrigger } from '@/components/ui'
import type { ProjectDto } from '@/types/api'
import type { BlueprintTabId, RegenerateSection } from '@/types/blueprint'

import { ArchitectureGraph } from './ArchitectureGraph'
import { JsonMonaco } from './JsonMonaco'
import { SectionPanel } from './SectionPanel'

const TABS: {
  id: BlueprintTabId
  label: string
  title: string
  description: string
  regenerate: RegenerateSection
  pick: (p: ProjectDto) => unknown
}[] = [
  {
    id: 'features',
    label: 'Features',
    title: 'Intent & features',
    description: 'Entities, product features, and non-functional hints.',
    regenerate: 'features',
    pick: (p) => p.features,
  },
  {
    id: 'architecture',
    label: 'Architecture',
    title: 'System architecture',
    description: 'Services, data stores, and integration boundaries.',
    regenerate: 'architecture',
    pick: (p) => p.architecture,
  },
  {
    id: 'dbSchema',
    label: 'Database',
    title: 'Database schema',
    description: 'Normalized tables and relationships.',
    regenerate: 'db_schema',
    pick: (p) => p.dbSchema,
  },
  {
    id: 'apis',
    label: 'APIs',
    title: 'API surface',
    description: 'REST resources and operations.',
    regenerate: 'apis',
    pick: (p) => p.apis,
  },
  {
    id: 'frontend',
    label: 'Frontend',
    title: 'Frontend plan',
    description: 'Routes, components, and client state.',
    regenerate: 'frontend',
    pick: (p) => p.frontend,
  },
]

type BlueprintTabsProps = {
  project: ProjectDto
  onRegenerate?: (section: RegenerateSection) => void
  regeneratePending?: boolean
  regeneratingSection?: RegenerateSection | null
}

export function BlueprintTabs({
  project,
  onRegenerate,
  regeneratePending,
  regeneratingSection,
}: BlueprintTabsProps) {
  return (
    <Tabs defaultValue="features" className="w-full">
      <TabList className="w-full overflow-x-auto">
        {TABS.map((tab) => (
          <TabTrigger key={tab.id} value={tab.id}>
            {tab.label}
          </TabTrigger>
        ))}
      </TabList>
      {TABS.map((tab) => {
        const value = tab.pick(project)
        const rawText =
          value == null ? '' : typeof value === 'string' ? value : JSON.stringify(value, null, 2)

        return (
          <TabPanel key={tab.id} value={tab.id}>
            <div className="space-y-4">
              {tab.id === 'architecture' ? <ArchitectureGraph architecture={value} /> : null}
              <SectionPanel
                title={tab.title}
                description={tab.description}
                rawText={rawText}
                onRegenerate={
                  onRegenerate
                    ? () => {
                        onRegenerate(tab.regenerate)
                      }
                    : undefined
                }
                regenerateDisabled={Boolean(
                  regeneratePending && regeneratingSection !== tab.regenerate,
                )}
                isRegenerating={
                  Boolean(regeneratePending) &&
                  regeneratingSection === tab.regenerate
                }
              >
                <JsonMonaco value={value} language="json" />
              </SectionPanel>
            </div>
          </TabPanel>
        )
      })}
    </Tabs>
  )
}

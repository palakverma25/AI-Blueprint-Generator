import { useMemo } from 'react'
import {
  Background,
  Controls,
  MiniMap,
  ReactFlow,
  ReactFlowProvider,
  type Edge,
  type Node,
} from '@xyflow/react'

import '@xyflow/react/dist/style.css'

type ArchitectureGraphProps = {
  architecture: unknown
}

function buildGraph(architecture: unknown): { nodes: Node[]; edges: Edge[] } {
  const nodes: Node[] = []
  const edges: Edge[] = []

  if (!architecture || typeof architecture !== 'object') {
    nodes.push({
      id: 'empty',
      position: { x: 0, y: 0 },
      data: { label: 'No architecture JSON yet' },
    })
    return { nodes, edges }
  }

  const a = architecture as Record<string, unknown>
  const services = Array.isArray(a.services) ? a.services : []

  if (services.length === 0) {
    nodes.push({
      id: 'no-services',
      position: { x: 120, y: 40 },
      data: { label: 'Add services in architecture JSON' },
    })
  }

  services.forEach((svc, i) => {
    let label = `Service ${i + 1}`
    if (svc && typeof svc === 'object' && 'name' in svc) {
      label = String((svc as { name: unknown }).name)
    }
    nodes.push({
      id: `svc-${i}`,
      position: { x: 40 + i * 160, y: 20 },
      data: { label },
    })
  })

  const ds = a.data_stores
  let dbLabel = 'Database'
  if (ds && typeof ds === 'object') {
    const primary = (ds as { primary?: unknown }).primary
    if (primary != null) dbLabel = String(primary)
  }

  nodes.push({
    id: 'data-store',
    position: { x: 120, y: 200 },
    data: { label: dbLabel },
  })

  if (services.length > 0) {
    services.forEach((_, i) => {
      edges.push({
        id: `e-${i}`,
        source: `svc-${i}`,
        target: 'data-store',
      })
    })
  }

  const cache = ds && typeof ds === 'object' ? (ds as { cache?: unknown }).cache : null
  if (cache != null && String(cache) !== 'null') {
    nodes.push({
      id: 'cache',
      position: { x: 360, y: 200 },
      data: { label: `Cache · ${String(cache)}` },
    })
    if (services.length > 0) {
      edges.push({
        id: 'e-cache',
        source: 'svc-0',
        target: 'cache',
      })
    }
  }

  return { nodes, edges }
}

export function ArchitectureGraph({ architecture }: ArchitectureGraphProps) {
  const { nodes, edges } = useMemo(() => buildGraph(architecture), [architecture])

  return (
    <div className="h-[360px] w-full rounded-lg border border-zinc-800 bg-zinc-950">
      <ReactFlowProvider>
        <ReactFlow
          nodes={nodes}
          edges={edges}
          fitView
          proOptions={{ hideAttribution: true }}
        >
          <MiniMap pannable zoomable className="!bg-zinc-900" />
          <Controls className="!bg-zinc-900 !border-zinc-700" />
          <Background gap={16} color="#27272a" />
        </ReactFlow>
      </ReactFlowProvider>
    </div>
  )
}

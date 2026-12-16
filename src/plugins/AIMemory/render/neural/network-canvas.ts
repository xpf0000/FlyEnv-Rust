import type { CanvasRenderingContext2D as Context } from 'nsh'
import type { CameraPoint as V } from './camera'
import { glow, trace } from './entity-canvas'
import type { NeuralNode } from './model'
import { clamp, rotation, type Orbit, type Project, type Screen } from './projection'

function hubRing(hub: NeuralNode, layer: number) {
  const r = hub.size * (0.24 + layer * 0.1)
  const arc = Math.PI * (layer === 0 ? 1.68 : 1.25)
  const turn = rotation(0.45 + hub.category * 0.13, hub.category * 0.57, layer * 0.8)
  return Array.from({ length: 73 }, (_, i) => {
    const angle = hub.category * 0.73 + layer * 1.4 + (i / 72) * arc
    return turn([Math.cos(angle) * r, Math.sin(angle) * r, 0]).map((v, j) => v + hub.position[j]) as V
  })
}

export function createNetwork(orbit: Orbit) {
  const { nodes, edges } = orbit.model
  const hubs = nodes
    .filter((n) => n.kind === 'category')
    .map((hub) => ({
      hub,
      rings: [hubRing(hub, 0), hubRing(hub, 1)],
      label:
        hub.label + '  ' + nodes.filter((n) => n.kind === 'memory' && n.category === hub.category).length
    }))
  const membership = edges
    .filter((e) => e.kind === 'membership')
    .map(({ source, target, strength }, i) => {
      const a = nodes[source].position,
        b = nodes[target].position
      const dx = b[0] - a[0],
        dy = b[1] - a[1],
        dz = b[2] - a[2]
      const length = Math.max(0.001, Math.hypot(dx, dy, dz)),
        curve = (i % 2 === 0 ? 1 : -1) * strength * 0.55
      return {
        source,
        target,
        path: [
          a,
          [
            a[0] + dx / 2 - (dz / length) * curve,
            a[1] + dy / 2 + curve * 0.24,
            a[2] + dz / 2 + (dx / length) * curve
          ],
          b
        ] as V[]
      }
    })
  const semantic = edges.filter((e) => e.kind === 'semantic')

  return (ctx: Context, project: Project, points: Screen[], selected: number, reduced: boolean) => {
    const time = orbit.seconds,
      focus = nodes[orbit.index],
      color = '#ffbd49'
    ctx.lineWidth = 0.5
    for (const { source, target, path } of membership) {
      const active = selected === source || selected === target
      const weight = !focus || active ? 1 : focus.category === source ? 0.8 : 0.07
      trace(ctx, path, project, focus ? nodes[source].color : color, weight * 0.085, 0.5)
    }
    semantic.forEach(({ source, target, strength }, i) => {
      const a = points[source],
        b = points[target]
      if (!a.scale || !b.scale) return
      const from = nodes[source],
        to = nodes[target]
      const direct = Number(from.category === focus?.category) + Number(to.category === focus?.category)
      const weight =
        !focus || selected === source || selected === target || direct === 2 ? 1 : direct ? 0.32 : 0.07
      const tint = focus ? from.color : color
      ctx.strokeStyle = tint
      ctx.globalAlpha = weight * 0.15
      ctx.beginPath()
      ctx.moveTo(a.x, a.y)
      ctx.lineTo(b.x, b.y)
      ctx.stroke()
      if (reduced) return
      const fraction = (time * (0.055 + strength * 0.08) + i * 0.61803398875) % 1
      const p = project(from.position.map((x, j) => x + (to.position[j] - x) * fraction) as V)
      if (!p.scale) return
      ctx.fillStyle = tint
      ctx.globalAlpha = weight * 0.45
      ctx.fillRect(p.x - 0.48, p.y - 0.48, 0.96, 0.96)
    })
    // Focus uses every true topic/tag neighbor, even where the overview was sampled.
    if (nodes[selected]?.kind === 'memory' && points[selected].scale) {
      const start = points[selected]
      ctx.globalAlpha = 0.9
      ctx.strokeStyle = nodes[selected].color
      ctx.beginPath()
      for (const i of orbit.neighbors)
        if (i !== selected && points[i].scale) {
          ctx.moveTo(start.x, start.y)
          ctx.lineTo(points[i].x, points[i].y)
        }
      ctx.stroke()
    }
    for (const { hub, rings } of hubs) {
      const p = points[hub.category],
        active = hub === focus
      const weight = focus ? (active ? 0.8 : 0.03) : 1
      rings.forEach((ring, i) =>
        trace(ctx, ring, project, focus ? hub.color : '#e7b957', (i === 0 ? 0.2 : 0.1) * weight, 0.5)
      )
      glow(
        ctx,
        p,
        p.scale * hub.size * (active ? 0.45 : 0.31),
        hub.color,
        !focus ? 0.12 : active ? 0.58 : 0.015
      )
    }
    nodes.forEach((node, i) => {
      const hub = node.kind === 'category',
        phase = i * 2.399963 + node.category * 0.37
      const [x, y, z] = node.position,
        d = hub ? 0.018 : 0.05
      const p = reduced
        ? points[i]
        : project([
            x + Math.sin(time * 0.43 + phase) * d,
            y + Math.cos(time * 0.37 + phase * 1.31) * d,
            z + Math.sin(time * 0.29 + phase * 0.73) * d
          ])
      if (!p.scale || p.x < -32 || p.y < -32 || p.x > orbit.width + 32 || p.y > orbit.height + 32) return
      const weight =
        !focus || focus === node || (focus.kind === 'category' && focus.category === node.category)
          ? 1
          : orbit.neighbors.has(i)
            ? 0.55
            : 0.12
      const depth = clamp((p.depth - 18) / 34)
      const alpha =
        weight *
        (node.inactive ? 0.36 : 1) *
        (1 - 0.7 * depth * depth * (3 - 2 * depth)) *
        (focus ? 1 : 0.54)
      const radius = clamp(
        (node.size * (focus ? 1 : 0.82) * (i === selected ? 1.48 : 1) * 77.5) / p.depth,
        0.5,
        11
      )
      const tint = focus || hub ? node.color : color
      glow(ctx, p, radius, tint, alpha)
      if (i === selected) glow(ctx, p, radius * 2, tint, alpha * 0.4)
    })
    ctx.font = '10px Menlo'
    ctx.textAlign = 'center'
    ctx.textBaseline = 'bottom'
    for (const { hub, label } of hubs) {
      if (focus && focus.category !== hub.category) continue
      const p = points[hub.category]
      if (!p.scale || p.x < 0 || p.x > orbit.width || p.y < 0 || p.y > orbit.height) continue
      ctx.globalAlpha = focus ? 0.94 : 0.48
      ctx.fillStyle = focus ? hub.color : '#c9a86a'
      ctx.fillText(label, p.x, p.y - 22)
    }
  }
}

// NSH counterpart to neural/{entity-scene,outer-arc-layer,circuit-field}.ts.
// Perspective, carriers, speed and phase come from the original models. Quartz
// additive strokes and layered gradients stand in for shader ribbons and bloom.
import type { CanvasRenderingContext2D as Context } from 'nsh'
import type { CameraPoint as V } from './camera'
import { buildCircuitField, createPathMetrics, samplePathByDistance } from './circuit-field'
import { buildEntityModel } from './entity-model'
import type { NeuralModel } from './model'
import { createOuterArcState, createOuterSlots, sampleOuterArc, writeOuterPoint } from './outer-arc-model'
import { clamp, rotation, type Project, type Screen } from './projection'

export function glow(ctx: Context, p: Screen, radius: number, color: string, alpha: number) {
  if (!p.scale || alpha < 0.002 || radius < 0.25) return
  const { x, y } = p
  const brush = ctx.createRadialGradient(x, y, 0, x, y, radius)
  brush.addColorStop(0, '#ffffff')
  brush.addColorStop(0.12, color)
  brush.addColorStop(0.46, color + '48')
  brush.addColorStop(1, color + '00')
  ctx.globalAlpha = clamp(alpha)
  ctx.fillStyle = brush
  ctx.fillRect(x - radius, y - radius, radius * 2, radius * 2)
}

export function trace(
  ctx: Context,
  points: V[],
  project: Project,
  color: string,
  alpha: number,
  width: number
) {
  if (alpha < 0.002) return
  ctx.strokeStyle = color
  ctx.globalAlpha = clamp(alpha)
  ctx.lineWidth = width
  ctx.beginPath()
  let connected = false
  for (const point of points) {
    const p = project(point)
    if (p.scale) {
      if (connected) ctx.lineTo(p.x, p.y)
      else ctx.moveTo(p.x, p.y)
    }
    connected = !!p.scale
  }
  ctx.stroke()
}

function backgroundStars(radius: number) {
  return Array.from({ length: 96 }, (_, i) => {
    const a = Math.abs(Math.sin(i * 12.9898 + 0.37) * 43758.5453) % 1
    const b = Math.abs(Math.sin(i * 39.3467 + 2.11) * 24634.6345) % 1
    const c = Math.abs(Math.sin(i * 73.1563 + 4.73) * 56445.2341) % 1
    const azimuth = a * Math.PI * 2,
      elevation = Math.acos(b * 2 - 1),
      distance = radius * (1.05 + c * 0.85)
    return {
      position: [
        Math.sin(elevation) * Math.cos(azimuth) * distance,
        Math.cos(elevation) * distance * 0.72,
        Math.sin(elevation) * Math.sin(azimuth) * distance
      ] as V,
      size: 0.34 + b * 0.42
    }
  })
}

export function createEntity(model: NeuralModel) {
  // Geometry only depends on the eight category hubs, never the user's records.
  const entity = buildEntityModel(model)
  const stars = backgroundStars(entity.bounds.radius)
  const field = buildCircuitField(model)
  const slots = createOuterSlots(0x7a11ce, entity.outerTracks)
  const state = createOuterArcState(),
    scratch = new Float32Array(3)
  const flows = entity.flows.map((flow) => ({ flow, metrics: createPathMetrics(flow.points) }))
  // The two narrow return lanes merge at normal viewing distances. Preserve
  // every lane for stills and close inspection. LOD never affects the graph.
  const movingField = field.paths.filter((path) => !path.parallel)
  const movingArc = entity.arcs.map((arc) => arc.points.filter((_, i) => i % 2 === 0))
  const movingFibers = entity.fibers.map((line) => line.points.filter((_, i) => i % 3 === 0))
  function exterior(ctx: Context, project: Project, time: number, visibility: number) {
    for (const slot of slots) {
      sampleOuterArc(slot, time, state)
      if (state.alpha <= 0) continue
      const strength = state.alpha * state.energy * visibility
      for (let strand = 0; strand < 8; strand++) {
        const path: V[] = []
        const n = Math.ceil(112 * state.length) + 2
        for (let j = 0; j <= n; j++) {
          const progress = state.head - state.direction * state.length * (1 - j / n)
          writeOuterPoint(
            slot.track,
            progress,
            (strand / 7 - 0.5) * slot.track.width,
            Math.sin(strand * 1.7) * 0.028,
            scratch,
            0
          )
          path.push([scratch[0], scratch[1], scratch[2]])
        }
        const rail = strand === 0 || strand === 7
        trace(
          ctx,
          path,
          project,
          rail ? '#ffd774' : '#f7b338',
          strength * (rail ? 0.44 : 0.23),
          rail ? 0.75 : 0.44
        )
        if (rail) glow(ctx, project(path[n]), 10, '#ffab32', strength * 0.36)
      }
    }
  }
  function paint(
    ctx: Context,
    root: (p: V, factor?: number) => Screen,
    time: number,
    visibility: number,
    reduced: boolean
  ) {
    const scale = 1 + Math.sin(time * 0.82) * 0.018
    const project: Project = (point) => root(point, scale)
    const groups = [
      rotation(0.35 + Math.sin(time * 0.17) * 0.12, time * 0.24, 0.1 + time * 0.04),
      rotation(1.15 - time * 0.18, 0.6 + Math.sin(time * 0.13) * 0.2, 0.8 + time * 0.1),
      rotation(0.7 + Math.sin(time * 0.11) * 0.16, -0.85 + time * 0.14, 1.3 - time * 0.2)
    ].map((turn) => (point: V) => project(turn(point)))
    const center = project([0, 0, 0])
    for (const star of stars) {
      const p = root(star.position)
      if (!p.scale) continue
      const r = clamp((18 * star.size) / p.depth, 0.37, 1.8)
      ctx.fillStyle = '#7dd3fc'
      ctx.globalAlpha = 0.24
      ctx.fillRect(p.x - r, p.y - r, r * 2, r * 2)
    }
    glow(ctx, center, Math.min(260, 7 * center.scale), '#ff9900', 0.18 * visibility)
    glow(ctx, center, Math.min(72, 2.5 * center.scale), '#ffcb52', 0.54 * visibility)
    exterior(ctx, project, time, visibility)
    const detailed = reduced || center.scale > 36
    const flashes: Screen[] = []
    for (const line of detailed ? field.paths : movingField) {
      const pulse = 0.72 + 0.28 * Math.sin(time * 0.7 + line.phase)
      const first = project(line.points[0])
      const light = clamp(0.76 + ((center.depth - first.depth) / field.radius) * 0.43, 0.32, 1)
      const bus = line.energy > 1.45
      // Approximate additive bloom when adjacent lanes converge in projection.
      if (line.rail && visibility > 0.12) {
        for (let i = 0; i < line.points.length; i += 2) {
          const p = project(line.points[i])
          const rim = clamp(1 - Math.abs((center.depth - p.depth) / 8 - 8 / center.depth) * 3)
          if (rim < 0.1) continue
          glow(ctx, p, 11, '#ffb331', visibility * rim * 0.46)
          if (i % 4 === 0) glow(ctx, p, 41, '#ff991c', visibility * rim * 0.14)
        }
      }
      trace(
        ctx,
        line.points,
        project,
        line.color,
        pulse * light * visibility * line.energy * 0.82,
        bus ? 0.76 : detailed ? 0.42 : 0.53
      )
      if (line.parallel || visibility < 0.1) continue
      for (let i = 1; i < line.points.length; i += 2) {
        const glint = Math.sin((line.phase + i) * 5.7 + time * 0.65)
        if (glint < 0.77) continue
        const p = project(line.points[i])
        if (p.scale) flashes.push(p)
      }
    }
    ctx.fillStyle = '#ffecad'
    ctx.globalAlpha = visibility * 0.78
    for (const p of flashes) ctx.fillRect(p.x - 0.54, p.y - 0.54, 1.08, 1.08)
    for (const [index, arc] of entity.arcs.entries()) {
      const draw = groups[arc.group] ?? project
      const primary = arc.role === 'primary',
        alpha = visibility * arc.energy
      const path = detailed ? arc.points : movingArc[index]
      trace(
        ctx,
        path,
        draw,
        primary ? '#ffcf66' : arc.color,
        alpha * (primary ? 0.45 : 0.28),
        primary ? 0.9 : 0.47
      )
      if (primary) {
        trace(ctx, path, draw, '#ffb131', alpha * 0.09, 3.2)
        glow(ctx, draw(arc.points[14]), 15, '#ffae2f', alpha * 0.4)
      }
    }
    for (const line of entity.circuits)
      trace(
        ctx,
        line.points,
        groups[line.group] ?? project,
        line.color,
        visibility * line.energy * 0.43,
        0.51
      )
    for (const [i, line] of entity.fibers.entries())
      trace(
        ctx,
        detailed ? line.points : movingFibers[i],
        project,
        line.colors[13],
        visibility * 0.18,
        0.58
      )
    for (const {
      position: [x, y, z],
      size,
      color,
      phase
    } of entity.particles) {
      const d = reduced ? 0 : 0.035
      const p = project([
        x + d * Math.sin(time * 0.51 + phase),
        y + d * Math.cos(time * 0.43 + phase * 1.2),
        z + d * Math.sin(time * 0.37 + phase * 0.7)
      ])
      if (!p.scale) continue
      const r = clamp((size * 24) / p.depth, 0.23, 2.5)
      ctx.fillStyle = color
      ctx.globalAlpha = visibility * 0.58 * (0.82 + (reduced ? 0 : Math.sin(time * 0.9 + phase) * 0.18))
      ctx.fillRect(p.x - r, p.y - r, r * 2, r * 2)
    }
    if (reduced) return
    for (const { flow, metrics } of flows) {
      const draw = groups[flow.group] ?? project
      const heads = flow.system === 'core' ? 2 : 1
      for (let k = 0; k < heads; k++) {
        const travel = (flow.phase + k / heads + time * flow.speed) % 1
        for (let i = 0; i < 9; i++) {
          const t = travel - (i / 8) * 0.035
          const f = flow.closed ? (t + 1) % 1 : clamp(t)
          const { point, segment, blend } = samplePathByDistance(metrics, f)
          const coverage = flow.coverage[segment] * (1 - blend) + flow.coverage[segment + 1] * blend
          const light =
            coverage *
            visibility *
            (1 - i / 9) ** 1.6 *
            (flow.closed ? 1 : clamp(Math.min(f, 1 - f) / 0.08))
          const p = draw(point)
          glow(ctx, p, 5, flow.color, light * 0.38)
          if (i === 0) glow(ctx, p, 29, '#ffa11f', light * 0.21)
        }
      }
    }
  }
  return { paint, radius: entity.bounds.radius }
}

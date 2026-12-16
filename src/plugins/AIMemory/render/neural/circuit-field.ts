// c39c72d neural/circuit-field.ts, with tuple math for the hub frames.
import type { NeuralModel } from './model'
import { cross, unit } from './projection'

type Point = [number, number, number]
export type FieldPath = {
  points: Point[]
  color: string
  energy: number
  category: number
  phase: number
  rail?: boolean
  parallel?: boolean
}

export function buildCircuitField(model: NeuralModel) {
  let seed = 0x7176a12
  const random = () => {
    seed = (Math.imul(seed ^ (seed >>> 15), 1 | seed) + 0x6d2b79f5) | 0
    return (seed >>> 0) / 4294967296
  }
  const paths: FieldPath[] = []
  const palette = ['#f7b338', '#e79720', '#ffd270', '#c77316']
  for (let patch = 0; patch < 28; patch++) {
    const longitude = patch * 2.399963
    const latitude = Math.asin(1 - (2 * (patch + 0.5)) / 28)
    const radius = patch % 4 === 0 ? 4.5 + random() * 1.8 : 8 + random() * 1.8
    const turn = random() * Math.PI * 2
    const pointAt = (x: number, y: number, lane = 0): Point => {
      const dx = x * Math.cos(turn) - y * Math.sin(turn)
      const dy = x * Math.sin(turn) + y * Math.cos(turn)
      const lat = latitude + dy
      const rad = radius + lane * 0.028
      return [
        Math.cos(lat) * Math.cos(longitude + dx) * rad,
        Math.sin(lat) * rad,
        Math.cos(lat) * Math.sin(longitude + dx) * rad
      ]
    }
    const phase = random() * 12
    // Shared curved bus rails and attached return branches make a coherent circuit plate.
    for (let rail = 0; rail < 2; rail++) {
      const points: Point[] = []
      for (let j = 0; j <= 20; j++) points.push(pointAt(-0.33 + (j / 20) * 0.66, rail * 0.012))
      paths.push({
        points,
        rail: rail === 0,
        color: '#f5b840',
        energy: 1.6 + random() * 0.3,
        category: -1,
        phase
      })
    }
    for (let circuit = 0; circuit < 30; circuit++) {
      const anchor = -0.25 + ((circuit % 10) / 9) * 0.5
      const row = Math.floor(circuit / 10)
      const direction = circuit % 2 === 0 ? 1 : -1
      const height = direction * (0.045 + row * 0.055 + random() * 0.025)
      const length = (0.055 + random() * 0.13) * (row % 2 === 0 ? 1 : -1)
      const steps = [
        [anchor, 0],
        [anchor, height * 0.4],
        [anchor + length * 0.35, height * 0.4],
        [anchor + length * 0.35, height],
        [anchor + length, height],
        [anchor + length, height * 0.7],
        [anchor + length * 1.14, height * 0.7],
        [anchor + length * 1.14, height * 1.12]
      ]
      const points = steps.map(([x, y]) => pointAt(x, y))
      paths.push({
        points,
        color: palette[Math.floor(random() * palette.length)],
        energy: 0.7 + random() * 0.7,
        category: -1,
        phase: phase + circuit * 0.12
      })
      if (circuit % 3 === 0) {
        for (let lane = 1; lane <= 2; lane++) {
          paths.push({
            points: steps.map(([x, y], i) => pointAt(x, y + (i === 0 ? 0 : lane * 0.007), lane)),
            parallel: true,
            color: '#d89221',
            energy: 0.35 + random() * 0.3,
            category: -1,
            phase: phase + circuit * 0.12
          })
        }
      }
    }
  }
  // A compact processor stack, with open coils and clear gaps rather than a glowing disk.
  for (let layer = 0; layer < 7; layer++) {
    const radius = 0.62 + layer * 0.11
    for (let part = 0; part < 3; part++) {
      const start = (part * Math.PI * 2) / 3 + layer * 0.14
      const length = 1.25 + random() * 0.58
      const points: Point[] = []
      for (let j = 0; j <= 24; j++) {
        const angle = start + (length * j) / 24
        const x = Math.cos(angle) * radius,
          y = Math.sin(angle) * radius,
          z = (layer - 3) * 0.095
        points.push([x, y * Math.cos(0.25) - z * Math.sin(0.25), y * Math.sin(0.25) + z * Math.cos(0.25)])
      }
      paths.push({
        points,
        color: layer % 3 === 0 ? '#ffe6b3' : '#ffc853',
        energy: 1.2 + random() * 0.55,
        category: -1,
        phase: random() * 12
      })
    }
  }
  for (let plane = 0; plane < 2; plane++) {
    for (let coil = 0; coil < 3; coil++) {
      for (let part = 0; part < 2; part++) {
        const points: Point[] = []
        for (let j = 0; j <= 24; j++) {
          const a = part * Math.PI + coil * 0.19 + (j / 24) * 2.45
          const r = 0.9 + coil * 0.12
          points.push(
            plane === 0
              ? [Math.cos(a) * r, coil * 0.045, Math.sin(a) * r]
              : [coil * 0.045, Math.cos(a) * r, Math.sin(a) * r]
          )
        }
        paths.push({
          points,
          color: '#ffd57b',
          energy: 1.15,
          category: -1,
          phase: coil + plane * 4
        })
      }
    }
  }
  for (const hub of model.nodes.filter((node) => node.kind === 'category')) {
    const center = hub.position
    const normal = unit(center)
    const tangent = unit(cross(normal, Math.abs(normal[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0]))
    const side = unit(cross(normal, tangent))
    for (let lane = 0; lane < 12; lane++) {
      const angle = (lane / 12) * Math.PI * 2
      const c = Math.cos(angle),
        s = Math.sin(angle)
      const points: Point[] = []
      for (let j = 0; j < 6; j++) {
        const d = 0.42 + j * 0.22
        const bend = j > 2 ? 0.14 + (lane % 3) * 0.07 : 0
        points.push(
          center.map(
            (v, i) =>
              v +
              tangent[i] * (c * d - s * bend) +
              side[i] * (s * d + c * bend) +
              normal[i] * Math.sin(j * 0.8 + lane) * 0.035
          ) as Point
        )
      }
      paths.push({
        points,
        color: lane % 4 === 0 ? '#ffe0a0' : '#edab35',
        energy: 0.8 + random() * 0.4,
        category: hub.category,
        phase: random() * 12
      })
    }
  }
  return { paths, radius: 11.2 }
}

// Original neural/ribbon.ts distance parameterization (unequal segment lengths).
export type PathMetrics = {
  points: [number, number, number][]
  cumulativeLengths: number[]
  totalLength: number
}

export function createPathMetrics(points: [number, number, number][]): PathMetrics {
  const cumulativeLengths = [0]
  for (let index = 0; index < points.length - 1; index += 1) {
    const length = Math.hypot(
      ...points[index].map((coordinate, axis) => points[index + 1][axis] - coordinate)
    )
    cumulativeLengths.push(cumulativeLengths[index] + length)
  }
  return { points, cumulativeLengths, totalLength: cumulativeLengths.at(-1) ?? 0 }
}

export function samplePathByDistance(metrics: PathMetrics, fraction: number) {
  const distance = Math.min(1, Math.max(0, fraction)) * metrics.totalLength
  let low = 0
  let high = metrics.cumulativeLengths.length - 1
  while (low < high) {
    const middle = Math.ceil((low + high) / 2)
    if (metrics.cumulativeLengths[middle] <= distance) {
      low = middle
    } else {
      high = middle - 1
    }
  }
  const segment = Math.min(low, Math.max(0, metrics.points.length - 2))
  const from = metrics.points[segment] ?? [0, 0, 0]
  const to = metrics.points[segment + 1] ?? from
  const segmentLength = metrics.cumulativeLengths[segment + 1] - metrics.cumulativeLengths[segment] || 1
  const blend = (distance - metrics.cumulativeLengths[segment]) / segmentLength
  return {
    point: from.map((coordinate, axis) => coordinate + (to[axis] - coordinate) * blend) as [
      number,
      number,
      number
    ],
    segment,
    blend
  }
}

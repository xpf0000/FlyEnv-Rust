// c39c72d neural/scene.ts. Camera basis fixed by lookAt(target) and cameraDirection.
// Project on the CPU because NSH Canvas accepts paths in window points.
import {
  calculateCameraBounds,
  calculateFitDistance,
  getCategoryNodeIndices,
  getNodeNeighborhoodIndices,
  type CameraPoint as V
} from './camera'
import type { NeuralModel } from './model'

export function unit([x, y, z]: V): V {
  const length = Math.hypot(x, y, z) || 1
  return [x / length, y / length, z / length]
}
export function cross(a: V, b: V): V {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
const direction = unit([0.16, 0.22, 1])
const right = unit([1, 0, -0.16])
const up = cross(direction, right)
const dot = (a: V, b: V) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const origin: V = [0, 0, 0]
export const clamp = (n: number, min = 0, max = 1) => Math.max(min, Math.min(max, n))

// THREE.Euler default XYZ order. Apply local roll, then yaw, then pitch.
export function rotation(pitch: number, yaw: number, roll = 0) {
  const cx = Math.cos(pitch),
    sx = Math.sin(pitch),
    cy = Math.cos(yaw),
    sy = Math.sin(yaw)
  const cz = Math.cos(roll),
    sz = Math.sin(roll)
  return ([x, y, z]: V): V => {
    const a = cz * x - sz * y,
      b = sz * x + cz * y,
      c = cy * z - sy * a
    return [cy * a + sy * z, cx * b - sx * c, sx * b + cx * c]
  }
}

export type Screen = { x: number; y: number; depth: number; scale: number }
export type Project = (point: V) => Screen

export class Orbit {
  pitch = -0.1
  yaw = 0.16
  seconds = 0
  index = -1
  neighbors = new Set<number>()
  visibility = 1
  width = 0
  height = 0
  private distance = 0
  private target: V = [0, 0, 0]
  private bounds?: ReturnType<typeof calculateCameraBounds>
  private desired = 0
  private home = 0
  private radius: number
  readonly model: NeuralModel
  constructor(model: NeuralModel, radius: number) {
    this.model = model
    const axes = [0, 1, 2].map((i) => model.nodes.map((n) => n.position[i]))
    this.radius = Math.max(radius, Math.hypot(...axes.map((a) => Math.max(...a) - Math.min(...a))) / 2)
  }
  reset() {
    this.pitch = -0.1
    this.yaw = 0.16
    this.focus(-1)
  }
  focus(index: number) {
    this.index = index
    const node = this.model.nodes[index]
    const indices = !node
      ? []
      : node.kind === 'category'
        ? getCategoryNodeIndices(this.model, node.category)
        : getNodeNeighborhoodIndices(this.model, index)
    this.neighbors = new Set(indices)
    this.bounds = node
      ? calculateCameraBounds(indices.map((i) => this.model.nodes[i].position))
      : undefined
    this.fit()
  }
  resize(width: number, height: number) {
    if (width === this.width && height === this.height) return
    this.width = width
    this.height = height
    this.home = calculateFitDistance(this.radius, 42, width, height, 16, 0.96) * 1.1
    this.fit()
    if (!this.distance) this.distance = this.home
  }
  private fit() {
    this.desired = this.bounds
      ? calculateFitDistance(
          Math.max(1.2, this.bounds.radius + 0.45),
          42,
          this.width,
          this.height,
          24,
          1.08
        )
      : this.home
  }
  rotate(dx: number, dy: number) {
    this.yaw += dx * 0.005
    this.pitch = clamp(this.pitch + dy * 0.005, -1.15, 1.15)
  }
  zoom(delta: number) {
    this.desired = clamp(this.desired * Math.exp(delta * 0.001), this.radius * 0.32, this.home * 2.4)
  }
  advance(elapsed: number, reduced: boolean, autoRotate: boolean) {
    const dt = clamp(elapsed, 0, 50)
    if (!reduced) {
      this.seconds += dt * 0.001
      if (autoRotate && this.index < 0) this.yaw += dt * 0.000035
    }
    const visibility = this.index < 0 ? 1 : 0.06
    this.visibility += (visibility - this.visibility) * (reduced ? 1 : 1 - Math.exp(-dt * 0.008))
    const rotate = rotation(this.pitch, this.yaw)
    const center = rotate(this.bounds?.center ?? origin)
    const ease = reduced ? 1 : 1 - Math.exp(-dt * 0.007)
    this.distance += (this.desired - this.distance) * ease
    for (let i = 0; i < 3; i++) this.target[i] += (center[i] - this.target[i]) * ease

    // Fold the root transform into the perspective projection once per frame.
    const x = rotate([1, 0, 0]),
      y = rotate([0, 1, 0]),
      z = rotate([0, 0, 1])
    const transform = (v: V): V => [dot(x, v), dot(y, v), dot(z, v)]
    const r = transform(right),
      u = transform(up),
      d = transform(direction)
    const tx = dot(this.target, right),
      ty = dot(this.target, up),
      tz = this.distance + dot(this.target, direction)
    const cx = this.width / 2,
      cy = this.height / 2,
      focal = cy / Math.tan((21 * Math.PI) / 180)
    return (point: V, factor = 1): Screen => {
      const depth = tz - dot(point, d) * factor
      const scale = depth >= 0.1 && depth <= 320 ? focal / depth : 0
      return {
        x: cx + (dot(point, r) * factor - tx) * scale,
        y: cy - (dot(point, u) * factor - ty) * scale,
        depth,
        scale
      }
    }
  }
  // Raycaster.Points threshold in world units and camera-facing sprite quads.
  pick(points: Screen[], x: number, y: number) {
    if (x < 0 || y < 0 || x > this.width || y > this.height) return -1
    const f = this.height / 2 / Math.tan((21 * Math.PI) / 180)
    const rx = (x - this.width / 2) / f,
      ry = (y - this.height / 2) / f
    const rayLength = Math.hypot(rx, ry, 1)
    let index = -1,
      nearest = Infinity
    points.forEach((p, i) => {
      if (!p.scale) return
      const dx = (p.x - x) / p.scale,
        dy = (p.y - y) / p.scale
      const offset = (rx * dx + ry * dy) / rayLength
      const node = this.model.nodes[i]
      const sprite =
        node.kind === 'category' &&
        Math.max(Math.abs(dx), Math.abs(dy)) <= (node.size * (i === this.index ? 0.9 : 0.62)) / 2
      const point = dx * dx + dy * dy - offset * offset < 0.42 ** 2
      const distance = p.depth * rayLength + (point ? offset : 0)
      if ((point || sprite) && distance < nearest) {
        index = i
        nearest = distance
      }
    })
    return index
  }
}

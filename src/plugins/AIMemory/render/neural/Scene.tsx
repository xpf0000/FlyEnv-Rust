import {
  Canvas,
  cleanup,
  computed,
  effect,
  lifecycle,
  PanResponder,
  reduceMotion,
  signal,
  Text,
  View,
  type Point
} from 'nsh'
import { MEMORY_TYPES, type MemoryType, type SearchHit } from '../../shared'
import { MemoryT as T } from '../lang'
import { buildNeuralData, categoryNodeId, type NeuralData } from './data'
import { createEntity } from './entity-canvas'
import { createNetwork } from './network-canvas'
import { Orbit, type Screen } from './projection'
import type { NeuralNode } from './model'

type Hover = { node: NeuralNode; hit?: SearchHit; left: number; top: number }

export function Scene(p: {
  memories: SearchHit[]
  graph?: NeuralData
  selected?: SearchHit
  category?: MemoryType
  autoRotate: boolean
  reducedMotion: boolean
  control: () => { id: number; action: 'in' | 'out' | 'reset' }
  onCategory: (category?: MemoryType) => void
  onSelect: (hit: SearchHit) => void
  onError: () => void
}) {
  const data = computed(() => {
    // NSH may re-evaluate a computed before the canvas draw boundary.
    try {
      return p.graph ?? buildNeuralData(p.memories, T)
    } catch {
      return undefined
    }
  })
  const reduced = () => p.reducedMotion || reduceMotion()
  const frame = signal(0),
    dragging = signal(false),
    hover = signal<Hover>()
  let entity: ReturnType<typeof createEntity> | undefined
  let network: ReturnType<typeof createNetwork> | undefined
  let orbit: Orbit | undefined
  let points: Screen[] = []
  let pointer: Point | undefined
  let draggingFrom: { x: number; y: number } | undefined
  let previous = 0,
    serial = 0,
    control = p.control().id,
    failed = false
  let selected = -1
  const redraw = () => frame.set(++serial)

  // The mounted view owns a single frame loop. Auto rotation only affects yaw.
  // Reduced motion stops the loop, disables pulses and snaps camera transitions.
  effect(() => {
    if (reduced() || lifecycle() === 'background') return
    let handle = 0,
      last = 0
    function tick(now: number) {
      if (failed) return
      if (now - last >= 31) {
        last = now
        redraw()
      }
      handle = requestAnimationFrame(tick)
    }
    handle = requestAnimationFrame(tick)
    cleanup(() => {
      cancelAnimationFrame(handle)
      previous = 0
    })
  })
  function updateHover(position?: Point) {
    pointer = position
    const index = position && orbit ? orbit.pick(points, position.x, position.y) : -1
    if (index < 0 || !orbit) {
      hover.set(undefined)
      return
    }
    const node = orbit.model.nodes[index],
      point = points[index]
    hover.set({
      node,
      hit: data()?.hitsByNodeId.get(node.id),
      left: Math.max(12, Math.min(point.x + 18, orbit.width - 286)),
      top: Math.max(12, Math.min(point.y + 16, orbit.height - 190))
    })
  }
  const cancel = () => {
    draggingFrom = undefined
    dragging.set(false)
    updateHover()
  }
  const drag = PanResponder.create({
    onMoveShouldSetPanResponder: (_, { dx, dy }) => Math.hypot(dx, dy) > 4,
    onPanResponderGrant: () => {
      draggingFrom = { x: 0, y: 0 }
      dragging.set(true)
      updateHover()
    },
    onPanResponderMove: (_, { dx, dy }) => {
      if (!draggingFrom) return
      orbit?.rotate(dx - draggingFrom.x, dy - draggingFrom.y)
      redraw()
      draggingFrom.x = dx
      draggingFrom.y = dy
    },
    onPanResponderRelease: ({ locationX: x, locationY: y }) => {
      cancel()
      updateHover({ x, y })
    },
    onPanResponderTerminate: cancel
  })

  return (
    <View
      class="absolute inset-0 overflow-hidden"
      testID="memory-neural-scene"
      style={{
        backgroundColor: '#000000',
        cursor: dragging() ? 'grabbing' : hover() ? 'pointer' : 'grab'
      }}
      accessibilityLabel={T('universeHelp')}
      {...drag.panHandlers}
      onPress={({ position }) => {
        updateHover(position)
        const target = hover()
        if (!target) return
        if (target.hit) p.onSelect(target.hit)
        else {
          updateHover()
          p.onCategory(MEMORY_TYPES[target.node.category])
        }
      }}
      onMouseMove={({ position }) => {
        if (!draggingFrom) updateHover(position)
      }}
      onMouseLeave={() => {
        if (!draggingFrom) updateHover()
      }}
      onWheel={({ delta, deltaMode }) => {
        orbit?.zoom(Math.min(240, Math.max(-240, delta.y * (deltaMode === 'lines' ? 16 : 1))))
        redraw()
      }}
    >
      <Canvas
        class="absolute inset-0"
        accessible={false}
        style={{ pointerEvents: 'none' }}
        draw={(ctx, size) => {
          frame()
          if (failed || size.width <= 0 || size.height <= 0) return
          try {
            const model = data()?.model
            if (!model) throw new Error('Invalid neural model')
            if (!orbit || orbit.model !== model) {
              entity ??= createEntity(model)
              orbit = new Orbit(model, entity.radius)
              network = createNetwork(orbit)
              previous = 0
              selected = -1
              cancel()
            }
            orbit.resize(size.width, size.height)
            const hit = p.selected,
              category = p.category
            const id = hit
              ? 'memory:' + JSON.stringify([hit.scope, hit.projectId ?? '', hit.id])
              : category
                ? categoryNodeId(category)
                : ''
            const next = id ? model.nodes.findIndex((node) => node.id === id) : -1
            if (next !== selected) {
              // Closing the detail drawer changes the selection only in MemoryUniverse.vue.
              const closing =
                model.nodes[selected]?.kind === 'memory' &&
                model.nodes[next]?.kind === 'category' &&
                model.nodes[selected].category === next
              if (!closing) orbit.focus(next)
              if (!hit) updateHover()
              selected = next
            }
            const command = p.control()
            if (command.id !== control) {
              control = command.id
              if (command.action === 'reset') {
                orbit.reset()
                updateHover()
              } else orbit.zoom(command.action === 'in' ? -160 : 160)
            }
            const now = Date.now()
            const project = orbit.advance(previous ? now - previous : 0, reduced(), p.autoRotate)
            previous = now
            points = model.nodes.map((node) => project(node.position))
            ctx.globalCompositeOperation = 'lighter'
            ctx.lineJoin = 'round'
            entity?.paint(ctx, project, orbit.seconds, orbit.visibility, reduced())
            network?.(ctx, project, points, selected, reduced())
            if (pointer) updateHover(pointer)
          } catch {
            failed = true
            cancel()
            p.onError()
          }
        }}
      />
      <If when={hover()}>
        <View
          testID="memory-neural-hover"
          class="absolute rounded-[10px] border p-3.5"
          style={{
            pointerEvents: 'none',
            left: hover()?.left,
            top: hover()?.top,
            width: 274,
            backgroundColor: '#101113ed',
            borderColor: '#c4a56740'
          }}
        >
          <View class="flex-row items-center gap-1.5 mb-2">
            <View class="size-1.5 rounded-full" style={{ backgroundColor: hover()?.node.color }} />
            <Text class="flex-1 text-[11px]" style={{ color: '#beac8c' }}>
              {T(MEMORY_TYPES[hover()?.node.category ?? 0])}
            </Text>
            <If when={hover()?.hit}>
              <Text class="text-[10px]" style={{ color: '#8e8370' }}>
                {'REV ' + hover()?.hit?.revision}
              </Text>
            </If>
          </View>
          <Text class="text-sm font-bold" style={{ color: '#f2e9d7', numberOfLines: 1 }}>
            {hover()?.node.label}
          </Text>
          <If when={hover()?.hit}>
            <Text
              class="my-[7px] text-xs"
              style={{ color: '#b4ab9c', lineHeight: 18.6, numberOfLines: 2 }}
            >
              {hover()?.hit?.summary}
            </Text>
            <Text class="text-[10px]" style={{ color: '#d0b47c', numberOfLines: 1 }}>
              {hover()?.hit?.topic}
            </Text>
          </If>
        </View>
      </If>
    </View>
  )
}

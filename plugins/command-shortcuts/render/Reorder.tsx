// Index.vue and FolderCard.vue use separate draggable groups, each with pull/put
// disabled. A group below has one scroll view and only its own immutable input.
import { cleanup, Image, PanResponder, signal, View, type ScrollRef } from "nsh"
import { Tip } from "../../../src/components/UI"
import handle from "../../../assets/icons/handle.svg"
import { ShortcutsT as T } from "./lang"

export function reorderGroup<Item extends { id: string }>(p: {
  items: () => Item[]
  disabled: () => boolean
  dragging: (active: boolean) => void
  save: (ids: string[]) => Promise<boolean>
  grid?: () => { columns: number; width: number }
}) {
  const preview = signal<Item[]>()
  const active = signal<string>()
  let scroll: ScrollRef | undefined
  let offset = 0
  let initialOffset = 0
  let from = -1, destination = -1
  let x = 0, y = 0, pointerY = 0
  let originX = 0, originY = 0
  let autoScroll: ReturnType<typeof setInterval> | undefined
  let mounted = true
  const items = () => preview() ?? p.items()

  function position() {
    const source = p.items()
    const grid = p.grid?.()
    const columns = grid?.columns ?? 1
    const column = from % columns
    const dx = grid ? Math.round(x / ((grid.width + 16) / columns)) : 0
    const dy = Math.round((y + offset - initialOffset) / (grid ? 448 : 64))
    const row = Math.max(0, Math.floor(from / columns) + dy)
    const index = Math.min(source.length - 1,
      row * columns + Math.max(0, Math.min(columns - 1, column + dx)))
    if (index === destination) return
    destination = index
    const order = [...source]
    order.splice(index, 0, ...order.splice(from, 1))
    preview.set(order)
  }

  function stop() {
    if (autoScroll !== undefined) clearInterval(autoScroll)
    autoScroll = undefined
  }

  function start(id: string) {
    if (!mounted || active() || p.disabled()) return
    from = p.items().findIndex(item => item.id === id)
    if (from < 0) return
    destination = from
    initialOffset = offset
    x = y = 0
    active.set(id)
    p.dragging(true)
    // Keep the inner row list and the outer card list independent at the edges.
    void scroll?.measure().then(frame => {
      if (!frame || !mounted || active() !== id) return
      const top = frame.pagePosition.y
      const bottom = top + frame.bounds.size.height
      autoScroll = setInterval(() => {
        const delta = pointerY < top + 16 ? -8 : pointerY > bottom - 16 ? 8 : 0
        if (delta && y) scroll?.scrollTo({ y: Math.max(0, offset + delta), animated: false })
      }, 32)
    })
  }

  async function finish(id: string, cancelled: boolean) {
    if (!mounted || active() !== id) return
    stop()
    active.set(undefined)
    try {
      if (!cancelled) await p.save(items().map(item => item.id))
    } finally {
      if (mounted) {
        preview.set(undefined)
        p.dragging(false)
      }
    }
  }

  cleanup(() => {
    mounted = false
    stop()
  })
  return {
    items,
    active,
    ref: (value: ScrollRef | undefined) => { scroll = value },
    scrolled: (value: number) => {
      offset = value
      if (active()) position()
    },
    handlers(id: string) {
      function move(pageX: number, pageY: number) {
        if (active() !== id) return
        x = pageX - originX
        y = pageY - originY
        pointerY = pageY
        position()
      }
      return PanResponder.create({
        // NSH resets dx/dy at grant. Retain the press location even when
        // several events were coalesced before the first drag frame.
        onMoveShouldSetPanResponder: (_, state) => {
          if (p.disabled() || Math.hypot(state.dx, state.dy) <= 4) return false
          originX = state.x0
          originY = state.y0
          return true
        },
        onPanResponderGrant: (_, state) => {
          start(id)
          move(state.x0, state.y0)
        },
        onPanResponderMove: (_, state) => move(state.moveX, state.moveY),
        onPanResponderRelease: () => void finish(id, false),
        onPanResponderTerminate: () => void finish(id, true),
      }).panHandlers
    },
  }
}

export type Group = ReturnType<typeof reorderGroup>
export function DragHandle(p: { group: Group; id: string; folder?: boolean }) {
  const label = () => T(p.folder ? "dragFolders" : "dragCommands")
  return <View testID={"shortcuts-move-" + (p.folder ? "folder-" : "command-") + p.id}
    class="size-5 shrink-0 items-center justify-center" accessibilityLabel={label()}
    style={{ cursor: p.group.active() === p.id ? "grabbing" : "grab" }}
    tooltip={<Tip text={label()} fileTool />} {...p.group.handlers(p.id)}>
    <Image src={handle} class="size-5 tint-[#a1a1aa]" />
  </View>
}

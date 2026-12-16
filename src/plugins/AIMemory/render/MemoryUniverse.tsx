// MemoryUniverse.vue and MemoryBrowser.vue. The selected record belongs to
// the containing page, while the camera and category belong to this view.
import { computed, effect, Scroll, signal, Text, View, type JSX } from "nsh"
import { Button } from "nsh/base"
import { MEMORY_TYPES, type MemoryType, type SearchHit } from "../shared"
import { MemoryT as T } from "./lang"
import { MEMORY_COLORS } from "./universe"
import { displayDate } from "./presentation"
import { buildNeuralData } from "./neural/data"
import { Scene } from "./neural/Scene"

export const plain = "items-center justify-center rounded hover:bg-memory-stroke/10"
type CameraAction = "in" | "out" | "reset"
export function Universe(p: {
  memories: SearchHit[]
  selected?: SearchHit
  label: string
  busy: boolean
  toolbar: () => JSX.Element
  notices: () => JSX.Element
  empty: () => JSX.Element
  heading: () => JSX.Element
  detail: (count: number, compact: boolean) => JSX.Element
  select: (hit: SearchHit) => void
}) {
  const wide = signal(false),
    compact = signal(false),
    focusHit = signal(false)
  const category = signal<MemoryType | undefined>(undefined),
    browser = signal(false)
  const reduced = signal(false),
    auto = signal(true),
    available = signal(true)
  const control = signal<{ id: number; action: CameraAction }>({ id: 0, action: "reset" })
  const camera = (action: CameraAction) => {
    if (action === "reset") {
      category.set(undefined)
      focusHit.set(false)
    }
    control.set({ id: control().id + 1, action })
  }
  const data = computed(() => buildNeuralData(p.memories, T))
  const related = computed(() => {
    const graph = data()
    const id = [...graph.hitsByNodeId].find(
      ([, hit]) =>
        hit.scope === p.selected?.scope && hit.id === p.selected?.id && hit.projectId === p.selected?.projectId,
    )?.[0]
    const index = graph.model.nodes.findIndex((node) => node.id === id)
    return index < 0 ? 0 : (graph.model.semanticNeighbors?.(index).length ?? 0)
  })
  const visible = () => p.memories.filter((hit) => hit.type === category())
  const coverage = () => new Set(p.memories.map((hit) => hit.type)).size
  function focus(type?: MemoryType) {
    focusHit.set(false)
    category.set(type)
    if (type) browser.set(true)
    else camera("reset")
  }
  function choose(hit: SearchHit) {
    category.set(hit.type)
    browser.set(false)
    focusHit.set(true)
    p.select(hit)
  }
  function tool(id: string, label: string, click: () => void, active = false) {
    return (
      <Button testID={"memory-" + id} class={plain + " h-6 px-2"} onPress={click}>
        <Text class={active ? "text-[10px] text-memory-gold" : "text-[10px] text-memory-muted"}>{label}</Text>
      </Button>
    )
  }
  effect(() => {
    void p.memories
    category.set(undefined)
    browser.set(false)
  })
  return (
    <View
      testID="memory-universe"
      onLayout={(e) => {
        wide.set(e.bounds.size.width > 1000)
        compact.set(e.bounds.size.width <= 640)
      }}
      class="flex-1 min-h-0 bg-black rounded-xl overflow-hidden border border-memory-stroke/20"
    >
      <View class="shrink-0 px-6 pt-[22px]">
        {p.toolbar()}
        <View class="mt-[22px] mb-4 mx-0.5 flex-row items-center justify-between gap-3 flex-wrap">
          <View class="flex-row items-center gap-3 min-w-0">
            <Text class="text-sm text-memory-heading" style={{ numberOfLines: 1 }}>
              {p.label}
            </Text>
            {p.heading()}
            <If when={!wide()}>
              <Button
                testID="memory-browser-toggle"
                class={plain + " h-7 px-1"}
                onPress={() => browser.set(!browser())}
              >
                <Text class="text-sm text-memory-hint">
                  {T(category() ? "categoryMemories" : "networkOverview")}
                </Text>
              </Button>
            </If>
          </View>
          <View class="flex-row items-center">
            {tool("orbit", T(auto() ? "pauseRotate" : "autoRotate"), () => auto.set(!auto()), auto())}
            {tool("motion", T("reduceMotion"), () => reduced.set(!reduced()), reduced())}
            {tool("zoom-out", "−", () => camera("out"))}
            {tool("zoom-in", "+", () => camera("in"))}
            {tool("reset", T("resetView"), () => camera("reset"))}
          </View>
        </View>
        {p.notices()}
      </View>
      <View class="relative min-h-0 flex-1 overflow-hidden">
        <If
          when={available()}
          else={
            <View class="items-center justify-center flex-1 p-6 gap-2">
              <Text class="text-memory-muted text-sm">{T("universeUnavailable")}</Text>
              {tool("retry", T("retry"), () => available.set(true))}
            </View>
          }
        >
          <Scene
            graph={data()}
            memories={p.memories}
            selected={focusHit() ? p.selected : undefined}
            category={category()}
            autoRotate={auto()}
            reducedMotion={reduced()}
            control={control}
            onCategory={focus}
            onSelect={choose}
            onError={() => {
              available.set(false)
              browser.set(true)
            }}
          />
        </If>
        <If when={browser() && !wide()}>
          <View style={{ pointerEvents: "none" }} class="absolute inset-0 bg-black/70" />
        </If>
        <If when={!p.memories.length && !p.busy}>
          <View
            class="absolute inset-x-0 top-0 bottom-[20%] items-center justify-center"
            style={{ pointerEvents: "box-none" }}
          >
            <View class="w-[330px] max-w-[80%] p-[18px] bg-memory-bg/90 rounded-lg items-center">
              {p.empty()}
            </View>
          </View>
        </If>
        <If when={browser() || wide()}>
          <Scroll
            testID="memory-browser"
            class={
              "absolute top-[10px] bottom-[10px] rounded-lg bg-memory-panel border border-memory-stroke/20 " +
              (compact() ? "inset-x-[15px]" : "left-[18px] w-[252px]")
            }
          >
            <View class="p-4 gap-3">
              <View class="flex-row items-center justify-between">
                <Text class="text-[8px] text-memory-gold">
                  {category() ? "02 / MEMORY CATEGORY" : "01 / NETWORK OVERVIEW"}
                </Text>
                <If when={!!category()}>{tool("back-overview", T("backToOverview"), () => camera("reset"))}</If>
                {tool("close-browser", "×", () => browser.set(false))}
              </View>
              <If
                when={!!category()}
                else={
                  <>
                    <View class="border-t border-memory-stroke/10 pt-[18px] pb-1 gap-2">
                      <Text class="text-[9px] text-memory-gold">NEURAL FIELD</Text>
                      <Text class="text-memory-heading text-base">{T("networkOverview")}</Text>
                      <Text class="text-[10px] text-memory-muted">{p.label}</Text>
                    </View>
                    <View class="flex-row flex-wrap rounded border border-memory-stroke/10">
                      <Each
                        of={["memoryNodes", "categoryHubs", "semanticLinks", "pinnedMemories"]}
                        key={(id) => id}
                      >
                        {(item, index) => (
                          <View class="w-1/2 gap-2 py-3 px-2.5 border border-memory-stroke/10">
                            <Text class="text-[9px] text-memory-muted">{T(item())}</Text>
                            <Text class="text-lg text-memory-gold">
                              {String(
                                [
                                  p.memories.length,
                                  "08",
                                  data().semanticEdgeCount,
                                  p.memories.filter((h) => h.pinned).length,
                                ][index()],
                              )}
                            </Text>
                          </View>
                        )}
                      </Each>
                    </View>
                    <View class="flex-row justify-between mt-1">
                      <Text class="text-[9px] text-memory-muted">{T("categoryCoverage")}</Text>
                      <Text class="text-[9px] text-memory-gold">{coverage() + " / 08"}</Text>
                    </View>
                    <View class="h-0.5 mb-4 rounded bg-memory-stroke/10">
                      <View class="h-0.5 rounded bg-memory-gold" style={{ width: coverage() * 27 }} />
                    </View>
                    <Text class="text-[9px] text-memory-gold">{"CONNECTION KEY / " + T("connectionKey")}</Text>
                    <Text class="text-xs text-memory-muted">
                      {T("semanticLinks") + "\n" + T("semanticHelp")}
                    </Text>
                    <Text class="text-xs text-memory-muted">
                      {T("structuralFibers") + "\n" + T("structuralHelp")}
                    </Text>
                    <Text class="text-xs text-memory-hint">{T("categoryHelp")}</Text>
                  </>
                }
              >
                <Text class="text-memory-heading text-lg font-semibold">{T(category()!)}</Text>
                <Text class="text-xs text-memory-muted">
                  {p.label + " · " + visible().length + " " + T("memoriesCount")}
                </Text>
                <Each of={visible()} key={(hit) => hit.scope + ":" + (hit.projectId ?? "") + ":" + hit.id}>
                  {(hit, index) => (
                    <Button
                      testID={"memory-entry-" + hit().id}
                      class="flex-row gap-2 py-2 hover:bg-memory-stroke/10"
                      onPress={() => choose(hit())}
                    >
                      <Text class="text-[11px] text-memory-gold">{String(index() + 1).padStart(2, "0")}</Text>
                      <View class="flex-1 min-w-0 gap-1">
                        <Text class="text-[13px] text-memory-heading">{hit().title}</Text>
                        <Text class="text-[10px] text-memory-muted">
                          {displayDate(hit().updated_at) + " · REV " + hit().revision}
                        </Text>
                      </View>
                      <Text class="text-memory-faint text-xs">↗</Text>
                    </Button>
                  )}
                </Each>
                <If when={!visible().length}>
                  <Text class="text-xs text-memory-hint">{T("emptyCategory")}</Text>
                </If>
              </If>
            </View>
          </Scroll>
        </If>
        <If when={!!p.selected && (!compact() || !browser())}>{p.detail(related(), compact())}</If>
      </View>
      <View class="px-6 py-5 flex-row items-center flex-wrap gap-1">
        <Each of={["allTypes", ...MEMORY_TYPES]} key={(type) => type}>
          {(type) => {
            const kind = () => (type() === "allTypes" ? undefined : (type() as MemoryType))
            const active = () => category() === kind()
            return (
              <Button
                testID={"memory-category-" + type()}
                onPress={() => focus(kind())}
                class={
                  plain +
                  " flex-row h-9 gap-1 px-2 border " +
                  (active() ? "border-memory-stroke/30 bg-memory-stroke/5" : "border-transparent")
                }
              >
                <If when={!!kind()}>
                  <View class="size-[5px] rounded-full" style={{ backgroundColor: MEMORY_COLORS[kind()!] }} />
                </If>
                <Text class={active() ? "text-[11px] text-memory-heading" : "text-[11px] text-memory-muted"}>
                  {T(type())}
                </Text>
                <Text class="text-[10px] text-memory-faint">
                  {String(kind() ? p.memories.filter((h) => h.type === kind()).length : p.memories.length)}
                </Text>
              </Button>
            )
          }}
        </Each>
      </View>
    </View>
  )
}

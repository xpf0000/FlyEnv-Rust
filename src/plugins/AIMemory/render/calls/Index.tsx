// MemoryCalls.vue and calls.css at c39c72d. The host supplies the session audit projection.
import { colorScheme, Image, reduceMotion, Scroll, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Tip } from "../../../../components/UI"
import { MemoryManager as manager } from "../manager"
import { MemoryT as T } from "../lang"
import { displayDate } from "../presentation"
import ArrowRight from "../../../../../assets/icons/element-plus/ArrowRight.svg"
import Warning from "../../../../../assets/icons/element-plus/Warning.svg"
import ArrowDown from "../maintenance/icons/ArrowDown.svg"
import RefreshRight from "../maintenance/icons/RefreshRight.svg"
import Clock from "./Clock.svg"

type Call = {
  call_id: number
  time: string
  tool?: string
  client?: { name: string }
  outcome: string
  error_code?: string
  duration_ms?: number
  hit_count?: number
  request?: unknown
  response?: unknown
}

const rows = (): Call[] => [...(manager.callsResult?.data ?? [])].reverse()
const format = (value: unknown) => JSON.stringify(value ?? {}, null, 2)
const outcomeKeys: Record<string, string> = {
  success: "callsSuccess",
  already_deleted: "callsDeleted",
  deleted: "callsDeleted",
  failed: "callsFailed",
  partial: "callsPartial",
  conflict: "callsConflict",
  unknown: "callsUnknown",
  busy: "callsBusy",
  running: "callsRunning"
}
const outcomeLabel = (outcome: string) => T(outcomeKeys[outcome] ?? outcome)
const regular = "text-sm leading-[22.4px] "
const small = "text-xs leading-[19.2px] "
const numeric = small + "text-memory-text/80 text-right px-3 "
const tableMin = 44 + 170 + 160 + 125 + 150 + 105 + 90
// Element Plus allocates remaining width proportionally across the min-width columns.
const time = { width: 170, flexGrow: 170 }
const operation = { width: 160, flexGrow: 160 }
const client = { width: 125, flexGrow: 125 }
const result = { width: 150, flexGrow: 150 }

function Header() {
  const label = small + "px-3 font-medium text-memory-faint "
  return <View class={"flex-row items-center py-3 border-b border-memory-stroke/10 shrink-0 " +
    (colorScheme() === "dark" ? "bg-card" : "bg-memory-soft/2")}>
    <View class="w-11" />
    <Text class={label} style={time}>{T("time")}</Text>
    <Text class={label} style={operation}>{T("operation")}</Text>
    <Text class={label} style={client}>{T("client")}</Text>
    <Text class={label} style={result}>{T("result")}</Text>
    <Text class={label + "w-[105px] text-right"}>{T("duration")}</Text>
    <Text class={label + "w-[90px] text-right"}>{T("hits")}</Text>
  </View>
}

function Snapshot(p: { name: string; value: unknown; stacked: boolean }) {
  return <View class={p.stacked ? "min-w-0" : "min-w-0 flex-1"}>
    <Text class={small + "font-medium text-memory-hint mb-[9px]"}>{T(p.name)}</Text>
    <Scroll focusable accessibilityLabel={T(p.name)}
      class="max-h-[320px] rounded-[7px] border border-memory-stroke/12 bg-memory-bg focus-visible:outline">
      <View selectable class="p-3.5">
        <Text class="text-xs leading-[21.6px] font-mono text-memory-text/80 select-text">{format(p.value)}</Text>
      </View>
    </Scroll>
  </View>
}

function outcomeTone(outcome: string) {
  if (["success", "deleted", "already_deleted"].includes(outcome))
    return ["border-memory-healthy/25 bg-memory-healthy/4", "text-memory-healthy"]
  if (outcome === "failed") return ["border-memory-danger/20 bg-memory-danger/4", "text-memory-danger"]
  if (["partial", "conflict", "unknown", "busy"].includes(outcome))
    return ["border-memory-gold/25 bg-memory-gold/4", "text-memory-gold"]
  return ["border-memory-faint/20 bg-memory-faint/4", "text-memory-muted"]
}

function CallRow(p: { row: Call; stacked: boolean }) {
  const open = signal(false)
  const tool = () => T(p.row.tool?.replace("flyenv_memory_", "") ?? "unknown")
  return <View class="shrink-0 border-b border-memory-stroke/10">
    <View class="flex-row items-center py-3.5 hover:bg-memory-gold/4">
      <Button testID={"memory-call-" + p.row.call_id} accessibilityState={{ expanded: open() }}
        accessibilityLabel={tool() + " · " + displayDate(p.row.time)}
        class="w-11 h-6 items-center justify-center focus-visible:outline" onPress={() => open.set(!open())}>
        <Image src={open() ? ArrowDown : ArrowRight} class="size-3 tint-memory-hint" />
      </Button>
      <Text style={time} class={small + "px-3 text-memory-muted"}>{displayDate(p.row.time)}</Text>
      <Text style={operation} class={regular + "px-3 text-memory-gold font-medium"}>{tool()}</Text>
      <View style={client} class="px-3" tooltip={<Tip text={p.row.client?.name ?? "—"} />}>
        <Text class={regular + "text-memory-text/90 truncate"}>{p.row.client?.name ?? "—"}</Text>
      </View>
      <View style={result} class="px-3 items-start">
        <View class={"border rounded-[5px] px-2 py-0.5 " + outcomeTone(p.row.outcome)[0]}
          tooltip={<Tip text={T(p.row.outcome)} />}>
          <Text class={small + outcomeTone(p.row.outcome)[1]}>{outcomeLabel(p.row.outcome)}</Text>
        </View>
        <If when={p.row.error_code}>
          <View class="mt-[5px] w-full" tooltip={<Tip text={T(p.row.error_code!)} />}>
            <Text class={small + "text-memory-danger/90"} style={{numberOfLines:2}}>{T(p.row.error_code!)}</Text>
          </View>
        </If>
      </View>
      <Text class={numeric + "w-[105px]"}>{p.row.duration_ms === undefined ? "—" : p.row.duration_ms + " ms"}</Text>
      <Text class={numeric + "w-[90px]"}>{String(p.row.hit_count ?? "—")}</Text>
    </View>
    <If when={open()}>
      <View class={"gap-4 border-t border-memory-stroke/7 bg-memory-bg/50 " +
        (p.stacked ? "py-4 px-5" : "flex-row pt-[18px] pr-[22px] pb-5 pl-11")}>
        <Snapshot name="request" value={p.row.request} stacked={p.stacked} />
        <Snapshot name="response" value={p.row.response} stacked={p.stacked} />
      </View>
    </If>
  </View>
}

function Empty() {
  return <View testID="memory-calls-empty" class="flex-1 min-h-[280px] items-center justify-center py-10 px-5">
    <Image src={Clock} class="size-[34px] mb-4 tint-memory-hint opacity-70" />
    <Text class={regular + "font-medium text-memory-text/90"}>{T("callsEmpty")}</Text>
    <Text class={small + "text-memory-faint max-w-[350px] mt-[7px] px-2 text-center"}>{T("callsEmptyHelp")}</Text>
  </View>
}

export function Calls() {
  const width = signal(tableMin)
  const loading = signal(false)
  const load = () => {
    loading.set(true)
    void manager.loadCalls().finally(() => loading.set(false))
  }
  load()
  return <View testID="memory-calls" class="flex-1 min-h-0 min-w-0 w-full overflow-hidden border rounded-xl border-memory-stroke/15 bg-memory-bg">
    <View class="flex-1 min-h-0 min-w-0 p-5 overflow-hidden">
      <View class="flex-row items-center justify-between gap-5 mb-[22px] shrink-0">
        <View class="min-w-0 flex-1">
          <Text class="text-[11px] font-mono text-memory-hint" style={{letterSpacing:1.76}}>MEMORY ACTIVITY</Text>
          <Text class="text-[26px] leading-[36.4px] font-medium my-2 text-memory-heading">{T("calls")}</Text>
          <Text class={regular + "text-memory-muted"}>{T("callsIntro")}</Text>
        </View>
        <Button testID="memory-calls-refresh" accessibilityLabel={T("refresh")}
          busy={loading()} disabled={loading()} onPress={load}
          class="flex-row items-center justify-center shrink-0 gap-2 min-h-9 py-[7px] px-[13px] border border-memory-stroke/20 rounded-[7px] bg-memory-soft/2 hover:border-memory-gold/50 hover:bg-memory-gold/5 focus-visible:outline">
          <Image src={RefreshRight} class={"size-[18px] tint-memory-text" + (loading() && !reduceMotion() ? " animate-spin" : "")} />
          <Text class={regular + "text-memory-text"}>{T("refresh")}</Text>
        </Button>
      </View>
      <View class="flex-row items-center justify-between gap-3 mb-3 shrink-0">
        <View class="flex-row items-center gap-2">
          <View class="size-1.5 rounded-full bg-memory-subtle" />
          <Text class={small + "text-memory-faint"}>{T("callsSession")}</Text>
        </View>
        <View class="flex-row items-center gap-2">
          <Text class={small + "text-memory-faint"}>{T("callsCount")}</Text>
          <Text class={small + "font-medium text-memory-text"}>{String(rows().length)}</Text>
        </View>
      </View>
      <If when={manager.callsResult?.error_code}>
        <View testID="memory-calls-error" class="shrink-0 flex-row items-start gap-[9px] py-[11px] px-3.5 mb-3.5 border border-memory-danger/20 rounded-lg bg-memory-danger/3">
          <Image src={Warning} class="mt-0.5 size-[18px] tint-memory-danger" />
          <Text class={regular + "flex-1 text-memory-danger"}>{T(manager.callsResult!.error_code!)}</Text>
        </View>
      </If>
      <View class={"flex-1 min-h-0 overflow-hidden border border-memory-stroke/15 rounded-[10px] " +
        (colorScheme() === "dark" ? "bg-card" : "bg-memory-panel")}>
        <Scroll horizontal bounces={false} class="flex-1 min-h-0" onLayout={e => width.set(e.bounds.size.width)}>
          <View class="h-full" style={{width: Math.max(tableMin, width())}}>
            <Header />
            <If when={rows().length > 0} else={<Empty />}>
              <Scroll class="flex-1 min-h-0">
                <Each of={rows()} key={row => row.call_id}>{row =>
                  <CallRow row={row()} stacked={width() + 42 <= 800} />
                }</Each>
              </Scroll>
            </If>
          </View>
        </Scroll>
      </View>
      <Text class={small + "text-memory-faint/85 mt-3 shrink-0"}>{T("callsPrivacy")}</Text>
    </View>
  </View>
}

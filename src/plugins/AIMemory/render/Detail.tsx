import { Image, Scroll, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Markdown } from "../../../components/UI/Markdown"
import type { MemoryView } from "../shared"
import type { MemoryTarget } from "./controller"
import { Delete, Operation, writeBlocked } from "./editor/Index"
import { MemoryT as T } from "./lang"
import { MemoryManager as manager } from "./manager"
import { displayDate } from "./presentation"
import { MEMORY_COLORS } from "./universe"
import Edit from "../../../../assets/icons/element-plus/Edit.svg"
import Box from "../../../../assets/icons/element-plus/FolderOpened.svg"
import Restore from "../../../../assets/icons/element-plus/RefreshLeft.svg"

const action =
  "flex-row items-center gap-1.5 min-h-[30px] py-1.5 px-[9px] rounded-[5px] border border-memory-stroke/20 hover:bg-memory-stroke/10 disabled:opacity-50"
const muted = "text-xs text-memory-muted"
export function Detail(p: {
  compact: boolean
  operation?: string
  onRequest(id: string): void
  showOperation: boolean
  target: MemoryTarget
  count: number
  close(): void
  refresh(): void
  edit(current: MemoryView): void
  archive(current: MemoryView): void
}) {
  const technical = signal(false)
  const current = () => manager.detail!.data!
  const color = () => MEMORY_COLORS[current().type]
  const active = () => current().status === "active"
  return (
    <Scroll
      testID="memory-detail"
      class={
        "absolute top-[10px] bottom-[10px] rounded-[10px] bg-memory-panel border border-memory-stroke/20 " +
        (p.compact ? "inset-x-[15px]" : "right-6 w-[304px]")
      }
    >
      <View class="p-[18px] gap-4">
        <Button testID="memory-detail-close" class="size-6 rounded hover:bg-memory-stroke/10" onPress={p.close}>
          <Text class="text-xl text-memory-muted">×</Text>
        </Button>
        <If when={manager.detailBusy}>
          <Text class={muted}>…</Text>
        </If>
        <If when={!!manager.detail?.error_code}>
          <Text class="text-sm text-memory-danger">{T(manager.detail?.error_code ?? "")}</Text>
        </If>
        <If when={!!manager.detail?.data}>
          <View class="mt-3 gap-2">
            <Text class="text-[10px]" style={{ color: color() }}>
              {T(current().type)}
            </Text>
            <Text class="text-xl font-semibold text-memory-heading">{current().title}</Text>
          </View>
          <Text class="text-sm leading-6 text-memory-hint">{current().summary}</Text>
          <View class="border-y border-memory-stroke/10 py-4 gap-1">
            <View class="flex-row items-center justify-between">
              <Text class="text-[10px] text-memory-muted">{T("relatedMemories")}</Text>
              <Text class="text-2xl" style={{ color: color() }}>
                {String(p.count)}
              </Text>
            </View>
            <Text class="text-[9px] text-memory-faint">{T("semanticHelp")}</Text>
          </View>
          <View class="flex-row flex-wrap gap-1">
            <Each of={current().tags} key={(t) => t}>
              {(t) => (
                <Text class="text-[10px] text-memory-muted p-1.5 border border-memory-stroke/20 rounded">
                  {t()}
                </Text>
              )}
            </Each>
          </View>
          <View class="flex-row flex-wrap gap-1.5">
            <Button
              testID="memory-edit"
              class={action}
              disabled={writeBlocked()}
              onPress={() => p.edit(current())}
            >
              <Image src={Edit} class="size-[13px] tint-memory-hint" />
              <Text class="text-[11px] text-memory-hint">{T("edit")}</Text>
            </Button>
            <Button
              testID="memory-archive"
              class={action}
              disabled={writeBlocked()}
              onPress={() => p.archive(current())}
            >
              <Image src={active() ? Box : Restore} class="size-[13px] tint-memory-hint" />
              <Text class="text-[11px] text-memory-hint">
                {T(active() ? "archiveAction" : "restoreAction")}
              </Text>
            </Button>
            <Delete current={current()} target={p.target} onSaved={p.refresh} onRequest={p.onRequest} />
          </View>
          <If when={p.showOperation}>
            <Operation requestId={p.operation} onResolved={p.refresh} />
          </If>
          <Markdown
            bodyColorClass="text-memory-text"
            source={current().content}
            options={{ links: false }}
            links="report"
          />
          <View class="mt-5 gap-2">
            <Text class={muted}>
              {T("source") +
                "  " +
                T(current().source.kind) +
                " · " +
                current().source.agent +
                "\n" +
                current().source.description}
            </Text>
            <Text class={muted}>{T("updated") + "  " + displayDate(current().updated_at)}</Text>
          </View>
          <Button testID="memory-technical" onPress={() => technical.set(!technical())}>
            <Text class={muted}>{(technical() ? "▾ " : "▸ ") + T("technicalDetails")}</Text>
          </Button>
          <If when={technical()}>
            <Text class={muted}>
              {T("id") +
                "  " +
                current().id +
                "\n" +
                T("revision") +
                "  " +
                current().revision +
                "\n" +
                T("reason") +
                "  " +
                current().change_reason +
                "\n" +
                T("sourceUri") +
                "  " +
                (current().source.uri || "—")}
            </Text>
          </If>
        </If>
      </View>
    </Scroll>
  )
}

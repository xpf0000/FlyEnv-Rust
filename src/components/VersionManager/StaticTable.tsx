import { CardAppearance } from "../UI/ModuleCard"
import { computed, Image, List, reduceMotion, signal, Text, View } from "nsh"
import { Button, Progress, Tooltip } from "nsh/base"
import { t, registerMessages } from "../../lang/index"
import { copyCommand } from "./Copy"
import { Action, button, Empty, faint, font, footer, Segments } from "../UI/index"
import { icon } from "../UI/icons"
import type { StaticSource, StaticVersion, Transfer, VersionManagerProvider } from "./Provider"
import link from "./link.svg"
import installed from "../../../assets/icons/ok.svg"

registerMessages("versionTable", {
  library: ["Library", "库"],
  gettingVersion: ["Getting available versions...", "可用版本获取中..."],
  copySuccess: ["Copied to clipboard!", "已复制到剪贴板"],
})

function RowTip(p: { text: string }) {
  return (
    <Tooltip
      delay={600}
      placement="top"
      class="rounded-md border border-border bg-popover px-2 py-1"
    >
      <Text class="text-xs text-popover-foreground">{p.text}</Text>
    </Tooltip>
  )
}
const rowKey = (item: StaticVersion) => JSON.stringify([item.version, item.url, item.occurrence ?? 0])
const title = (item: StaticVersion) => item.name ?? item.version
const command = (item: StaticVersion) => item.fetchCommand ?? item.url

function bytes(n: number) {
  const units = ["B", "KiB", "MiB", "GiB"]
  let value = n,
    unit = 0
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024
    unit++
  }
  return value.toFixed(unit ? 1 : 0) + " " + units[unit]
}

function TransferStatus(p: { data: Transfer }) {
  const state = () => p.data.state
  const phase = () => ["downloading", "verifying", "installing"].includes(state())
  const extent = () => p.data.percent == null
    ? bytes(p.data.bytes)
    : Math.round(p.data.percent) + "%"
  const detail = () =>
    p.data.error ||
    t("downloadSize", {
      bytes: bytes(p.data.bytes),
      speed: bytes(p.data.speed),
    }) + (p.data.total == null ? "" : " / " + bytes(p.data.total))
  return (
    <View class="gap-1 min-w-0" tooltip={<RowTip text={detail()} />}>
      <Text
        class={state() === "error" ? "text-xs text-destructive" : faint}
        style={{ numberOfLines: 1 }}
      >
        {t(state()) +
          (phase() ? " " + extent() : "")}
      </Text>
      <If when={phase()}>
        <Progress
          value={p.data.percent ?? undefined}
          indeterminate={p.data.percent == null}
          accessibilityLabel={t(state()) + " " + detail()}
          trackClass="h-1.5 rounded-full bg-muted"
          // NSH stretches an indeterminate indicator unless its width is explicit.
          indicatorClass={p.data.percent == null ? "w-0" : "h-full rounded-full bg-primary"}
        />
      </If>
    </View>
  )
}

// Vue's static table keeps the version action in place while its row is busy.
// Unknown totals have an empty track, including after the first bytes arrive.
function InlineProgress(p: { data: Transfer }) {
  const value = () => Math.max(0, Math.min(100, Math.round(p.data.percent ?? 0)))
  const text = () => value() + "%"
  return <View class="flex-row min-w-0 px-3 items-center gap-[5px]">
    <View testID={"transfer-track-" + p.data.version} class="flex-1 min-w-0">
      <Progress value={value()} accessibilityLabel={t(p.data.state) + " " + text()}
        trackClass="h-1.5 rounded-full bg-muted" indicatorClass="h-full rounded-full bg-primary" />
    </View>
    <Text class="text-sm text-muted-foreground w-[50px]" style={{ numberOfLines: 1 }}>{text()}</Text>
  </View>
}

export function StaticTable(p: {
  source: StaticSource
  insetLibrary?: boolean
  copyMessage?: string
  inlineProgress?: boolean
  queryMessages?: VersionManagerProvider["queryMessages"]
}) {
  const appearance = CardAppearance()
  const heading = appearance.staticHeading
  const versionColumn = "w-[200px] shrink-0 pl-3"
  const centeredColumn = "w-[120px] shrink-0 items-center"
  const versions = computed(() => {
    const counts = new Map<string, number>()
    p.source.catalog().forEach((row) => counts.set(row.version, (counts.get(row.version) ?? 0) + 1))
    return counts
  })
  const transfer = () => p.source.transfer()
  const target = computed(() => {
    const task = transfer()
    if (!task || ["idle", "installed"].includes(task.state)) return undefined
    return p.source
      .catalog()
      .find(
        (row) =>
          row.version === task.version &&
          (task.url ? row.url === task.url && row.occurrence === task.occurrence : versions().get(row.version) === 1),
      )
  })
  const visible = signal<string[]>([])
  const detached = () => {
    const task = transfer()
    return (
      task &&
      !["idle", "installed"].includes(task.state) &&
      (!target() || !visible().includes(rowKey(target()!)))
    )
  }
  function Row(pRow: { item: StaticVersion }) {
    const item = () => pRow.item
    const owner = () => p.source.forRow?.(item()) ?? p.source
    const task = () => owner().transfer()
    const hasTask = () => p.source.forRow
      ? !!task() && !["idle", "installed"].includes(task()!.state)
      : !!target() && rowKey(item()) === rowKey(target()!)
    const remove = () => item().installed || item().managed
    const action = () => {
      if (!p.inlineProgress && hasTask() && owner().active()) return "cancel"
      if (remove()) return "uninstall"
      return !p.inlineProgress && hasTask() ? "retry" : "install"
    }
    const submit = () => {
      if (action() === "cancel") void owner().cancel()
      else if (remove()) void p.source.uninstall(item())
      else void p.source.download(item())
    }
    const id = () =>
      "package-" +
      item().version +
      (versions().get(item().version)! > 1 ? "-" + encodeURIComponent(item().url) : "") +
      (item().occurrence ? "-" + item().occurrence : "")
    return (
      <View
        class={"flex-row items-center border-b pr-[6px] " + appearance.rowLine + " " + appearance.rowHover}
        style={{ height: 59 }}
      >
        <View class="flex-1 min-w-0">
          {/* Element Plus includes the 12px cell padding outside the link's own 12px trailing inset. */}
          <View class={p.insetLibrary ? "min-w-0 pl-9 pr-6" : "min-w-0 pl-9 pr-2"}>
            <Button
              testID={"copy-" + id()}
              onPress={() => void copyCommand(command(item()), p.copyMessage)}
              accessibilityLabel={t("copy") + " " + title(item())}
              tooltip={<RowTip text={command(item())} />}
              class="flex-row items-center gap-2 min-w-0 h-8 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
            >
              <Image src={link} class="size-[18px] shrink-0 tint-foreground" />
              <Text class={appearance.title + " flex-1"} style={{ numberOfLines: 1 }}>
                {title(item())}
              </Text>
            </Button>
          </View>
        </View>
        <View class="flex-1 min-w-0">
          <If when={hasTask()}>
            <If when={!!p.inlineProgress} else={<View class="min-w-0 pr-3"><TransferStatus data={task()!} /></View>}>
              <If when={owner().active()}><InlineProgress data={task()!} /></If>
            </If>
          </If>
        </View>
        <View class={versionColumn} tooltip={<RowTip text={item().displayVersion ?? item().version} />}>
          <Text class={appearance.title} style={{ numberOfLines: 1 }}>
            {item().displayVersion ?? item().version}
          </Text>
        </View>
        <View class={centeredColumn}>
          <If when={item().installed}>
            <Image src={installed} class="size-[18px] tint-success"
              accessibilityLabel={t("installed") + " " + title(item())} />
          </If>
        </View>
        <View class={centeredColumn}>
          <If when={!!item().version}>
            <Button
              testID={id()}
              class={button + " h-8 px-2" + (p.inlineProgress ? " flex-row items-center gap-1" : "")}
              accessibilityLabel={t(action()) + " " + title(item())}
              disabled={
                (item().managed === false && action() === "uninstall") ||
                (item().disabled && action() !== "cancel") ||
                owner().busy() ||
                (owner().active() && (!!p.inlineProgress || !hasTask()))
              }
              onPress={submit}
            >
              <If when={!!p.inlineProgress && owner().active()}>
                <Image src={icon("Loading")} class={"size-3.5 tint-primary" + (reduceMotion() ? "" : " animate-spin")} />
              </If>
              <Text class="text-sm text-primary">{t(action())}</Text>
            </Button>
          </If>
        </View>
      </View>
    )
  }
  return (
    <View class="flex-1 min-h-0">
      <If when={!!p.source.channels}>
        <View class="py-3 pl-3 shrink-0">
          <Segments joined="small" onCard id="static-channels" items={p.source.channels!.items}
            value={p.source.channels!.selected()} onChange={p.source.channels!.select} />
        </View>
      </If>
      <View class={"flex-row items-center border-b pr-[6px] " + appearance.rowLine} style={{ height: 59 }}>
        <View testID="static-library-column" class="flex-1 min-w-0">
          <Text class={heading + " ml-9"} style={{ numberOfLines: 1 }}>{t("versionTable.library")}</Text>
        </View>
        <View class="flex-1 min-w-0" />
        <View testID="static-version-column" class={versionColumn}>
          <Text class={heading}>{t("version")}</Text>
        </View>
        <View testID="static-installed-column" class={centeredColumn}>
          <Text class={heading}>{t("isInstalled")}</Text>
        </View>
        <View testID="static-action-column" class={centeredColumn}>
          <Text class={heading}>{t("action")}</Text>
        </View>
      </View>
      <If when={p.source.catalog().length > 0}>
        <List
          class="flex-1 min-h-0"
          testID="static-catalog"
          accessibilityLabel={t("versions")}
          each={p.source.catalog()}
          estimatedItemSize={59}
          keyExtractor={rowKey}
          onViewableItemsChange={({ viewableItems }) =>
            visible.set(viewableItems.map((v) => rowKey(v.item)))
          }
        >
          {(item) => <Row item={item()} />}
        </List>
      </If>
      <If when={!!p.source.error()}>
        <View class={footer}>
          <Text class="select-text text-sm text-destructive">{p.source.error()}</Text>
          <Action label={t("retry")} onPress={() => void p.source.refresh()} />
        </View>
      </If>
      <If when={!p.source.catalog().length && !p.source.error()}>
        <Empty label={t(p.source.loading() ? p.queryMessages?.loading ?? "loading" : p.queryMessages?.empty ?? "empty")} />
      </If>
      <If when={!p.inlineProgress && detached()}>
        <View class={footer}>
          <Text class={font}>{transfer()?.version}</Text>
          <TransferStatus data={transfer()!} />
          <If when={p.source.active()}>
            <Action
              label={t("cancel")}
              disabled={p.source.busy()}
              onPress={() => void p.source.cancel()}
            />
          </If>
          <If when={!p.source.active()}>
            <Action
              label={t(target() ? "retry" : "refresh")}
              disabled={p.source.busy() || p.source.loading() || target()?.disabled}
              onPress={() => {
                const row = target()
                if (row) void p.source.download(row)
                else void p.source.refresh()
              }}
            />
          </If>
        </View>
      </If>
    </View>
  )
}

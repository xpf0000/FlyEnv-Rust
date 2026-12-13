import { Clipboard, computed, Image, List, signal, Text, View } from "nsh"
import { Button, Progress, Tooltip } from "nsh/base"
import { t, registerMessages } from "../../lang/index"
import { fail, notify } from "../../core/Notification"
import { Action, button, Empty, faint, font, footer } from "../UI/index"
import type { StaticSource, StaticVersion, Transfer } from "./Provider"
import link from "./link.svg"
import installed from "../../../assets/icons/ok.svg"

registerMessages("versionTable", {
  library: ["Library", "库"],
  unmanaged: ["Unmanaged", "未托管"],
  unmanagedTip: [
    "This installation has no FlyEnv receipt and must be managed outside FlyEnv.",
    "此安装没有 FlyEnv 收据，请在 FlyEnv 外管理。",
  ],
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

async function copy(item: StaticVersion) {
  try {
    const response = await Clipboard.writeText(command(item))
    notify(response === "failed" ? "clipboardError" : "copied", undefined, response === "failed")
  } catch (error) {
    fail(error)
  }
}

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
          (phase() && p.data.percent != null ? " " + Math.round(p.data.percent) + "%" : "")}
      </Text>
      <If when={phase()}>
        <Progress
          value={p.data.percent ?? undefined}
          indeterminate={p.data.percent == null}
          accessibilityLabel={t(state()) + " " + detail()}
          trackClass="h-1.5 rounded-full bg-muted"
          indicatorClass="h-full rounded-full bg-primary"
        />
      </If>
    </View>
  )
}

export function StaticTable(p: { source: StaticSource }) {
  const width = signal(900)
  const compact = () => width() < 760
  const heading = () => compact() ? faint : "text-sm font-semibold text-muted-foreground"
  const actionWidth = () => (compact() ? 80 : 120)
  const statusWidth = () => (compact() ? 64 : 120)
  const versionWidth = () => (compact() ? Math.min(110, width() * 0.2) : 200)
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
    const hasTask = () => !!target() && rowKey(item()) === rowKey(target()!)
    const remove = () => item().managed ?? item().installed
    const action = () => {
      if (hasTask() && p.source.active()) return "cancel"
      if (remove()) return "uninstall"
      return hasTask() ? "retry" : "install"
    }
    const submit = () => {
      if (action() === "cancel") void p.source.cancel()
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
        class="flex-row items-center border-b border-border hover:bg-accent"
        style={{ height: 59 }}
      >
        <View class="flex-1 min-w-0 pr-2" style={{ paddingLeft: compact() ? 8 : 36 }}>
          <Button
            testID={"copy-" + id()}
            onPress={() => void copy(item())}
            accessibilityLabel={t("copy") + " " + title(item())}
            tooltip={<RowTip text={command(item())} />}
            class="flex-row items-center gap-2 min-w-0 h-8 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
          >
            <Image src={link} class="size-[18px] shrink-0 tint-foreground" />
            <Text class={font + " flex-1"} style={{ numberOfLines: 1 }}>
              {title(item())}
            </Text>
          </Button>
          <If when={compact() && hasTask()}>
            <TransferStatus data={transfer()!} />
          </If>
        </View>
        <If when={!compact()}>
          <View class="flex-1 min-w-0 pr-3">
            <If when={hasTask()}>
              <TransferStatus data={transfer()!} />
            </If>
          </View>
        </If>
        <View style={{ width: versionWidth(), paddingLeft: compact() ? 0 : 6 }} tooltip={<RowTip text={item().version} />}>
          <Text class={font} style={{ numberOfLines: 1 }}>
            {item().version}
          </Text>
        </View>
        <View class="items-center" style={{ width: statusWidth() }}>
          <If when={item().installed}>
            <Image src={installed} class="size-[18px] tint-success"
              accessibilityLabel={t("installed") + " " + title(item())} />
          </If>
        </View>
        <View class="items-center" style={{ width: actionWidth() }}>
          <If when={!!item().version && item().installed && item().managed === false}>
            <View tooltip={<RowTip text={t("versionTable.unmanagedTip")} />}>
              <Text class={faint} accessibilityLabel={t("versionTable.unmanagedTip")}>
                {t("versionTable.unmanaged")}
              </Text>
            </View>
          </If>
          <If when={!!item().version && (!item().installed || item().managed !== false)}>
            <Button
              testID={id()}
              class={button + " h-8 px-2"}
              accessibilityLabel={t(action()) + " " + title(item())}
              disabled={
                (item().disabled && action() !== "cancel") ||
                p.source.busy() ||
                (p.source.active() && !hasTask())
              }
              onPress={submit}
            >
              <Text class="text-sm text-primary">{t(action())}</Text>
            </Button>
          </If>
        </View>
      </View>
    )
  }
  return (
    <View class="flex-1 min-h-0" onLayout={({ bounds }) => width.set(bounds.size.width)}>
      <View class="flex-row items-center border-b border-border" style={{ height: 59 }}>
        <View class="flex-1" style={{ paddingLeft: compact() ? 8 : 36 }}>
          <Text class={heading()}>{t("versionTable.library")}</Text>
        </View>
        <If when={!compact()}>
          <View class="flex-1" />
        </If>
        <View style={{ width: versionWidth(), paddingLeft: compact() ? 0 : 6 }}>
          <Text class={heading()}>{t("version")}</Text>
        </View>
        <View class="items-center" style={{ width: statusWidth() }}>
          <Text class={heading()}>{t("isInstalled")}</Text>
        </View>
        <View class="items-center" style={{ width: actionWidth() }}>
          <Text class={heading()}>{t("action")}</Text>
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
        <Empty label={t(p.source.loading() ? "loading" : "empty")} />
      </If>
      <If when={detached()}>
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

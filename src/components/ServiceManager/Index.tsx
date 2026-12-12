import { computed, type JSX, Scroll, signal, Text, View, windowSize } from "nsh"
import {
  Button,
  Dialog,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "nsh/base"
import { registerMessages, t } from "../../lang/index"
import {
  Action,
  Badge,
  Empty,
  faint,
  Field,
  font,
  Header,
  IconButton,
  panel,
  row,
  Tip,
} from "../UI/index"
import type { InstalledVersion, ServiceManagerProvider } from "./Provider"

import { Note } from "./Note"
import { Directories } from "./Directories"

registerMessages("serviceTable", {
  open: ["Open installation directory", "打开安装目录"],
  change: ["Change directory", "更换目录"],
  scanFailed: ["Could not refresh installed versions.", "无法刷新已安装版本。"],
  stale: [
    "Last scan failed. Refresh to verify this installation.",
    "上次扫描失败。请刷新以确认此安装。",
  ],
  invalid: ["Unrecognized", "未识别版本"],
  selected: ["Selected", "已选择"],
  pathDirectory: ["Directory in PATH", "目录已在 PATH 中"],
  firstInPath: ["First match", "优先命令"],
  select: ["Select version", "选择版本"],
})

function pathSummary(item: InstalledVersion | null, short = false) {
  const parts: string[] = []
  if (item?.inEnvironment) parts.push(short ? "✓" : t("serviceTable.pathDirectory"))
  if (item?.inPath) parts.push(t("serviceTable.firstInPath"))
  return parts.join(short ? " " : " · ") || (short ? "" : "—")
}

export default function ServiceManager<Item extends InstalledVersion>(p: {
  provider: ServiceManagerProvider<Item>
  tools?: () => JSX.Element
  onVersions?: () => void
  detailActions?: (item: Item, close: () => void) => JSX.Element
}) {
  const packageVersionCounts = computed(() => {
    const counts = new Map<string, number>()
    for (const item of p.provider.installations()) {
      if (item.source === "PoC") counts.set(item.version, (counts.get(item.version) ?? 0) + 1)
    }
    return counts
  })
  const service = () => p.provider.service?.status()
  const running = () => service()?.state === "running"
  const busy = () => p.provider.service?.busy() ?? false
  const detail = signal<Item | null>(null)
  const width = signal(900)
  const componentWidth = 90 * (p.provider.componentColumns?.length ?? 0)
  const wide = () => width() >= 830 + componentWidth
  const showComponents = () => componentWidth > 0 && width() >= 550 + componentWidth
  const compact = () => width() < 650
  const dirsOpen = signal(false),
    note = signal(""),
    noteBusy = signal(false),
    noteError = signal("")
  const pathError = signal<{ bin: string; message: string } | null>(null)
  const openPath = async (bin: string) => {
    pathError.set(null)
    try {
      await p.provider.openInstallation?.(bin)
    } catch (cause) {
      pathError.set({ bin, message: String(cause) })
    }
  }
  let detailSession = 0
  const closeDetail = () => {
    detailSession++
    detail.set(null)
  }
  const openDetail = (v: Item) => {
    detailSession++
    noteBusy.set(false)
    note.set(p.provider.notes?.get(v.bin) ?? "")
    noteError.set("")
    detail.set(v)
  }
  const saveNote = async () => {
    const bin = detail()?.bin
    if (!bin || noteBusy() || !p.provider.notes) return
    const session = detailSession
    noteBusy.set(true)
    noteError.set("")
    try {
      await p.provider.notes.save(bin, note())
      if (detailSession === session) closeDetail()
    } catch (cause) {
      if (detailSession === session) noteError.set(String(cause))
    } finally {
      if (detailSession === session) noteBusy.set(false)
    }
  }
  const versionStyle = () => ({ width: compact() ? 100 : 140, paddingLeft: compact() ? 12 : 36 })
  const serviceStyle = () => ({ width: compact() ? 78 : 110 })
  const actionsStyle = () => ({ width: compact() ? 65 : 100 })
  return (
    <View class={panel} onLayout={({ bounds }) => width.set(bounds.size.width)}>
      <Header
        label={p.provider.name}
        right={
          <IconButton
            id="service-refresh"
            label={t("refresh")}
            name="icon_refresh"
            disabled={p.provider.fetching()}
            onPress={() => void p.provider.scan()}
          />
        }
      >
        <If when={!!p.provider.directories}>
          <IconButton
            name="folder"
            id="service-directories"
            label={t("customDirs")}
            onPress={() => dirsOpen.set(true)}
          />
        </If>
        {p.tools?.()}
      </Header>
      <Scroll class="flex-1">
        <If when={!!p.provider.scanError?.()}>
          <Text class="select-text px-3 py-2 text-sm text-destructive">
            {t("serviceTable.scanFailed") + " " + p.provider.scanError?.()}
          </Text>
        </If>
        <Table accessibilityLabel={t("installedDir")}>
          <TableHeader>
            <TableRow class="h-[58px] items-center border-b border-border">
              <TableHead style={versionStyle()}>
                <Text class="text-sm text-muted-foreground">{t("version")}</Text>
              </TableHead>
              <TableHead class="flex-1 px-3">
                <Text class="text-sm text-muted-foreground">{t("path")}</Text>
              </TableHead>
              <If when={showComponents()}>
                <Each of={p.provider.componentColumns ?? []}>{column =>
                  <TableHead class="w-[90px] items-center"><Text class="text-sm text-muted-foreground">{column().label}</Text></TableHead>
                }</Each>
              </If>
              <If when={wide()}>
                <If when={!!p.provider.notes}>
                  <TableHead class="w-[140px] px-3">
                    <Text class="text-sm text-muted-foreground">{t("note")}</Text>
                  </TableHead>
                </If>
                <If when={!!p.provider.environment}>
                  <TableHead class="w-[100px] items-center">
                    <Text class="text-sm text-muted-foreground">{t("env")}</Text>
                  </TableHead>
                </If>
                <If when={!!p.provider.aliases}>
                  <TableHead class="w-[120px] px-3">
                    <Text class="text-sm text-muted-foreground">{t("alias")}</Text>
                  </TableHead>
                </If>
              </If>
              <If when={!!p.provider.service}>
                <TableHead style={serviceStyle()} class="pl-2">
                  <Text class="text-sm text-muted-foreground">{t("service")}</Text>
                </TableHead>
              </If>
              <TableHead style={actionsStyle()} class="items-center">
                <Text class="text-sm text-muted-foreground">{t("action")}</Text>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <Each of={p.provider.installations()} key={(v) => v.bin}>
              {(item) => {
                const versionClass = () =>
                  p.provider.selected() === item().bin ? "text-sm text-primary" : font
                const rowStatus = () => p.provider.service?.rowStatus
                  ? p.provider.service.rowStatus(item().bin)
                  : service()
                const rowBusy = () => p.provider.service?.busy(item().bin) ?? false
                const rowRunning = () => rowStatus()?.state === "running"
                const live = () => rowRunning() && rowStatus()?.bin === item().bin
                const testSuffix = () =>
                  item().source === "PoC" && packageVersionCounts().get(item().version) === 1
                    ? "poc-" + item().version
                    : encodeURIComponent(item().bin)
                const versionIdentity = () => item().version + " · " + item().bin
                const pick = () => p.provider.selectVersion(item().bin)
                const act = (action: "start" | "stop" | "restart") => {
                  void p.provider.service?.run(action, item().bin)
                }
                return (
                  <TableRow class="min-h-[59px] items-center border-b border-border hover:bg-accent">
                    <TableCell style={versionStyle()}>
                      <Button
                        testID={"select-" + testSuffix()}
                        disabled={p.provider.versionLabelOnly}
                        onPress={pick}
                        accessibilityState={{ selected: p.provider.selected() === item().bin }}
                        accessibilityLabel={p.provider.versionLabelOnly ? versionIdentity() : t("serviceTable.select") + " " + versionIdentity()}
                        tooltip={
                          <Tip
                            text={
                              p.provider.versionLabelOnly ? versionIdentity() : (p.provider.selected() === item().bin
                                ? t("serviceTable.selected")
                                : t("serviceTable.select")) +
                              " · " +
                              versionIdentity()
                            }
                          />
                        }
                        class="h-10 justify-center rounded focus-visible:outline"
                      >
                        <Text
                          testID={"service-version-" + testSuffix()}
                          class={versionClass()}
                          style={{ numberOfLines: 1, textOverflow: "ellipsis-start" }}
                        >
                          {item().version}
                        </Text>
                      </Button>
                    </TableCell>
                    <TableCell class="flex-1 min-w-0 px-3">
                      <Button
                        testID={"open-installation-" + testSuffix()}
                        accessibilityLabel={t("serviceTable.open") + " · " + item().installDir}
                        disabled={!p.provider.openInstallation}
                        onPress={() => void openPath(item().bin)}
                        tooltip={<Tip text={item().installDir} />}
                        class="h-10 justify-center rounded focus-visible:outline"
                      >
                        <Text class={versionClass()} style={{ numberOfLines: 1 }}>
                          {item().installDir}
                        </Text>
                      </Button>
                      <If when={pathError()?.bin === item().bin}>
                        <Text class="text-xs text-destructive">{pathError()?.message}</Text>
                      </If>
                    </TableCell>
                    <If when={showComponents()}>
                      <Each of={p.provider.componentColumns ?? []}>{column =>
                        <TableCell class="w-[90px] items-center"><Text class={versionClass()}>{column().value(item())}</Text></TableCell>
                      }</Each>
                    </If>
                    <If when={wide()}>
                      <If when={!!p.provider.notes}>
                        <TableCell class="w-[140px] px-3">
                          <Note bin={item().bin} notes={p.provider.notes!} />
                        </TableCell>
                      </If>
                      <If when={!!p.provider.environment}>
                        <TableCell class="w-[100px] items-center">
                          <Text testID={"environment-" + testSuffix()} class="text-sm text-success" accessibilityLabel={pathSummary(item())}>
                            {pathSummary(item(), true)}
                          </Text>
                        </TableCell>
                      </If>
                      <If when={!!p.provider.aliases}>
                        <TableCell class="w-[120px] px-3">
                          <Text class={faint} style={{ numberOfLines: 1 }}>
                            {item().aliases?.join(", ")}
                          </Text>
                        </TableCell>
                      </If>
                    </If>
                    <If when={!!p.provider.service}>
                      <TableCell style={serviceStyle()} class="pl-2">
                        <View class={row}>
                          <IconButton
                            name={live() ? "stop2" : "play"}
                            success={live()}
                            id={"service-" + (live() ? "stop" : "start") + "-" + testSuffix()}
                            disabled={
                              rowBusy() ||
                              !rowStatus() ||
                              rowStatus()?.state === "starting" ||
                              rowStatus()?.state === "stopping" ||
                              (!live() && rowRunning() && !p.provider.service?.canSwitchVersion)
                            }
                            label={live() ? t("stop") : t("start")}
                            onPress={() => act(live() ? "stop" : "start")}
                          />
                          <If when={live()}>
                            <IconButton
                              name="icon_refresh"
                              label={t("restart")}
                              disabled={rowBusy()}
                              onPress={() => act("restart")}
                            />
                          </If>
                        </View>
                        <If when={!!p.provider.service?.rowStatus && !!rowStatus()?.error}>
                          <Text class="text-xs text-destructive" style={{ numberOfLines: 2 }}>
                            {rowStatus()?.error}
                          </Text>
                        </If>
                      </TableCell>
                    </If>
                    <TableCell style={actionsStyle()} class="items-center">
                      <IconButton
                        id={"details-" + testSuffix()}
                        name="more1"
                        label={t("details")}
                        onPress={() => openDetail(item())}
                      />
                    </TableCell>
                  </TableRow>
                )
              }}
            </Each>
            <Each of={p.provider.issues?.() ?? []} key={(issue) => issue.bin}>
              {(issue) => (
                <TableRow class="min-h-[59px] items-center border-b border-border">
                  <TableCell style={versionStyle()}>
                    <Text class="text-sm text-destructive">{t("serviceTable.invalid")}</Text>
                  </TableCell>
                  <TableCell class="min-w-0 flex-1 px-3 py-1">
                    <Button
                      testID={"open-invalid-" + encodeURIComponent(issue().bin)}
                      accessibilityLabel={t("serviceTable.open") + " · " + issue().installDir}
                      disabled={!p.provider.openInstallation}
                      onPress={() => void openPath(issue().bin)}
                      tooltip={<Tip text={issue().installDir} />}
                      class="h-8 justify-center rounded focus-visible:outline"
                    >
                      <Text class="text-sm text-destructive" style={{ numberOfLines: 1 }}>
                        {issue().installDir}
                      </Text>
                    </Button>
                    <Text
                      class="select-text text-xs text-muted-foreground"
                      style={{ numberOfLines: 2 }}
                      tooltip={<Tip text={issue().error.message} />}
                    >
                      {issue().error.message || issue().error.code}
                    </Text>
                    <If when={pathError()?.bin === issue().bin}>
                      <Text class="text-xs text-destructive">{pathError()?.message}</Text>
                    </If>
                  </TableCell>
                </TableRow>
              )}
            </Each>
            <Each of={p.provider.staleInstallations?.() ?? []} key={(v) => v.bin}>
              {(item) => (
                <TableRow class="min-h-[59px] items-center border-b border-border">
                  <TableCell style={versionStyle()}>
                    <Text class={faint}>{item().version}</Text>
                  </TableCell>
                  <TableCell class="min-w-0 flex-1 gap-1 px-3">
                    <Text
                      class={faint}
                      style={{ numberOfLines: 1 }}
                      tooltip={<Tip text={item().installDir} />}
                    >
                      {item().installDir}
                    </Text>
                    <Text class={faint}>{t("serviceTable.stale")}</Text>
                  </TableCell>
                </TableRow>
              )}
            </Each>
          </TableBody>
        </Table>
        <If
          when={
            !p.provider.installations().length &&
            !p.provider.issues?.().length &&
            !p.provider.staleInstallations?.().length &&
            !p.provider.scanError?.()
          }
        >
          <Empty
            label={t(p.provider.fetching() ? "loading" : "noInstallations", {
              module: p.provider.name,
            })}
            action={
              <If when={!p.provider.fetching() && !!p.onVersions}>
                <Action label={t("browseVersions")} onPress={() => p.onVersions?.()} />
              </If>
            }
          />
        </If>
      </Scroll>
      <If when={service()?.error}>
        <Text class="select-text px-3 py-2 text-sm text-destructive">{service()?.error}</Text>
      </If>
      <If when={!!p.provider.service}>
        <View class="h-10 flex-row items-center gap-2 border-t border-border px-3">
          <Badge label={t(service()?.state ?? "unknown")} ok={running()} />
          <If
            when={
              running() && !p.provider.installations().some((item) => item.bin === service()?.bin)
            }
          >
            <Action
              label={t("stop")}
              disabled={busy()}
              onPress={() => void p.provider.service?.run("stop", service()?.bin ?? "")}
            />
          </If>
          <If when={service()?.pid}>
            <Text class={faint}>PID {service()?.pid}</Text>
          </If>
        </View>
      </If>
      <Dialog
        open={!!detail()}
        onOpenChange={(open) => {
          if (!open) closeDetail()
        }}
        animation="fade"
        accessibilityLabel={t("details")}
        backdropClass="bg-overlay"
        class="rounded-lg border border-border bg-card p-5"
      >
        <View class="gap-3" style={{ width: Math.min(520, windowSize().width - 70) }}>
          <Text class="text-base font-semibold text-foreground">
            {p.provider.name} {detail()?.version}
          </Text>
          <Scroll style={{ maxHeight: Math.max(80, windowSize().height - 160) }}>
            <View class="gap-3">
              <Each
                of={[
                  ["binary", detail()?.bin],
                  ["sourceDir", detail()?.installDir],
                  ["source", detail()?.source],
                  ...(p.provider.environment ? [["env", pathSummary(detail())]] : []),
                  ...(p.provider.aliases ? [["alias", detail()?.aliases?.join(", ") || "—"]] : []),
                  ...(detail() ? (p.provider.extraDetails?.(detail()!) ?? []) : []),
                ]}
              >
                {(v) => (
                  <View class="gap-1">
                    <Text class={faint}>{t(v()[0] ?? "")}</Text>
                    <Text class={"select-text " + font}>{v()[1]}</Text>
                  </View>
                )}
              </Each>
              <Each of={p.provider.componentColumns ?? []}>{column =>
                <View class="gap-1"><Text class={faint}>{column().label}</Text>
                  <Text class={"select-text " + font}>{detail() ? column().value(detail()!) : ""}</Text>
                </View>
              }</Each>
              <If when={!!p.provider.notes}>
                <View class="flex-row items-center gap-2">
                  <Field
                    placeholder={t("note")}
                    value={note()}
                    disabled={noteBusy()}
                    onChange={(v) => note.set(v.slice(0, 200))}
                    onSubmit={() => void saveNote()}
                  />
                  <Action label={t("save")} disabled={noteBusy()} onPress={() => void saveNote()} />
                </View>
              </If>
              <If when={!!noteError()}>
                <Text class="text-sm text-destructive">{noteError()}</Text>
              </If>
              <If when={!!detail() && !!p.detailActions}>
                {p.detailActions?.(detail()!, closeDetail)}
              </If>
            </View>
          </Scroll>
          <View class="flex-row justify-end">
            <Action label={t("close")} onPress={closeDetail} />
          </View>
        </View>
      </Dialog>
      <If when={dirsOpen() && !!p.provider.directories}>
        <Directories provider={p.provider.directories!} close={() => dirsOpen.set(false)} />
      </If>
    </View>
  )
}

import { CardAppearance } from "../UI/ModuleCard"
import { FlyEnv } from "flyenv-native"
import { computed, effect, type JSX, Scroll, signal, Text, View, type ViewStyle, windowSize } from "nsh"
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
  row,
  Tip,
} from "../UI/index"
import type { InstalledVersion, ServiceManagerProvider } from "./Provider"

import { InstallationPath } from "./InstallationPath"
import { RowButton } from "./RowButton"
import type { AliasInterpreters } from "./AliasInterpreter"
import { AliasDialogs } from "./AliasDialogs"
import { CommandMenu, PathButton } from "./CommandMenu"
import { aliasNames, aliasesFor, changeAlias, commands, inherited, loadCommands, managed, profileProblem, repairProfiles } from "./Commands"
import { Note } from "./Note"
import { Directories, DirectoryButton } from "./Directories"

registerMessages("serviceTable", {
  menuOpen: ["Open", "打开"],
  open: ["Open installation directory", "打开安装目录"],
  change: ["Change directory", "更换目录"],
  scanFailed: ["Could not refresh installed versions.", "无法刷新已安装版本。"],
  stale: [
    "Last scan failed. Refresh to verify this installation.",
    "上次扫描失败。请刷新以确认此安装。",
  ],
  invalid: ["Unrecognized", "未识别版本"],
  versionNotFound: ["Failed to get software version, operation failed.", "未获取到软件版本,操作失败"],
  versionErrorTips: [
    "The version has been installed, but there is an error that prevents it from running, this problem is basically due to missing software dependencies or incorrect dependency version, try to run the command \"brew update && brew upgrade\" to fix it",
    "版本已安装, 但是有错误导致无法运行, 此问题基本都是软件依赖项缺失或者依赖项版本不正确, 可尝试运行命令\"brew update && brew upgrade\"修复",
  ],
  selected: ["Selected", "已选择"],
  pathDirectory: ["Directory in PATH", "目录已在 PATH 中"],
  firstInPath: ["First match", "优先命令"],
  envTips: ["Whether the directory is in PATH", "路径是否已添加到环境变量中"],
  aliasTips: ["Alias used in the terminal", "在终端中使用的别名"],
  select: ["Select version", "选择版本"],
})

export default function ServiceManager<Item extends InstalledVersion>(p: {
  spacious?: boolean | "rows"
  headerHeight?: number
  /** Align the 28pt trigger to the original inline button baseline in a 53pt row. */
  inlineMenu?: boolean
  showServiceStatus?: boolean
  provider: ServiceManagerProvider<Item>
  embedded?: boolean
  interpreters?: AliasInterpreters
  tools?: () => JSX.Element
  onNavigate?: (tab: "service" | "versions") => void
  emptyState?: () => JSX.Element
  emptyWhileFetching?: boolean
  detailActions?: (item: Item, close: () => void) => JSX.Element
}) {
  const moduleId = p.provider.moduleId ?? ""
  const inAppEnvironment = (item: InstalledVersion) => managed(item.bin, item.installDir) ||
    !!p.provider.inDesktopEnvironment?.(item, commands.state()?.desktopPaths ?? [])
  function pathSummary(item: InstalledVersion | null) {
    const parts: string[] = []
    if (item && inAppEnvironment(item)) parts.push(t("commands.managed"))
    if (item && inherited(item)) parts.push(t("serviceTable.pathDirectory"))
    if (item?.inPath) parts.push(t("serviceTable.firstInPath"))
    return parts.join(" · ") || "—"
  }
  const appearance = CardAppearance()
  const activeMenu = signal("")
  const aliasItem = signal<Item | null>(null)
  effect(() => {
    if (moduleId && (p.provider.installations().length || (p.provider.issueDetails && p.provider.issues?.().length))) void loadCommands()
  })
  const packageVersionCounts = computed(() => {
    const counts = new Map<string, number>()
    for (const item of p.provider.installations()) {
      if (item.source === "PoC") counts.set(item.version, (counts.get(item.version) ?? 0) + 1)
    }
    return counts
  })
  const service = () => p.provider.service?.status()
  const running = () => service()?.state === "running"
  const missingRunningRow = () => running() &&
    !p.provider.installations().some(item => item.bin === service()?.bin)
  const busy = () => p.provider.service?.busy() ?? false
  const detail = signal<Item | null>(null)
  const target = signal("")
  const width = signal(900)
  const scrollX = signal(0)
  const rowColumn = p.provider.rowColumn
  const scrollColumns = !!rowColumn || ((!p.embedded || p.provider.scrollActions) && !!p.provider.keepColumns)
  const fixedColumns = scrollColumns && !p.provider.scrollActions
  const loadingIcon = scrollColumns ? "Loading" : "icon_refresh"
  const componentWidth = 90 * (p.provider.componentColumns?.length ?? 0)
  const wide = () => p.provider.keepColumns || width() >= 830 + componentWidth
  const showComponents = () => componentWidth > 0 && (p.provider.keepColumns || width() >= 550 + componentWidth)
  const compact = () => !p.provider.keepColumns && width() < 650
  const rowControlsOnly = () => !!p.provider.service?.rowControlsOnly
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
    note.set(p.provider.notes?.get(v.bin, v) ?? "")
    noteError.set("")
    detail.set(v)
  }
  const saveNote = async () => {
    const item = detail()
    if (!item || noteBusy() || !p.provider.notes) return
    const bin = item.bin
    if (
      !p.provider
        .installations()
        .some((v) => v.bin === bin && v.version === item.version && v.installDir === item.installDir)
    ) {
      noteError.set(t("serviceTable.stale"))
      return
    }
    const session = detailSession
    noteBusy.set(true)
    noteError.set("")
    try {
      await p.provider.notes.save(bin, note().trim(), item)
      if (detailSession === session) closeDetail()
    } catch (cause) {
      if (detailSession === session) noteError.set(String(cause))
    } finally {
      if (detailSession === session) noteBusy.set(false)
    }
  }
  const versionStyle = () => ({ width: compact() ? 100 : p.embedded && wide() ? 200 : 140, paddingLeft: compact() ? 12 : 36 })
  const serviceWidth = () => rowControlsOnly() ? 100 : compact() ? 78 : 110
  const servicePadding = () => rowControlsOnly() ? "pl-3" : compact() ? "pl-1" : "pl-[10px]"
  const actionsWidth = () => compact() ? 65 : p.embedded && wide() ? 150 : 100
  const noteWidth = () => wide() && p.provider.notes ? 140 : 0
  const optionalWidth = () =>
    (showComponents() ? componentWidth : 0) +
    (wide()
      ? (p.provider.notes ? 140 : 0) +
        (p.provider.environment ? 100 : 0) +
        (p.provider.aliases ? 120 : 0)
      : 0)
  const gridWidth = () => Math.max(width() - 2, versionStyle().width + 80 + (rowColumn?.width ?? 0) + optionalWidth() +
    (p.provider.service ? serviceWidth() : 0) + actionsWidth())
  const fixedOffset = () => Math.min(0, width() - 2 + scrollX() - gridWidth())
  // Select triggers and hover buttons can draw above translated control cells.
  function triggerCell(length: number, trailing: () => number, content: JSX.Element) {
    if (!rowColumn?.clipTrigger && !(fixedColumns && componentWidth > 0)) {
      return <TableCell style={{ width: length }} class="items-center">{content}</TableCell>
    }
    const visible = () => Math.max(0, Math.min(length, length + trailing() + fixedOffset()))
    return (
      <TableCell style={{ width: length }} class="px-0 items-start">
        <View class="overflow-hidden" style={{ width: visible() }}>
          <View class="items-center" style={{ width: length }}>{content}</View>
        </View>
      </TableCell>
    )
  }
  const fixed = (length: number): ViewStyle => fixedColumns ? {
    width: length,
    zIndex: 1,
    transform: [{ translateX: fixedOffset() }],
  } : { width: length }
  const fixedEdge = (leading: boolean) => (
    <If when={fixedColumns && leading && fixedOffset() < 0}>
      <View class="absolute -left-[10px] inset-y-0 w-[10px]"
        style={{ pointerEvents: "none", backgroundImage: "linear-gradient(to right, transparent, rgba(0, 0, 0, 0.08))" }} />
    </If>
  )
  const fixedSurface = fixedColumns ? " relative self-stretch justify-center bg-card" : ""
  const fixedRowSurface = fixedColumns ? fixedSurface +
    (p.provider.pathOverflow ? " group-hover/installed:bg-dropdown-focus" : " group-hover/installed:bg-muted") : ""
  const tableHeading = appearance.heading
  const installedRow = (p.spacious ? "min-h-[59px]" : "min-h-[53px]") +
    " group/installed items-center border-b " + appearance.rowLine + " " +
    (p.provider.pathOverflow ? "hover:bg-dropdown-focus" : "hover:bg-muted")

  return (
    <View class={p.embedded ? "flex-1 min-h-0 min-w-0" : appearance.panel} onLayout={({ bounds }) => width.set(bounds.size.width)}>
      <If when={!p.embedded}>
      <Header spacious={p.spacious === true} minHeight={p.headerHeight}
        right={
          <RowButton
            size={24}
            spinning={p.provider.fetching()}
            id="service-refresh"
            label={t("refresh")}
            name="icon_refresh"
            disabled={p.provider.fetching()}
            onPress={() => void p.provider.scan()}
          />
        }
      >
        <View class="flex-row items-center">
          <Text class={p.spacious || p.provider.keepColumns ? appearance.title : "text-base text-foreground"}>{p.provider.name}</Text>
          <If when={!!p.provider.directories}>
            <DirectoryButton open={() => {
              // Opening a directory is an explicit choice of the service tab.
              p.onNavigate?.("service")
              dirsOpen.set(true)
            }} />
          </If>
        </View>
        {p.tools?.()}
      </Header>
      </If>
      <If when={!!moduleId && commands.unavailable()}>
        <Action id="reload-command-path" label={t("commands.retryRead")} onPress={() => void loadCommands()} />
      </If>
      <If when={!!moduleId && !!profileProblem()}>
        <View class="flex-row items-center gap-3 px-3 py-2">
          <Text class="flex-1 text-sm text-destructive">{profileProblem()}</Text>
          <Action id="repair-profiles" label={t("commands.retry")} disabled={!commands.state() || commands.pending().includes("")}
            onPress={() => void repairProfiles()} />
        </View>
      </If>
      <ServiceTableViewport width={scrollColumns ? gridWidth() : undefined} onScroll={scrollX.set}>
      <Scroll class="min-h-0 flex-1" bounces={false}>
        <If when={!!p.provider.scanError?.()}>
          <Text class="select-text px-3 py-2 text-sm text-destructive">
            {t("serviceTable.scanFailed") + " " + p.provider.scanError?.()}
          </Text>
        </If>
        <Table accessibilityLabel={t("installedDir")}>
          <TableHeader>
            <TableRow class={(p.spacious ? "h-[59px]" : "h-[53px]") + " items-center border-b " + appearance.rowLine}>
              <TableHead style={versionStyle()}>
                <Text class={tableHeading}>{t("version")}</Text>
              </TableHead>
              <TableHead class="flex-1 px-3">
                <Text class={tableHeading}>{t("path")}</Text>
              </TableHead>
              <If when={wide() && !!p.provider.notes}>
                <TableHead class="w-[140px] px-3">
                  <Text class={tableHeading}>{t("note")}</Text>
                </TableHead>
              </If>
              {rowColumn && <TableHead style={{ width: rowColumn.width }} class="items-center">
                <Text class={tableHeading}>{rowColumn.label}</Text>
              </TableHead>}
              <If when={showComponents()}>
                <Each of={p.provider.componentColumns ?? []}>
                  {(column) => (
                    <TableHead class="w-[90px] items-center">
                      <Text class={tableHeading}>{column().label}</Text>
                    </TableHead>
                  )}
                </Each>
              </If>
              <If when={wide()}>
                <If when={!!p.provider.environment}>
                  <TableHead class="w-[100px] items-center">
                    <Text
                      class={tableHeading}
                      tooltip={<Tip text={t("serviceTable.envTips")} fileTool />}
                    >
                      {t("env")}
                    </Text>
                  </TableHead>
                </If>
                <If when={!!p.provider.aliases}>
                  <TableHead testID="service-alias-heading" class="w-[120px] px-3">
                    <Text
                      class={tableHeading}
                      tooltip={<Tip text={t("serviceTable.aliasTips")} fileTool />}
                    >
                      {t("alias")}
                    </Text>
                  </TableHead>
                </If>
              </If>
              <If when={!!p.provider.service}>
                <TableHead testID="service-controls-heading" style={fixed(serviceWidth())} class={"pl-3" + fixedSurface}>
                  {fixedEdge(true)}
                  <Text class={tableHeading}>{t("service")}</Text>
                </TableHead>
              </If>
              <TableHead testID="service-actions-heading" style={fixed(actionsWidth())} class={"items-center" + fixedSurface}>
                {fixedEdge(!p.provider.service)}
                <Text class={tableHeading}>{t("action")}</Text>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <Each
              of={p.provider.installations()}
              key={(v) => JSON.stringify([v.bin, v.installDir, v.version])}
            >
              {(item) => {
                const selected = () => p.provider.selected() === item().bin
                const current = () => p.provider.service ? !rowControlsOnly() && selected() :
                  p.provider.highlightEnvironment === "none" ? false :
                  p.provider.highlightEnvironment ? inherited(item()) : inAppEnvironment(item())
                const versionClass = () => (current() ? "text-sm text-[#409eff]" : appearance.body)
                const rowStatus = () =>
                  p.provider.service?.rowStatus ? p.provider.service.rowStatus(item().bin) : service()
                const rowBusy = () => p.provider.service?.busy(item().bin) ?? false
                const rowRunning = () => rowStatus()?.state === "running"
                const live = () => rowRunning() && rowStatus()?.bin === item().bin
                const testSuffix = () =>
                  item().source === "PoC" && packageVersionCounts().get(item().version) === 1
                    ? "poc-" + item().version
                    : encodeURIComponent(item().bin)
                const versionIdentity = () => item().version + " · " + item().bin
                const aliases = () => aliasNames(item())
                const pick = () => p.provider.selectVersion(item().bin)
                const transitioning = () =>
                  rowStatus()?.state === "starting" || rowStatus()?.state === "stopping"
                const disabled = () =>
                  !item().version ||
                  !item().installDir ||
                  !rowStatus() ||
                  rowBusy() ||
                  transitioning() ||
                  (!live() && rowRunning() && !p.provider.service?.canSwitchVersion)
                // One exclusive service can lock every row. Show progress only on its target.
                const working = () =>
                  (rowBusy() || transitioning()) &&
                  (!!p.provider.service?.rowStatus ||
                    item().bin === (target() || rowStatus()?.bin || p.provider.selected()))
                const act = async (action: "start" | "stop" | "restart") => {
                  const service = p.provider.service
                  if (!service || disabled()) return
                  const bin = item().bin
                  if (!service.rowStatus) target.set(bin)
                  try {
                    await service.run(action, bin)
                  } finally {
                    if (!service.rowStatus && target() === bin) target.set("")
                  }
                }
                return (
                  <TableRow class={installedRow}>
                    <TableCell style={versionStyle()}>
                      <Button
                        testID={"select-" + testSuffix()}
                        disabled={p.provider.versionLabelOnly}
                        onPress={pick}
                        selected={p.provider.announceSelection ? selected() : undefined}
                        accessibilityState={{ selected: selected() }}
                        accessibilityLabel={
                          p.provider.versionLabelOnly
                            ? versionIdentity()
                            : t("serviceTable.select") + " " + versionIdentity()
                        }
                        tooltip={
                          <Tip
                            text={
                              p.provider.versionLabelOnly
                                ? versionIdentity()
                                : (selected()
                                    ? t("serviceTable.selected")
                                    : t("serviceTable.select")) +
                                  " · " +
                                  versionIdentity()
                            }
                          />
                        }
                        class="h-10 justify-center rounded active:opacity-70 focus-visible:outline"
                      >
                        <Text
                          testID={"service-version-" + testSuffix()}
                          class={versionClass()}
                          style={{ numberOfLines: 1, textOverflow: "ellipsis" }}
                        >
                          {item().version}
                        </Text>
                      </Button>
                    </TableCell>
                    <TableCell class="flex-1 min-w-0 px-3">
                      <InstallationPath suffix={testSuffix()} directory={item().installDir}
                        disabled={!p.provider.openInstallation} open={() => void openPath(item().bin)}
                        overflow={p.provider.pathOverflow} textClass={versionClass() + " group-hover:text-[#fdab1f]"} />
                      <If when={pathError()?.bin === item().bin}>
                        <Text class="text-xs text-destructive">{pathError()?.message}</Text>
                      </If>
                    </TableCell>
                    <If when={wide() && !!p.provider.notes}>
                      <TableCell class="w-[140px] px-3">
                        <Note bin={item().bin} row={item()} notes={p.provider.notes!} />
                      </TableCell>
                    </If>
                    {rowColumn && triggerCell(rowColumn.width, () => optionalWidth() - noteWidth(),
                      rowColumn.content(item()))}
                    <If when={showComponents()}>
                      <Each of={p.provider.componentColumns ?? []}>
                        {(column) => (
                          <TableCell class="w-[90px] items-center">
                            <Text class={versionClass()}>{column().value(item())}</Text>
                          </TableCell>
                        )}
                      </Each>
                    </If>
                    <If when={wide()}>
                      <If when={!!p.provider.environment}>
                        {triggerCell(100, () => p.provider.aliases ? 120 : 0,
                          <PathButton inAppEnvironment={inAppEnvironment} module={moduleId} item={item()} suffix={testSuffix()} summary={pathSummary(item())} />)}
                      </If>
                      <If when={!!p.provider.aliases}>
                        <TableCell class="w-[120px] px-3">
                          <Text
                            class={appearance.body}
                            style={{ numberOfLines: 1 }}
                            tooltip={aliases() ? <Tip text={aliases()} /> : undefined}
                          >
                            {aliases()}
                          </Text>
                        </TableCell>
                      </If>
                    </If>
                    <If when={!!p.provider.service}>
                      <TableCell style={fixed(serviceWidth())} class={servicePadding() + fixedRowSurface}>
                        {fixedEdge(true)}
                        <View class={rowControlsOnly() ? "flex-row items-center gap-3" : row}>
                          <RowButton
                            name={working() ? loadingIcon : live() ? "stop2" : "play"}
                            compact={rowControlsOnly()}
                            size={(fixedColumns || rowControlsOnly()) && working() ? 14 : 22}
                            revealOnHover={!working() && !live() && (rowControlsOnly() || !selected())}
                            id={"service-" + (live() ? "stop" : "start") + "-" + testSuffix()}
                            disabled={disabled()}
                            spinning={working()}
                            label={working() ? t("loading") : live() ? t("stop") : t("start")}
                            onPress={() => void act(live() ? "stop" : "start")}
                          />
                          <If when={live() && !working()}>
                            <RowButton
                              id={"service-restart-" + testSuffix()}
                              compact={rowControlsOnly()}
                              name="icon_refresh"
                              label={t("restart")}
                              disabled={disabled()}
                              onPress={() => void act("restart")}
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
                    <TableCell style={fixed(actionsWidth())} class={"items-center" + fixedRowSurface}>
                      {fixedEdge(!p.provider.service)}
                      <If when={!!moduleId} else={
                        <RowButton id={"details-" + testSuffix()} name="more1"
                          label={t("details")} onPress={() => openDetail(item())} />
                      }>
                        <CommandMenu inAppEnvironment={inAppEnvironment} module={moduleId} item={item()} suffix={testSuffix()} active={activeMenu}
                          inlineBaseline={p.inlineMenu}
                          commandsFirst={p.provider.commandsFirst} actions={p.provider.rowActions?.(item())}
                          open={p.provider.openInstallation ? () => void openPath(item().bin) : undefined}
                          details={() => openDetail(item())} alias={() => aliasItem.set(item())} />
                      </If>
                    </TableCell>
                  </TableRow>
                )
              }}
            </Each>
            {/* Issues belong to this scan, even if every candidate failed. Stale rows stay separate. */}
            <Each of={p.provider.issues?.() ?? []} key={(issue) => JSON.stringify([issue.bin, issue.installDir])}>
              {(issue, index) => {
                const display = () => ({
                  ...issue(), version: p.provider.issueVersion?.(issue()) ?? "", unverified: true,
                })
                const suffix = () => encodeURIComponent(issue().bin)
                const message = () =>
                  !p.provider.issueDetails?.rawError && issue().error.causeCode === "unrecognizedVersion" ? t("serviceTable.versionErrorTips") :
                    issue().error.message || issue().error.code || t("serviceTable.invalid")
                return (
                  <TableRow class={installedRow}>
                    <TableCell style={versionStyle()}>
                      <If when={p.provider.issueVersion?.(issue())}>
                        {(version) => <Text testID={"invalid-version-" + encodeURIComponent(issue().bin)}
                          class={faint} style={{ numberOfLines: 1 }} tooltip={<Tip text={version()} />}>{version()}</Text>}
                      </If>
                    </TableCell>
                    <TableCell class="min-w-0 flex-1 px-3">
                      <InstallationPath suffix={suffix()} directory={issue().installDir}
                        disabled={!p.provider.openInstallation} open={() => void openPath(issue().bin)}
                        overflow={p.provider.pathOverflow} error={message()} keepColumns={p.provider.keepColumns}
                        below={(!p.provider.keepColumns || rowControlsOnly() || p.provider.pathOverflow) &&
                          p.provider.installations().length + index() < 3}
                        textClass={p.provider.issueDetails?.neutralPath || p.provider.issueVersion?.(issue()) ? appearance.body : appearance.invalidPath} />
                      <If when={pathError()?.bin === issue().bin}>
                        <Text class="text-xs text-destructive">{pathError()?.message}</Text>
                      </If>
                    </TableCell>
                    {rowColumn && <>
                      <TableCell style={{ width: noteWidth() }} />
                      <TableCell style={{ width: rowColumn.width }} class="items-center">
                        {rowColumn.issueContent?.(issue())}
                      </TableCell>
                    </>}
                    <If when={!!p.provider.issueDetails} else={
                      <TableCell style={{ width: optionalWidth() - (rowColumn ? noteWidth() : 0) }} />
                    }>
                      <TableCell style={{ width: noteWidth() }} class="px-3">
                        <Note bin={issue().bin} row={display()} notes={p.provider.notes!} />
                      </TableCell>
                      <TableCell class="w-[100px] items-center">
                        <PathButton readOnly inAppEnvironment={inAppEnvironment} module={moduleId} item={display()} suffix={suffix()} summary={message()} />
                      </TableCell>
                      <TableCell class="w-[120px] px-3">
                        <Text class={appearance.body} style={{numberOfLines: 1}}>{aliasNames(display())}</Text>
                      </TableCell>
                    </If>
                    <If when={!!p.provider.service}>
                      <TableCell style={fixed(serviceWidth())} class={servicePadding() + fixedRowSurface}>
                        {fixedEdge(true)}
                        <RowButton
                          compact={rowControlsOnly()}
                          name="play"
                          label={t("serviceTable.invalid")}
                          disabled
                          revealOnHover
                        />
                      </TableCell>
                    </If>
                    <TableCell style={fixed(actionsWidth())} class={"items-center" + fixedRowSurface}>
                      {fixedEdge(!p.provider.service)}
                      <If when={!!p.provider.issueDetails}>
                        <CommandMenu readOnly inlineBaseline={p.inlineMenu} inAppEnvironment={inAppEnvironment} module={moduleId} item={display()} suffix={suffix()} active={activeMenu}
                          commandsFirst actions={p.provider.issueActions?.(issue()) ?? []} details={() => {}} alias={() => {}} />
                      </If>
                    </TableCell>
                  </TableRow>
                )
              }}
            </Each>
            <Each of={p.provider.staleInstallations?.() ?? []} key={(v) => v.bin}>
              {(item) => (
                <TableRow class={installedRow}>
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
          <If when={!!p.emptyState && (p.emptyWhileFetching || !p.provider.fetching())} else={<Empty
            label={t(p.provider.fetching() ? "loading" : "noInstallations", {
              module: p.provider.name,
            })}
            action={
              <If when={!p.provider.fetching() && !!p.onNavigate}>
                <Action label={t("browseVersions")} onPress={() => p.onNavigate?.("versions")} />
              </If>
            }
          />}>
            {scrollColumns ? <View style={{ width: width() - 2 }}>{p.emptyState?.()}</View> : p.emptyState?.()}
          </If>
        </If>
      </Scroll>
      </ServiceTableViewport>
      <If when={!p.embedded && p.provider.fetching() && !!p.provider.installations().length}>
        <View
          class="absolute inset-x-0 bottom-0 items-center justify-center bg-card/75" style={{ top: p.embedded ? 0 : 58, pointerEvents: "box-only" }}
          accessibilityState={{ busy: true }}
          accessibilityLabel={t("loading")}
        >
          <RowButton name="icon_refresh" label={t("loading")} disabled spinning />
        </View>
      </If>
      <If when={!rowControlsOnly() && service()?.error}>
        <Text class="select-text px-3 py-2 text-sm text-destructive">{service()?.error}</Text>
      </If>
      <If when={!!p.provider.service && ((!rowControlsOnly() && p.showServiceStatus !== false) || missingRunningRow())}>
        <View class="h-10 flex-row items-center gap-2 border-t border-border px-3">
          <Badge label={t(service()?.state ?? "unknown")} ok={running()} />
          <If when={missingRunningRow()}>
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
      <If when={!!aliasItem()}>
        <AliasDialogs module={moduleId} item={aliasItem()!}
          rows={() => aliasesFor(aliasItem()!.bin)}
          interpreters={p.interpreters}
          change={(id, name, interpreter) => changeAlias(moduleId, aliasItem()!.bin, id, name, interpreter)}
          reveal={id => FlyEnv.revealAlias(id)}
          close={() => aliasItem.set(null)} />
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
                  ...(p.provider.aliases ? [["alias", (detail() && aliasNames(detail()!)) || "—"]] : []),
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
              <Each of={p.provider.componentColumns ?? []}>
                {(column) => (
                  <View class="gap-1">
                    <Text class={faint}>{column().label}</Text>
                    <Text class={"select-text " + font}>
                      {detail() ? column().value(detail()!) : ""}
                    </Text>
                  </View>
                )}
              </Each>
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
              <If when={!!detail() && !!p.detailActions}>{p.detailActions?.(detail()!, closeDetail)}</If>
            </View>
          </Scroll>
          <View class="flex-row justify-end">
            <Action id="service-close-detail" label={t("close")} onPress={closeDetail} />
          </View>
        </View>
      </Dialog>
      <If when={dirsOpen() && !!p.provider.directories}>
        <Directories provider={p.provider.directories!} close={() => dirsOpen.set(false)} />
      </If>
    </View>
  )
}

function ServiceTableViewport(p: { width?: number; onScroll(x: number): void; children?: JSX.Element }) {
  if (p.width === undefined) return p.children
  return <Scroll testID="service-table-scroll" horizontal bounces={false}
    class="min-h-0 flex-1" onScroll={({ offset }) => p.onScroll(offset.x)}>
    <View class="h-full" style={{ width: p.width }}>{p.children}</View>
  </Scroll>
}

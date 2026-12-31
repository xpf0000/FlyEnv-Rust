import { CardAppearance } from "../UI/ModuleCard"
import installedIcon from "../../../assets/icons/ok.svg"
import warningIcon from "../../../assets/icons/element-plus/Warning.svg"
import { effect, Image, Scroll, signal, Text, untracked, View } from "nsh"
import { Button, Link, Table, TableBody, TableCell, TableHead, TableHeader, TableRow, Tooltip } from "nsh/base"
import { locale, registerMessages, t } from "../../lang/index"
import { copyCommand } from "./Copy"
import type { VersionManagerProvider } from "./Provider"
import { Action, button, Empty, faint, font, Tip } from "../UI/index"
import { packageCommand, type Manager, type ManagerCatalog } from "./PackageSources"
import { CleanupOldVersions } from "./brew/CleanupOldVersions"

registerMessages("managerCatalog", {
  brewMissing: ["is not found", "未检测到"],
  brewInstall: ["To install Homebrew, click the install button to proceed", "如需安装 Homebrew, 可点击安装按钮进行安装"],
  brewGuide: ["You can also click on this link", "也可以点击此链接"],
  brewDocumentation: ["Follow the documentation to install.", "按照文档说明自行安装. 使用国内链接安装时, 注意不要跳过Homebrew-Core. 需要完整安装"],
  brewUnavailable: ["At this location {bin}, Homebrew executable files were detected.\nHowever, FlyEnv cannot call them. Error message:\n{error}", "在此位置{bin}, 检测到 Homebrew 的可执行文件. \n但是FlyEnv 无法调用. 错误信息: \n{error}"],
  library: ["Library", "库"],
  available: ["Available version", "可用版本"],
  exited: ["Package command exited with code {code}.", "包管理器命令已退出，返回码为 {code}。"],
  unknown: ["Could not determine whether this package is installed.", "无法确认此软件包是否已安装。"],
  inactive: ["Inactive", "未激活"],
  active: ["Active", "已激活"],
  missing: ["{manager} was not found.", "未找到 {manager}。"],
  timeout: ["The {manager} catalog query timed out.", "读取 {manager} 目录超时。"],
  invalid: ["{manager} returned an unreadable catalog.", "无法解析 {manager} 返回的目录。"],
  unsupported: ["{manager} is unavailable on this platform.", "此平台无法使用 {manager}。"],
  failed: ["Could not read the {manager} catalog.", "无法读取 {manager} 目录。"],
  retained: ["Showing the last successful result.", "显示上次读取成功的结果。"],
  partialEmpty: ["No packages could be confirmed.", "未能确认软件包信息。"],
  tap: ["Add official tap {tap}", "添加官方 tap {tap}"],
  repair: ["Repair", "修复"],
  trustRequired: [
    "Homebrew has not trusted this formula. Click Repair to trust it in the built-in terminal.",
    "Homebrew 尚未信任此配方。点击「修复」可在内置终端中信任此配方。",
  ],
  tapMissing: ["The official Homebrew tap is missing.", "尚未添加官方 Homebrew tap。"],
  confirm: ["Run this package operation?\n{command}", "执行以下软件包操作？\n{command}"],
  empty: ["No available version", "无可用版本"],
  portNotFound: ["is not found.", "未检测到"],
  portInstructions: ["Install Macports, you can click on this link", "如想安装 Macports, 可以点击此链接"],
  portDocumentation: ["Follow the documentation to install.", "按照文档说明进行安装."],
  update: ["Update", "更新"],
  updateFailed: [
    "Some Homebrew update information could not be loaded. Refresh the list and try again.",
    "部分 Homebrew 更新信息加载失败，请刷新列表后重试。",
  ],
})

const brewLink = "h-5 px-[3px] justify-center focus-visible:outline disabled:opacity-50"

function PackageTip(p: { text: string }) {
  return <Tooltip delay={600} placement="top" class="rounded bg-foreground px-3 py-1.5">
    <Text class="font-mono text-base text-card" style={{ lineHeight: 24 }}>{p.text}</Text>
  </Tooltip>
}

const oldPortIndexNotice =
  "Warning: port definitions are more than two weeks old, consider updating them by running 'port selfupdate'."

export function ManagerTable(p: {
  spacious?: boolean
  insetLibrary?: boolean
  copyMessage?: string
  loadingMessage?: string
  manager: Manager
  catalog: ManagerCatalog
  operations?: VersionManagerProvider["operations"]
}) {
  const width = signal(640)
  const port = () => p.manager === "port"
  const formulaNames = () => !port() && !!p.operations?.showFormulaNames
  const taps = () => p.catalog.tap ?? p.catalog
  const visibleWarnings = () => [...(p.catalog.data()?.warnings ?? []), ...(p.catalog.tap?.data()?.warnings ?? [])]
    .filter(line => port() ? line !== oldPortIndexNotice : !line.startsWith("catalogFormat:"))
  const presence = () => port() && !!p.operations?.portPresenceOnly
  effect(() => {
    if (port() || taps().loading()) return
    const problem = taps().error()
    if (problem ? problem.code !== "tapMissing" : !taps().data()) return
    let mounted = true
    untracked(() => p.operations?.checkTap?.(() => mounted))
    return () => { mounted = false }
  })
  const inline = () => !p.insetLibrary && (!!p.operations?.inlineBrew || port())
  const fixedPort = () => port() && p.insetLibrary && width() >= 610
  const versionWidth = () => fixedPort() ? 200 : formulaNames() ? Math.min(150, width() * 0.21) : Math.min(port() ? 200 : 150, width() * 0.24)
  const installedWidth = () => formulaNames() ? Math.min(130, width() * 0.16) : Math.min(port() ? 120 : 170, width() * 0.24)
  // The original Homebrew table gives its flexible columns minimum widths of 80 and 210.
  // Element Plus allocates the surplus to the two flexible cells, 80:210.
  // Rounding goes to the first cell. Retain the compact fallback below 610 pt.
  const actionWidth = () => fixedPort() ? 120 : p.insetLibrary && width() >= 610
    ? Math.floor((width() - versionWidth() - installedWidth()) * 210 / 290)
    : formulaNames() ? Math.min(190, width() * 0.28) : port() ? Math.min(120, width() * 0.23)
    : Math.min(width() * (inline() ? 0.52 : 0.46), (width() - versionWidth() - installedWidth()) * 210 / 290)
  const appearance = CardAppearance()
  const heading = () => width() < 650 ? faint : p.spacious
    ? "text-[13px] font-medium text-muted-foreground" : appearance.heading
  const actionText = p.spacious ? "text-[13px] text-primary" : "text-sm text-primary"
  const rowHeight = () => p.spacious ? "min-h-[55.2px]" : inline() ? "min-h-[55px]" : "min-h-[49.2px]"
  const library = () => p.insetLibrary && width() >= 610
    ? "min-w-0 flex-1 pl-9 pr-6" : "min-w-0 flex-1 pr-2 " + (width() < 650 ? "pl-3" : "pl-9")
  const name = () => (p.manager === "brew" ? "Homebrew" : "MacPorts")
  const busy = () => port() ? !!p.operations?.portBusy?.() : !!p.operations?.brewBusy?.()
  const failureKey = (code: string) =>
    (
      ({
        tapMissing: "tapMissing",
        managerMissing: "missing",
        managerTimeout: "timeout",
        catalogFormat: "invalid",
        unsupported_platform: "unsupported",
      }) as Record<string, string>
    )[code] ?? "failed"
  const missingBrew = () => !port() && p.catalog.error()?.code === "managerMissing"
  const brokenBrew = () => !port() && p.catalog.error()?.code === "brewUnavailable"
  const diagnostic = () => {
    const [bin, ...error] = (p.catalog.error()?.message ?? "").split("\n")
    return t("managerCatalog.brewUnavailable", { bin, error: error.join("\n") })
  }
  const missingPort = () => port() && p.catalog.error()?.code === "managerMissing"
  return (
    <View class="flex-1 min-h-0" onLayout={({ bounds }) => width.set(bounds.size.width)}>
      <If when={missingPort()}><MacPortsHelp /></If>
      <If when={missingBrew()}>
        <BrewHelp disabled={busy() || p.catalog.loading() || !p.operations?.setupBrew}
          install={() => p.operations?.setupBrew?.(locale() === "zh-CN")} />
      </If>
      <If when={brokenBrew()}>
        <Scroll class="flex-1 p-5" testID="brew-unavailable">
          <Text class={font + " font-mono leading-6 select-text"}>{diagnostic()}</Text>
        </Scroll>
      </If>
      <If when={!missingPort() && !missingBrew() && !brokenBrew()}>
      <If when={p.catalog.error()}>
        <View class="gap-1 p-3 border-b border-border">
          <Text class="text-sm text-destructive">
            {t("managerCatalog." + failureKey(p.catalog.error()?.code ?? ""), { manager: name() })}
          </Text>
          <Text class={"select-text " + faint}>{p.catalog.error()?.message}</Text>
          <If
            when={
              p.manager === "brew" &&
              p.catalog.error()?.code === "tapMissing" &&
              !!p.operations?.tap
            }
          >
            <Action
              id="catalog-add-tap"
              label={t("managerCatalog.tap", { tap: p.operations?.tap ?? "" })}
              disabled={p.catalog.loading() || busy()}
              onPress={() => p.operations?.prepare?.()}
            />
          </If>
          <If when={!!p.catalog.data()}>
            <Text class={faint}>{t("managerCatalog.retained")}</Text>
          </If>
        </View>
      </If>
      <If when={!port() && !!p.operations?.tap && (
        (!!p.catalog.tap && taps().error()?.code === "tapMissing") ||
        (!taps().error() && taps().data()?.missingTap === p.operations?.tap)
      )}>
        <View class="flex-row items-center px-3 py-1">
          <Action id="catalog-add-tap" label={t("managerCatalog.tap", { tap: p.operations?.tap ?? "" })}
            disabled={taps().loading() || busy()} onPress={() => p.operations?.prepare?.()} />
        </View>
      </If>
      <If when={!port() && !!p.catalog.updates?.error()}>
        <UpdateWarning error={p.catalog.updates?.error() ?? ""} />
      </If>
      <Each of={visibleWarnings()}>
        {warning => <Text class="select-text px-3 py-1 text-sm text-muted-foreground">{warning()}</Text>}
      </Each>
      <Scroll class={p.catalog.data()?.rows.length ? "flex-1 min-h-0" : p.spacious ? "h-[59px] shrink-0" : "h-[53px] shrink-0"}>
        <Table accessibilityLabel={name()}>
          <TableHeader>
            <TableRow class={(p.spacious || inline() ? "h-[59px]" : "h-[53px]") + " items-center border-b " + appearance.rowLine}>
              <TableHead class={library()}>
                <Text class={heading()}>{t("managerCatalog.library")}</Text>
              </TableHead>
              <TableHead style={{ width: versionWidth() }} class="px-3">
                <Text class={heading()}>{t(port() ? "version" : "managerCatalog.available")}</Text>
              </TableHead>
              <TableHead style={{ width: installedWidth() }} class="items-center px-2">
                <Text class={heading()}>{t("isInstalled")}</Text>
              </TableHead>
              <If when={!!p.operations?.run}>
                <TableHead style={{ width: actionWidth() }} class="items-center px-2">
                  <Text class={heading()}>{t("action")}</Text>
                </TableHead>
              </If>
            </TableRow>
          </TableHeader>
          <TableBody>
            <Each
              of={p.catalog.data()?.rows ?? []}
              key={(r) => JSON.stringify([r.name, r.version])}
            >
              {(row) => {
                // The library copies the original short command. Confirmation shows
                // the pinned manager path and exact arguments used by the PTY.
                const trust = () => !port() && !!row().trustRequired
                const showTap = () => trust() && !formulaNames()
                const displayName = () => trust() || (formulaNames() && row().name.startsWith(p.operations?.tap + "/"))
                  ? row().name.split("/").pop()! : row().name
                const actionLabel = () => t(trust() ? "managerCatalog.repair" : row().installed.length ? "uninstall" : "install")
                const command = () => {
                  const program = p.catalog.data()?.program
                  return packageCommand(p.manager, row(), port() && !presence() && !program?.elevated ? program : undefined)
                }
                const snapshot = () => port() ? undefined : p.catalog.updates?.get(row().name)
                const versions = () => snapshot()?.installedVersions
                // Show the revision when the stable label alone would match an installed keg.
                const available = () => {
                  const value = snapshot()
                  return value?.eligible && value.installedVersions.includes(row().version)
                    ? value.availableVersion : row().version
                }
                const conflict = () => row().conflictingFormula
                const conflictText = () => {
                  const tap = conflict()?.split("/").slice(0, -1).join("/")
                  const source = !tap || tap === "homebrew/core" ? "Homebrew Core" : tap
                  return p.operations?.conflictTip?.(source) ?? source
                }
                const warningText = () => conflict() ? conflictText() : t(trust() && p.operations?.run
                  ? "managerCatalog.trustRequired" : "managerCatalog.unknown")
                const checkmark = () => (!port() || presence()) && row().installationKnown && !!row().installed.length && !versions()?.length
                const reason = () => snapshot()?.reason
                const blocked = () => !!conflict() || !row().installationKnown || !!p.catalog.error() || p.catalog.loading() || busy()
                const upgrade = () => {
                  const value = snapshot()
                  if (!blocked() && value?.outdated && value.eligible) p.operations?.upgrade?.(row(), value)
                }
                return (
                  <TableRow class={"items-center border-b " + appearance.rowLine + " " + appearance.rowHover + " " + rowHeight()}>
                    <TableCell class={library()}>
                      <Button
                        testID={
                          "copy-catalog-" +
                          p.manager +
                          "-" +
                          encodeURIComponent(row().name) +
                          "-" +
                          encodeURIComponent(row().version)
                        }
                        accessibilityLabel={t("copy") + " · " + row().name}
                        disabled={!command() || !!p.catalog.error()}
                        onPress={() => void copyCommand(command(), p.copyMessage)}
                        tooltip={<PackageTip text={command() || row().name} />}
                        class="min-w-0 min-h-8 justify-center rounded focus-visible:outline"
                      >
                        <Text class={appearance.body + " hover:text-warning"} style={{ numberOfLines: formulaNames() ? 3 : 1 }}>
                          {displayName()}
                        </Text>
                        <If when={showTap()}>
                          <Text class="text-xs text-muted-foreground" style={{ numberOfLines: 1 }}>
                            {row().name.slice(0, row().name.lastIndexOf("/"))}
                          </Text>
                        </If>
                      </Button>
                    </TableCell>
                    <TableCell style={{ width: versionWidth() }} class="px-3">
                      <Text
                        class={appearance.body}
                        style={{ numberOfLines: 1 }}
                        tooltip={available() ? <Tip text={available()} /> : undefined}
                      >
                        {available()}
                      </Text>
                    </TableCell>
                    <TableCell style={{ width: installedWidth() }} class={"items-center px-2 " + (port() ? "gap-1" : "")}>
                      <If when={!!conflict() || !row().installationKnown} else={
                        <If when={checkmark()} else={
                          <Text class={appearance.body + " text-center"} style={port() ? {} : { lineHeight: 25.76 }}>
                            {(versions()?.length ? versions()! : row().installed).join(", ")}
                          </Text>
                        }>
                          <Image testID={p.manager + "-installed-" + encodeURIComponent(row().name)}
                            accessibilityLabel={t("installed")} src={installedIcon} class="size-[18px] tint-success" />
                        </If>
                      }>
                        <View testID={(conflict() ? "brew-conflict-" : "catalog-warning-" + p.manager + "-") + encodeURIComponent(row().name)}
                          accessibilityLabel={warningText()} tooltip={<Tip text={warningText()} />}>
                          <Image src={warningIcon} class="size-[18px] tint-warning" />
                        </View>
                      </If>
                      <If
                        when={
                          p.manager === "port" && !presence() &&
                          row().installationKnown &&
                          !!row().installed.length
                        }
                      >
                        <Text class={faint}>
                          {row().active
                            ? t("managerCatalog.active") + " · " + row().active
                            : t("managerCatalog.inactive")}
                        </Text>
                      </If>
                    </TableCell>
                    <If when={!!p.operations?.run}>
                      <TableCell style={{ width: actionWidth() }}
                        class="flex-row flex-wrap justify-center items-center gap-3 px-2 py-2">
                        <If when={!!p.operations?.upgrade && !!snapshot()?.outdated}>
                          <Button testID={"upgrade-brew-" + encodeURIComponent(row().name)}
                            accessibilityLabel={t("managerCatalog.update")} class={brewLink}
                            disabled={blocked() || !snapshot()?.eligible} onPress={upgrade}>
                            <Text class={actionText}>{t("managerCatalog.update")}</Text>
                          </Button>
                        </If>
                        <If when={!!p.operations?.cleanup && (versions()?.length ?? 0) > 1 && reason() !== "identity"}>
                          <CleanupOldVersions id={"cleanup-brew-" + encodeURIComponent(row().name)}
                            snapshot={snapshot()!} disabled={blocked()}
                            confirm={value => {
                              if (!blocked() && value === snapshot()) p.operations?.cleanup?.(row(), value)
                            }} />
                        </If>
                        <Button
                          testID={(trust() ? "repair-trust-" : "change-" + p.manager + "-") + encodeURIComponent(row().name)}
                          accessibilityLabel={actionLabel() + (trust() ? " · " + row().name : "")}
                          class={port() && !presence() ? button + " h-8 px-2" : brewLink}
                          disabled={trust() ? !!p.catalog.error() || p.catalog.loading() || busy() : blocked()}
                          onPress={() => p.operations?.run?.(p.manager, row())}
                        >
                          <Text class={actionText}>{actionLabel()}</Text>
                        </Button>
                      </TableCell>
                    </If>
                  </TableRow>
                )
              }}
            </Each>
          </TableBody>
        </Table>
      </Scroll>
      <If when={!p.catalog.data()?.rows.length && !p.catalog.error()}>
        <View class="flex-1 min-h-0 justify-center">
          <Empty
            label={t(
              p.catalog.loading()
                ? p.loadingMessage ?? "loading"
                : visibleWarnings().length
                  ? "managerCatalog.partialEmpty"
                  : "managerCatalog.empty",
            )}
          />
        </View>
      </If>
      </If>
    </View>
  )
}

function BrewHelp(p: { disabled: boolean; install(): void }) {
  const zh = () => locale() === "zh-CN"
  const guide = () => "https://flyenv.com/" + (zh() ? "zh/" : "") + "guide/getting-started.html#macos-1"
  const text = font + " font-mono leading-6 select-text"
  return <Scroll class="flex-1" testID="brew-missing">
    <View class="p-5 items-start">
      <View class="flex-row items-center gap-2">
        <If when={zh()}><Text class={text}>{t("managerCatalog.brewMissing")}</Text></If>
        <Link testID="brew-site" class="focus-visible:outline" href="https://brew.sh/" accessibilityLabel="Homebrew">
          <Text class="text-sm leading-6 text-[#4096ff]">Homebrew</Text>
        </Link>
        <If when={!zh()}><Text class={text}>{t("managerCatalog.brewMissing")}</Text></If>
      </View>
      <Text class={text}>{t("managerCatalog.brewInstall")}</Text>
      <Text class={text}>{t("managerCatalog.brewGuide")}</Text>
      <Link testID="brew-install-help" class="focus-visible:outline" href={guide()} accessibilityLabel={guide()}>
        <Text class="text-sm leading-6 text-[#4096ff]">{guide()}</Text>
      </Link>
      <Text class={text}>{t("managerCatalog.brewDocumentation")}</Text>
      <Button testID="brew-install" class={button + " mt-5 h-8 px-[15px] rounded bg-primary hover:bg-primary-hover"}
        disabled={p.disabled} accessibilityLabel={t("install")} onPress={p.install}>
        <Text class="text-sm text-primary-foreground">{t("install")}</Text>
      </Button>
    </View>
  </Scroll>
}

function MacPortsHelp() {
  const link = (id: string, label: string, url: string) =>
    <Link testID={id} accessibilityLabel={label} href={url} class="focus-visible:outline">
      <Text class="font-mono text-sm text-primary">{label}</Text>
    </Link>
  const text = font + " font-mono leading-6"
  return <View class="flex-1 p-5" testID="macports-missing">
    <View class="flex-row items-center gap-1">
      <If when={locale() !== "en"}><Text class={text}>{t("managerCatalog.portNotFound")}</Text></If>
      {link("macports-site", "Macports", "https://www.macports.org/")}
      <If when={locale() === "en"}><Text class={text}>{t("managerCatalog.portNotFound")}</Text></If>
    </View>
    <Text class={text}>{t("managerCatalog.portInstructions")}</Text>
    {link("macports-install-help", "https://www.macports.org/install.php", "https://www.macports.org/install.php")}
    <Text class={text}>{t("managerCatalog.portDocumentation")}</Text>
  </View>
}

export function UpdateWarning(p: { error: string }) {
  return <View testID="brew-update-warning" class="min-h-[68.5px] flex-row items-center gap-[14px] bg-brew-warning/10 px-[18px] py-2">
    <View class="size-6 rounded-full items-center justify-center bg-brew-warning">
      <Text class="text-base font-semibold text-primary-foreground">!</Text>
    </View>
    <View class="flex-1 gap-1">
      <Text class="text-base text-brew-warning">{t("managerCatalog.updateFailed")}</Text>
      <Scroll style={{ maxHeight: 100 }}>
        <Text class="select-text text-sm text-brew-warning">{p.error}</Text>
      </Scroll>
    </View>
  </View>
}

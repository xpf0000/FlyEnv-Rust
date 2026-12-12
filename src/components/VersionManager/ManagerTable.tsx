import { Clipboard, Scroll, signal, Text, View } from "nsh"
import { Button, Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "nsh/base"
import { registerMessages, t } from "../../lang/index"
import { fail, notify } from "../../core/Notification"
import type { VersionManagerProvider } from "./Provider"
import { Action, button, Empty, faint, font, Tip } from "../UI/index"
import { packageCommand, type Manager, type ManagerCatalog } from "./PackageSources"

registerMessages("managerCatalog", {
  library: ["Library", "库"],
  available: ["Available version", "可用版本"],
  exited: ["Package command exited with code {code}.", "包管理器命令已退出，返回码为 {code}。"],
  unknown: ["Unknown", "未知"],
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
  tapMissing: ["The official Homebrew tap is missing.", "尚未添加官方 Homebrew tap。"],
  confirm: ["Run this package operation?\n{command}", "执行以下软件包操作？\n{command}"],
  empty: ["No matching packages", "没有匹配的软件包"],
})

async function copy(command: string) {
  if (!command) return
  try {
    const status = await Clipboard.writeText(command)
    notify(status === "failed" ? "clipboardError" : "copied", undefined, status === "failed")
  } catch (error) {
    fail(error)
  }
}

export function ManagerTable(p: {
  manager: Manager
  catalog: ManagerCatalog
  operations?: VersionManagerProvider["operations"]
}) {
  const width = signal(640)
  const port = () => p.manager === "port"
  const versionWidth = () => Math.min(port() ? 200 : 150, width() * 0.24)
  const installedWidth = () => Math.min(port() ? 120 : 170, width() * 0.24)
  // The original Homebrew table gives its flexible columns minimum widths of 80 and 210.
  const actionWidth = () => port() ? Math.min(120, width() * 0.23)
    : Math.min(width() * 0.46, (width() - versionWidth() - installedWidth()) * 210 / 290)
  const heading = () => width() < 650 ? faint : "text-sm font-semibold text-muted-foreground"
  const library = () => "min-w-0 flex-1 pr-2 " + (width() < 650 ? "pl-3" : "pl-9")
  const name = () => (p.manager === "brew" ? "Homebrew" : "MacPorts")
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
  return (
    <View class="flex-1 min-h-0" onLayout={({ bounds }) => width.set(bounds.size.width)}>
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
              disabled={p.catalog.loading()}
              onPress={() => p.operations?.prepare()}
            />
          </If>
          <If when={!!p.catalog.data()}>
            <Text class={faint}>{t("managerCatalog.retained")}</Text>
          </If>
        </View>
      </If>
      <Each of={p.catalog.data()?.warnings ?? []}>
        {(warning) => (
          <Text class="select-text px-3 py-1 text-sm text-muted-foreground">{warning()}</Text>
        )}
      </Each>
      <Scroll class="flex-1">
        <Table accessibilityLabel={name()}>
          <TableHeader>
            <TableRow class="h-[53px] items-center border-b border-border">
              <TableHead class={library()}>
                <Text class={heading()}>{t("managerCatalog.library")}</Text>
              </TableHead>
              <TableHead style={{ width: versionWidth() }} class="px-3">
                <Text class={heading()}>{t(port() ? "version" : "managerCatalog.available")}</Text>
              </TableHead>
              <TableHead style={{ width: installedWidth() }} class="items-center px-2">
                <Text class={heading()}>{t("installed")}</Text>
              </TableHead>
              <If when={!!p.operations}>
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
                const command = () => {
                  const program = p.catalog.data()?.program
                  return packageCommand(p.manager, row(), port() && !program?.elevated ? program : undefined)
                }
                return (
                  <TableRow class="min-h-[49.2px] items-center border-b border-border hover:bg-accent">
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
                        onPress={() => void copy(command())}
                        tooltip={<Tip fileTool text={command() || row().name} />}
                        class="min-w-0 min-h-8 justify-center rounded focus-visible:outline"
                      >
                        <Text class={font + " hover:text-warning"} style={{ numberOfLines: 1 }}>
                          {row().name}
                        </Text>
                      </Button>
                    </TableCell>
                    <TableCell style={{ width: versionWidth() }} class="px-3">
                      <Text
                        class={font}
                        style={{ numberOfLines: 1 }}
                        tooltip={<Tip text={row().version} />}
                      >
                        {row().version}
                      </Text>
                    </TableCell>
                    <TableCell style={{ width: installedWidth() }} class="items-center gap-1 px-2">
                      <Text class={font}>
                        {!row().installationKnown
                          ? t("managerCatalog.unknown")
                          : row().installed.join(", ")}
                      </Text>
                      <If
                        when={
                          p.manager === "port" &&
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
                    <If when={!!p.operations}>
                      <TableCell style={{ width: actionWidth() }} class="items-center px-2">
                        <Button
                          testID={"change-" + p.manager + "-" + encodeURIComponent(row().name)}
                          accessibilityLabel={t(row().installed.length ? "uninstall" : "install")}
                          class={button + " h-8 px-2"}
                          disabled={
                            !row().installationKnown || !!p.catalog.error() || p.catalog.loading()
                          }
                          onPress={() => p.operations?.run(p.manager, row())}
                        >
                          <Text class="text-sm text-primary">{t(row().installed.length ? "uninstall" : "install")}</Text>
                        </Button>
                      </TableCell>
                    </If>
                  </TableRow>
                )
              }}
            </Each>
          </TableBody>
        </Table>
        <If when={!p.catalog.data()?.rows.length && !p.catalog.error()}>
          <Empty
            label={t(
              p.catalog.loading()
                ? "loading"
                : p.catalog.data()?.warnings.length
                  ? "managerCatalog.partialEmpty"
                  : "managerCatalog.empty",
            )}
          />
        </If>
      </Scroll>
    </View>
  )
}

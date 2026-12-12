import { Clipboard, Scroll, signal, Text, View } from "nsh"
import { Button, Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "nsh/base"
import { registerMessages, t } from "../../lang/index"
import { fail, notify } from "../../core/Notification"
import type { VersionManagerProvider } from "./Provider"
import { Action, Empty, faint, font, Tip } from "../UI/index"
import { packageCommand, type Manager, type ManagerCatalog } from "./PackageSources"

registerMessages("managerCatalog", {
  library: ["Library", "库"],
  available: ["Available version", "可用版本"],
  installed: ["Installed versions", "已安装版本"],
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
  const versionWidth = () => Math.min(150, width() * 0.25)
  const installedWidth = () => Math.min(170, width() * 0.32)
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
            <TableRow class="h-[58px] items-center border-b border-border">
              <TableHead class="min-w-0 flex-1 pl-6">
                <Text class={faint}>{t("managerCatalog.library")}</Text>
              </TableHead>
              <TableHead style={{ width: versionWidth() }} class="px-2">
                <Text class={faint}>{t("managerCatalog.available")}</Text>
              </TableHead>
              <TableHead style={{ width: installedWidth() }} class="px-2">
                <Text class={faint}>{t("managerCatalog.installed")}</Text>
              </TableHead>
              <If when={!!p.operations}>
                <TableHead class="w-[104px] px-2">
                  <Text class={faint}>{t("action")}</Text>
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
                const command = () => packageCommand(p.manager, row(), p.manager === "brew" ? undefined : p.catalog.data()?.program)
                return (
                  <TableRow class="min-h-[59px] items-center border-b border-border hover:bg-accent">
                    <TableCell class="min-w-0 flex-1 pl-6 pr-2">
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
                        <Text class={font} style={{ numberOfLines: 1 }}>
                          {row().name}
                        </Text>
                      </Button>
                    </TableCell>
                    <TableCell style={{ width: versionWidth() }} class="px-2">
                      <Text
                        class={font}
                        style={{ numberOfLines: 1 }}
                        tooltip={<Tip text={row().version} />}
                      >
                        {row().version}
                      </Text>
                    </TableCell>
                    <TableCell style={{ width: installedWidth() }} class="gap-1 px-2">
                      <Text class={font}>
                        {!row().installationKnown
                          ? t("managerCatalog.unknown")
                          : row().installed.join(", ") || "—"}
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
                      <TableCell class="w-[104px] px-2">
                        <Action
                          id={"change-" + p.manager + "-" + encodeURIComponent(row().name)}
                          label={t(row().installed.length ? "uninstall" : "install")}
                          disabled={
                            !row().installationKnown || !!p.catalog.error() || p.catalog.loading()
                          }
                          onPress={() => p.operations?.run(p.manager, row())}
                        />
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

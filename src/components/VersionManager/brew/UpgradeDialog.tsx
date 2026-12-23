import { Image, reduceMotion, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Checkbox, Dialog } from "nsh/base"
import type { BrewUpgradePreview } from "../../../bridge/Wire"
import { locale, registerMessages, t } from "../../../lang"
import { button } from "../../UI"
import { icon } from "../../UI/icons"

registerMessages("brewUpgradeDialog", {
  confirm: ["Confirm update", "确认更新"],
  unlink: ["Unlink and update", "解除链接并更新"],
  conflict: ["Conflicting Homebrew links", "Homebrew 命令链接冲突"],
  effect: [
    "Updating will remove the global command links listed above. The packages and data stay installed, but terminal commands may change. Links will not be restored automatically if the update fails.",
    "更新前将解除以上软件包的全局命令链接。软件和数据会保留，但终端命令可能受影响。即使更新失败，也不会自动恢复链接。",
  ],
  warning: [
    "Updating first stops related services and may change the version and installation path. You must manually update configuration files, extensions, environment variables and other related settings, and start services yourself. Continue?",
    "更新会先停止相关服务，并可能改变版本和安装路径。更新后的配置文件、扩展及环境变量等关联设置需要您手动处理，服务也需要手动启动。是否继续？",
  ],
  keep: ["Keep old versions for this update", "此次升级保留旧版本"],
  cleanup: [
    "Homebrew may clean old versions of this and other packages. Rollback may require reinstalling. Stop services using old paths and check startup groups, PHP settings and extensions before continuing. Your Homebrew cleanup settings apply.",
    "Homebrew 可能清理此配方及其他包的旧版本。回退可能需要重新安装。请先停止使用旧路径的服务，并检查启动组、PHP 配置和扩展。实际清理范围取决于你的 Homebrew 设置。",
  ],
  series: [
    "This update changes the PHP release series. Check configuration and extension compatibility manually.",
    "本次更新将跨 PHP 版本系列，请自行确认配置文件和扩展的兼容性。",
  ],
  impact: [
    "Potentially affected formulae. Stop related services running outside FlyEnv.",
    "可能受影响的配方。请先停止在 FlyEnv 外运行的相关服务。",
  ],
  stops: ["Services to stop", "将停止的服务"],
  none: ["No related managed services are running.", "没有正在运行的相关受管服务。"],
})

const rack = (path: string) => path.split("/").at(-1)
const series = (version: string) => version.split(".").slice(0, 2).join(".")
const body = "text-sm text-dialog-foreground"
const warning = "text-sm text-dialog-warning"
const line = { lineHeight: 21 }
// At the original 568pt body width the AppKit Chinese text needs slightly wider tracking.
const paragraph = () => ({ ...line, letterSpacing: locale() === "zh-CN" ? 0.2 : 0 })
const action = button + " h-8 px-[15px] border rounded"

export function UpgradeDialog(p: {
  preview: BrewUpgradePreview
  warnSeries?: boolean
  cancel(): void
  confirm(keepOldVersions: boolean): void
}) {
  // One mounted decision belongs to one prepared preview. Do not persist its cleanup choice.
  const keep = signal(true)
  const expanded = signal(false)
  const { snapshot, targets } = p.preview
  const conflicts = snapshot.conflicts?.map(item => item.formula + " " + item.version).join(", ") ?? ""
  const confirmLabel = () => conflicts ? t("brewUpgradeDialog.unlink") : t("brewUpgradeDialog.confirm")
  const selected = rack(snapshot.formula)
  const others = snapshot.affectedRacks.map(rack).filter(name => name !== selected)
  const impact = () => t("brewUpgradeDialog.impact") + " (" + others.length + ")"
  const changesSeries = p.warnSeries && snapshot.installedVersions.some(
    version => series(version) !== series(snapshot.availableVersion))
  let decided = false
  const finish = (accepted: boolean) => {
    if (decided) return
    decided = true
    if (accepted) p.confirm(keep())
    else p.cancel()
  }
  return (
    <Dialog testID="brew-upgrade-dialog" backdropTestID="brew-upgrade-backdrop" role="alertdialog"
      accessibilityLabel={t("brewUpgradeDialog.confirm")} accessibilityDescription={t("brewUpgradeDialog.warning")}
      animation={reduceMotion() ? "none" : "fade"} backdropClass="bg-black/50"
      onOpenChange={({ open }) => { if (!open) finish(false) }}
      class="mx-auto mb-auto rounded bg-dialog p-4 shadow-lg"
      style={{ width: Math.min(600, windowSize().width * 0.9), marginTop: windowSize().height * 0.15 }}>
      <View class="h-[40.5px] flex-row justify-between items-start">
        <Text testID="brew-upgrade-title" class="flex-1 text-lg text-foreground" style={{ lineHeight: 24 }}>{t("brewUpgradeDialog.confirm")}</Text>
        <Button testID="brew-upgrade-close" accessibilityLabel={t("close")} onPress={() => finish(false)}
          class={button + " group -mr-4 -mt-4 size-12"}>
          <Image src={icon("close")} class="size-3 tint-disabled group-hover:tint-primary" />
        </Button>
      </View>
      <Scroll testID="brew-upgrade-content" style={{ maxHeight: windowSize().height * 0.85 - 40.5 - 48 - 3 * 16 }}>
        <View>
          <If when={!!conflicts}>
            <View class="mb-4">
              <Text testID="brew-link-conflict" class={warning + " font-semibold"} style={line}>{t("brewUpgradeDialog.conflict")}</Text>
              <Text class={body} style={line}>{conflicts}</Text>
              <Text class={warning} style={paragraph()}>{t("brewUpgradeDialog.effect")}</Text>
            </View>
          </If>
          <Text testID="brew-upgrade-warning" class={body + " mb-4"} style={paragraph()}>{t("brewUpgradeDialog.warning")}</Text>
          <Checkbox testID="brew-upgrade-keep" accessibilityLabel={t("brewUpgradeDialog.keep")}
            checked={keep()} onChange={({ checked }) => keep.set(checked === true)}
            class="h-8 self-start flex-row items-center gap-2 group focus-visible:ring-2 focus-visible:ring-ring"
            indicatorClass="size-3.5 rounded-sm border border-input items-center justify-center group-hover:border-primary checked:bg-primary checked:border-primary transition-colors"
            indicator={<Text class="text-xs text-primary-foreground">{keep() ? "✓" : ""}</Text>}>
            <Text class={keep() ? "text-sm text-primary" : body} style={{ ...line, letterSpacing: 0.15 }}>{t("brewUpgradeDialog.keep")}</Text>
          </Checkbox>
          <If when={!keep()}>
            <Text testID="brew-upgrade-cleanup" class={warning + " my-2"} style={paragraph()}>{t("brewUpgradeDialog.cleanup")}</Text>
          </If>
          <Text class={body + " font-semibold"} style={line}>{snapshot.formula}</Text>
          <Text testID="brew-upgrade-versions" class={body + " mt-2"} style={line}>
            {snapshot.installedVersions.join(", ") + " → " + snapshot.availableVersion}
          </Text>
          <If when={changesSeries}>
            <Text testID="brew-upgrade-series" class={warning + " mt-2"} style={line}>{t("brewUpgradeDialog.series")}</Text>
          </If>
          <If when={others.length > 0}>
            <Button testID="brew-upgrade-impact" accessibilityLabel={impact()} expanded={expanded()}
              class={button + " mt-4 items-start"} onPress={() => expanded.update(open => !open)}>
              <Text class={body} style={line}>{impact()}</Text>
            </Button>
            <If when={expanded()}>
              <Scroll testID="brew-upgrade-racks" class="mt-2 max-h-28">
                <Text class={body} style={line}>{others.join(", ")}</Text>
              </Scroll>
            </If>
          </If>
          <Text class={body + " mt-4 mb-2"} style={line}>{t("brewUpgradeDialog.stops")}</Text>
          <View class="pl-5">
            <If when={!targets.length}>
              <Text class={body} style={line}>{t("brewUpgradeDialog.none")}</Text>
            </If>
            <Each of={targets} key={item => item.module + ":" + item.pid}>
              {item => <Text class={body} style={line}>{item().module + " " + item().version + " — " + item().bin}</Text>}
            </Each>
          </View>
        </View>
      </Scroll>
      <View class="flex-row justify-end gap-3 pt-4">
        <Button testID="brew-upgrade-cancel" accessibilityLabel={t("cancel")}
          class={action + " border-border"} onPress={() => finish(false)}>
          <Text class={body + " font-medium"}>{t("cancel")}</Text>
        </Button>
        <Button testID="brew-upgrade-confirm" accessibilityLabel={confirmLabel()}
          class={action + " border-primary bg-primary hover:bg-primary-hover"} onPress={() => finish(true)}>
          <Text class="text-sm font-medium text-primary-foreground">{confirmLabel()}</Text>
        </Button>
      </View>
    </Dialog>
  )
}

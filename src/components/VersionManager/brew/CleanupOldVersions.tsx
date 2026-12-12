import { effect, Image, signal, Text, View } from "nsh"
import { Button, Popover } from "nsh/base"
import type { BrewFormulaSnapshot } from "../../../bridge"
import { registerMessages, t } from "../../../lang"
import { button } from "../../UI"
import { icon } from "../../UI/icons"

registerMessages("brewCleanup", {
  action: ["Clean old versions", "清理旧版本"],
  warning: [
    "Clean eligible old versions of {formula}? Homebrew keeps the newest version and may skip versions still in use. Services, startup groups and extensions using removed paths may need reconfiguration.",
    "清理 {formula} 可删除的旧版本？Homebrew 会保留最新版，也可能跳过仍被引用的旧版。使用已删除路径的服务、启动组和扩展可能需要重新配置。",
  ],
})

export function CleanupOldVersions(p: {
  id: string
  snapshot: BrewFormulaSnapshot
  disabled: boolean
  confirm(snapshot: BrewFormulaSnapshot): void
}) {
  // Confirmation belongs to the displayed set of kegs. A refresh or a new
  // operation must not transfer it to a different snapshot of the same row.
  const selected = signal<BrewFormulaSnapshot | null>(null)
  const visible = () => !p.disabled && !!selected() && selected() === p.snapshot
  effect(() => { if (selected() && !visible()) selected.set(null) })
  const confirm = () => {
    const row = selected()
    if (!row || !visible()) return
    selected.set(null)
    p.confirm(row)
  }
  return (
    <Popover placement="bottom" offset={13} open={visible()}
      onOpenChange={({ open }) => selected.set(open && !p.disabled ? p.snapshot : null)}
      popupClass="w-[340px] rounded border border-border bg-popover p-3 shadow-md"
      trigger={
        <Button testID={p.id} accessibilityLabel={t("brewCleanup.action")} disabled={p.disabled}
          class="h-5 px-[3px] justify-center focus-visible:outline disabled:opacity-50">
          <Text class="text-sm text-brew-warning">{t("brewCleanup.action")}</Text>
        </Button>
      }>
      <View class="gap-2">
        <View class="flex-row items-center gap-1.5">
          <Image src={icon("QuestionFilled")} class="size-[14px] tint-brew-warning" />
          <Text class="flex-1 text-base text-popover-foreground" style={{ lineHeight: 22.4 }}>
            {t("brewCleanup.warning", { formula: p.snapshot.formula })}
          </Text>
        </View>
        <View class="flex-row justify-end gap-2">
          <Button testID="brew-cleanup-cancel" class={button + " h-6 px-3"} onPress={() => selected.set(null)}>
            <Text class="text-xs text-popover-foreground">{t("cancel")}</Text>
          </Button>
          <Button testID="brew-cleanup-confirm" disabled={!visible()} onPress={confirm}
            class={button + " h-6 bg-primary hover:bg-primary-hover px-3"}>
            <Text class="text-xs text-primary-foreground">{t("brewCleanup.action")}</Text>
          </Button>
        </View>
      </View>
    </Popover>
  )
}

import { platform, Text, View } from "nsh"
import { Button, Tooltip } from "nsh/base"
import type { GroupPower } from "../../core/AppModules"
import { t } from "../../lang/index"
import { Glyph } from "../../components/UI/index"

export default function TitleBar(p: {
  groupPower?: GroupPower
  folded: boolean
  openAppLog(): void
  canExpand: boolean
  fold(): void
  exit(): void
}) {
  function Tool(q: {
    id: string
    icon: string
    size: number
    label: string
    press?: () => void
    showTip?: boolean
    disabled?:boolean
    active?:boolean
  }) {
    return (
      <View
        tooltip={
          q.showTip === false ? undefined : (
            <Tooltip
              placement={p.folded ? "right" : "bottom"}
              delay={800}
              class="rounded-md border border-border bg-popover px-2 py-1"
            >
              <Text class="text-xs text-popover-foreground">{q.label}</Text>
            </Tooltip>
          )
        }
      >
        <Button
          testID={"sidebar-" + q.id}
          accessibilityLabel={q.label}
          disabled={!q.press || q.disabled}
          onPress={() => q.press?.()}
          class="size-[30px] rounded-full items-center justify-center hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40"
        >
          <Glyph name={q.icon} size={q.size} active={q.active} />
        </Button>
      </View>
    )
  }
  return (
    <View
      class={p.folded ? "items-center gap-2" : "flex-row items-center justify-between"}
      style={{
        paddingTop: platform.os === "macos" ? 30 : 11,
        paddingBottom: 12,
        paddingHorizontal: p.folded ? 0 : 15,
      }}
    >
      <Tool id="exit" icon="exit" size={16} label={t("exit")} press={p.exit} />
      <Tool id="app-log" icon="log" size={16} label={t("appLog")} press={p.openAppLog} />
      <Tool id="group" icon="switch" size={24} label={p.groupPower?.label() ?? t("startupGroupUnavailable")}
        disabled={p.groupPower?.disabled()} active={p.groupPower?.running()}
        press={p.groupPower ? () => { void p.groupPower!.toggle() } : undefined} />
      <Each of={[p.folded + "/" + p.canExpand]} key={(state) => state}>
        {() => (
          <Tool
            id="fold"
            icon={p.folded ? "expand" : "fold"}
            size={p.folded ? 16 : 22}
            label={t(p.folded ? "expand" : "collapse")}
            press={p.canExpand ? p.fold : undefined}
            showTip={p.canExpand}
          />
        )}
      </Each>
    </View>
  )
}

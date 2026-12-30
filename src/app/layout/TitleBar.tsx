import { colorScheme, Image, platform, signal, View, type ViewRef } from "nsh"
import { Button, HoverCard, type HoverCardProps } from "nsh/base"
import type { GroupPower } from "../../core/AppModules"
import { t } from "../../lang/index"
import { icon } from "../../components/UI/icons"
import { cardShadow } from "../../components/UI/ModuleCard"
import { PopperArrow, PopperText, popoverPanel } from "../../components/UI/Popper"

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
    hint?: string
    press?: () => void
    showTip?: boolean
    disabled?: boolean
    active?: boolean
  }) {
    let trigger: ViewRef | undefined
    const center = signal<number | undefined>(undefined)
    // The leftmost popover can be clamped to the edge of the window.
    const position: HoverCardProps["onPosition"] = ({ bounds }) => {
      if (p.folded) return
      void trigger?.measure().then(frame => {
        if (frame) center.set(frame.pagePosition.x + frame.bounds.size.width / 2 - bounds.origin.x)
      })
    }
    // Each Aside/Index.vue popover has its own 800ms delay, also when
    // crossing directly from another tool with its hint already open.
    return (
      <HoverCard placement={p.folded ? "right" : "bottom"}
        class="rounded-[14px] hover:bg-sidebar-tool-hover"
        open={q.showTip === false ? false : undefined}
        openDelay={800} closeDelay={200} offset={12} margin={0}
        onPosition={position}
        popupClass={popoverPanel + (q.id === "fold" ? " px-[11px] py-[5px]" : " p-3")}
        popupStyle={q.id === "fold" ? undefined : { boxShadow: cardShadow() }}
        trigger={
          <Button
            ref={value => { trigger = value }}
            testID={"sidebar-" + q.id}
            accessibilityLabel={q.label}
            disabled={!q.press || q.disabled}
            onPress={() => q.press?.()}
            class={"group size-[30px] rounded-[14px] items-center justify-center focus-visible:ring-2 focus-visible:ring-ring" +
              (q.id === "fold" ? " disabled:opacity-40" : "")}
            style={{ transform: q.id === "exit" ? [{ scaleX: -1 }] : undefined,
              cursor: !q.press || q.disabled ? "not-allowed" : "pointer" }}
          >
            <Image
              src={icon(q.icon)}
              style={{ width: q.size, height: q.size }}
              class={(q.active ? "tint-success" : "tint-sidebar-foreground") + " group-hover:tint-sidebar-tool-icon-hover"}
            />
          </Button>
        }
      >
        <PopperText kind={q.id === "fold" ? "light" : "popover"} text={q.hint ?? q.label} />
        <PopperArrow edge={p.folded ? "left" : "top"} center={p.folded ? undefined : center()} />
      </HoverCard>
    )
  }
  return (
    <View
      class={"mt-3 " + (colorScheme() === "dark" ? "border-b border-sidebar-toolbar " : "") +
        (p.folded ? "items-center gap-2" : "flex-row items-center justify-between")}
      style={{
        paddingTop: platform.os === "macos" ? 30 : 11,
        paddingBottom: 12,
        paddingHorizontal: p.folded ? 0 : 15,
      }}
    >
      <Tool id="exit" icon="exit" size={16} label={t("exit")} hint={t("aside.appExit")} press={p.exit} />
      <Tool id="app-log" icon="log" size={16} label={t("appLog")} press={p.openAppLog} />
      <Tool id="group" icon="switch" size={24} label={p.groupPower?.label() ?? t("startupGroupUnavailable")}
        hint={p.groupPower?.label(true)}
        disabled={p.groupPower?.disabled()} active={p.groupPower?.running()}
        press={p.groupPower ? () => { void p.groupPower!.toggle() } : undefined} />
      <Each of={[p.folded + "/" + p.canExpand]} key={(state) => state}>
        {() => (
          <Tool
            id="fold"
            icon={p.folded ? "expand" : "fold"}
            size={p.folded ? 16 : 22}
            label={t(p.folded ? "expand" : "collapse")}
            hint={t(p.folded ? "aside.expandSidebar" : "aside.collapseSidebar")}
            press={p.canExpand ? p.fold : undefined}
            showTip={p.canExpand}
          />
        )}
      </Each>
    </View>
  )
}

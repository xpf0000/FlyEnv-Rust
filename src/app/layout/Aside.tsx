import { colorScheme, computed, Image, List, Text, View, type JSX } from "nsh"
import { Button, HoverCard, Tooltip } from "nsh/base"
import type { AppModules, ModuleDefinition } from "../../core/AppModules"
import { localizedLabel, t } from "../../lang/index"
import { groups } from "../../navigation"
import { IconButton, Toggle } from "../../components/UI/index"
import { PopperArrow, PopperText, tooltipPanel } from "../../components/UI/Popper"

import { icon } from "../../components/UI/icons"

type NavRow = {
  id: string
  label: ModuleDefinition["label"]
  icon?: string
  asideIcon?: ModuleDefinition["asideIcon"]
  sidebarColors?: boolean
  header?: "first" | "next"
  isService?: boolean
  asideSwitch?: boolean
  service?: ModuleDefinition["service"]
}
const label = (row: NavRow) => localizedLabel(row.label)
const makeRow = (item: ModuleDefinition): NavRow => ({ ...item, id: item.typeFlag, label: item.asideLabel ?? item.label })
export default function Aside(p: {
  modules: AppModules
  folded: boolean
  navigate: (id: string) => void
  activity: () => void
  children?: JSX.Element
}) {
  const all = () => p.modules.navigation()
  const navRows = computed(() => {
    const rows: NavRow[] = []
    let previous = ""
    for (const item of all()) {
      const id = item.moduleType || "other"
      if (id === "settings") continue
      if (id !== previous) {
        const group = groups.find((g) => g.id === id) ?? { en: id, zh: id }
        rows.push({ id: "group-" + id, label: group, header: rows.length ? "next" : "first" })
        previous = id
      }
      rows.push(makeRow(item))
    }
    return rows
  })
  const tint = (row: NavRow) => {
    if (row.asideIcon?.originalColors) return ""
    if (row.service?.running()) return "tint-success"
    const active = p.modules.activeId() === row.id
    if (row.sidebarColors) return active ? "tint-sidebar-active" : "tint-sidebar-icon"
    return active && colorScheme() !== "dark" ? "tint-primary" : "tint-foreground"
  }
  const nameColor = (row: NavRow) => {
    const active = p.modules.activeId() === row.id
    if (row.sidebarColors) return active ? "text-sidebar-active" : "text-sidebar-foreground"
    return active && colorScheme() !== "dark" ? "text-primary" : "text-foreground"
  }
  const serviceHint = (v: NavRow, tooltip = false) => {
    if (!v.service) return t("unmigrated", { module: label(v) })
    const reason = v.service.disabled() && v.service.disabledReason?.()
    if (tooltip && reason && reason.startsWith("sidebarSwitch.")) return t(reason)
    return reason ? label(v) + " · " + t(reason) : t("toggleModuleService", { module: label(v) })
  }
  const menuButton = (v: () => NavRow) => (
    <View
      class={
        "h-[45px] flex-row items-center " +
        (p.folded ? "" : "rounded-md ") +
        (p.modules.activeId() === v().id ? "bg-selected" : "hover:bg-accent")
      }
      style={{ paddingHorizontal: p.folded ? 0 : 15 }}
    >
      <Button
        testID={"nav-" + v().id}
        hitSlop={p.folded ? undefined : { left: 15, right: v().isService || v().asideSwitch ? 55 : 15 }}
        onPress={() => p.navigate(v().id)}
        selected={p.modules.activeId() === v().id}
        accessibilityLabel={label(v())}
        tooltip={
          p.folded ? (
            <Tooltip delay={0} offset={12} placement="right" class={tooltipPanel}>
              <PopperText kind="dark" text={label(v())} />
              <PopperArrow edge="left" solid />
            </Tooltip>
          ) : undefined
        }
        class="h-full flex-1 min-w-0 flex-row items-center rounded-md focus-visible:ring-2 focus-visible:ring-ring"
      >
        <View class="h-full justify-center items-center" style={{
          width: p.folded ? 45 : 38,
          paddingRight: p.folded ? 0 : v().asideIcon?.expandedEndPadding ?? 0,
        }}>
          <Image
            src={icon(v().icon ?? "module")}
            class={tint(v())}
            style={{
              width: v().asideIcon?.size ?? 18,
              height: v().asideIcon?.size ?? 18,
              objectFit: v().asideIcon?.contain ? "contain" : undefined,
            }}
          />
        </View>
        <If when={!p.folded}>
          <Text
            class={nameColor(v()) + " text-sm flex-1 min-w-0"}
            style={{ numberOfLines: 1 }}
          >
            {label(v())}
          </Text>
        </If>
      </Button>
      <If when={!!(v().isService || v().asideSwitch) && !p.folded}>
        <HoverCard
          placement="right" offset={12} openDelay={400} closeDelay={200}
          open={v().service && !v().service?.disabled() ? false : undefined}
          popupClass={tooltipPanel}
          trigger={
            <Toggle
              elementPlus
              id={"switch-" + v().id}
              checked={v().service?.running() ?? false}
              disabled={v().service?.disabled() ?? true}
              label={serviceHint(v())}
              onChange={() => v().service?.toggle()}
            />
          }
        >
          <PopperText kind="dark" maxWidth={320} text={serviceHint(v(), true)} />
          <PopperArrow edge="left" solid />
        </HoverCard>
      </If>
    </View>
  )
  return (
    <View testID="sidebar" class="bg-sidebar" style={{ width: p.folded ? 45 : 280 }}>
      {p.children}
      <List
        each={p.folded ? navRows().filter((v) => !v.header) : navRows()}
        keyExtractor={(v) => v.id}
        estimatedItemSize={45}
        initialScrollIndex={Math.max(
          0,
          (p.folded ? navRows().filter((v) => !v.header) : navRows()).findIndex(
            (v) => v.id === p.modules.activeId(),
          ) - 7,
        )}
        class="flex-1 min-h-0"
        contentStyle={{ paddingHorizontal: p.folded ? 0 : 12 }}
      >
        {(v) => (
          <If when={!!v().header} else={menuButton(v)}>
            {/* Aside/Index.vue overrides mt-5 only for the first visible group.
                Keep both lower gaps inside the virtual row (pb-3 and mb-3). */}
            <View class={v().header === "first" ? "pt-[15px] pb-6" : "pt-5 pb-6"}>
              <View class="h-5 flex-row items-center gap-3 pl-1">
                <Text class="text-sm leading-5 text-sidebar-group">{label(v())}</Text>
                <View class="h-px flex-1 bg-sidebar-divider" />
              </View>
            </View>
          </If>
        )}
      </List>
      <View
        class={p.folded ? "items-center" : "pb-2 flex-row items-center"}
        style={{ paddingHorizontal: p.folded ? 0 : 12 }}
      >
        <View class={p.folded ? "w-full" : "flex-1"}>
          <Each
            of={all().filter((module) => module.moduleType === "settings")}
            key={(module) => module.typeFlag}
          >
            {(module) => menuButton(() => makeRow(module()))}
          </Each>
        </View>
        <IconButton
          id="sidebar-activity"
          name="time"
          label={t("lastAction")}
          onPress={p.activity}
        />
      </View>
    </View>
  )
}

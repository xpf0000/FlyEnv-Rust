import { colorScheme, computed, Image, List, Text, View, type JSX } from "nsh"
import { Button, Tooltip } from "nsh/base"
import type { AppModules, ModuleDefinition } from "../../core/AppModules"
import { locale, t } from "../../lang/index"
import { groups } from "../../navigation"
import { IconButton, Toggle } from "../../components/UI/index"

import { icon } from "../../components/UI/icons"

type NavRow = {
  id: string
  label: ModuleDefinition["label"]
  icon?: string
  asideIcon?: ModuleDefinition["asideIcon"]
  header?: boolean
  isService?: boolean
  asideSwitch?: boolean
  service?: ModuleDefinition["service"]
}
const label = (row: NavRow) => (locale() === "zh-CN" ? row.label.zh : row.label.en)
const makeRow = (item: ModuleDefinition): NavRow => ({ ...item, id: item.typeFlag })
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
        rows.push({ id: "group-" + id, label: group, header: true })
        previous = id
      }
      rows.push(makeRow(item))
    }
    return rows
  })
  const serviceHint = (v: NavRow) => {
    if (!v.service) return t("unmigrated", { module: label(v) })
    const reason = v.service.disabled() && v.service.disabledReason?.()
    return reason ? label(v) + " · " + t(reason) : t("toggleModuleService", { module: label(v) })
  }
  const menuButton = (v: () => NavRow) => (
    <View
      class={
        "h-[45px] flex-row items-center rounded-md hover:bg-accent " +
        (p.modules.activeId() === v().id ? "bg-selected" : "")
      }
      style={{ paddingHorizontal: p.folded ? 0 : 15 }}
    >
      <Button
        testID={"nav-" + v().id}
        onPress={() => p.navigate(v().id)}
        selected={p.modules.activeId() === v().id}
        accessibilityLabel={label(v())}
        tooltip={
          p.folded ? (
            <Tooltip placement="right" class="rounded-md border border-border bg-popover px-2 py-1">
              <Text class="text-xs text-popover-foreground">{label(v())}</Text>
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
            class={
              v().asideIcon?.originalColors ? "" : v().service?.running()
                ? "tint-success"
                : p.modules.activeId() === v().id && colorScheme() !== "dark"
                  ? "tint-primary"
                  : "tint-foreground"
            }
            style={{
              width: v().asideIcon?.size ?? 18,
              height: v().asideIcon?.size ?? 18,
              objectFit: v().asideIcon?.contain ? "contain" : undefined,
            }}
          />
        </View>
        <If when={!p.folded}>
          <Text
            class={
              (p.modules.activeId() === v().id && colorScheme() !== "dark"
                ? "text-primary"
                : "text-foreground") + " text-sm flex-1 min-w-0"
            }
            style={{ numberOfLines: 1 }}
          >
            {label(v())}
          </Text>
        </If>
      </Button>
      <If when={!!(v().isService || v().asideSwitch) && !p.folded}>
        <View
          tooltip={v().service && !v().service?.disabled() ? undefined :
            <Tooltip
              placement="right"
              delay={400}
              class="rounded-md border border-border bg-popover px-2 py-1"
            >
              <Text class="max-w-[320px] text-xs text-popover-foreground">{serviceHint(v())}</Text>
            </Tooltip>
          }
        >
          <Toggle
            id={"switch-" + v().id}
            checked={v().service?.running() ?? false}
            disabled={v().service?.disabled() ?? true}
            label={serviceHint(v())}
            onChange={() => v().service?.toggle()}
          />
        </View>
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
          <If when={v().header} else={menuButton(v)}>
            <View class="h-[45px] flex-row items-center gap-3 px-1">
              <Text class="text-sm text-muted-foreground">{label(v())}</Text>
              <View class="h-px flex-1 bg-border" />
            </View>
          </If>
        )}
      </List>
      <View
        class={
          "border-t border-border pb-2 " + (p.folded ? "items-center" : "flex-row items-center")
        }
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

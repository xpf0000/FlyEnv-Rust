import { colorScheme, computed, List, Text, View, type JSX } from "nsh"
import { Button } from "nsh/base"
import type { AppModules, ModuleDefinition } from "../../core/AppModules"
import { locale, t } from "../../lang/index"
import { groups } from "../../navigation"
import { faint, Glyph, Tip, Toggle } from "../../components/UI/index"

type NavRow = {
  id: string
  label: ModuleDefinition["label"]
  icon?: string
  header?: boolean
  isService?: boolean
  service?: ModuleDefinition["service"]
}
const label = (row: NavRow) => (locale() === "zh-CN" ? row.label.zh : row.label.en)
const makeRow = (item: ModuleDefinition): NavRow => ({ ...item, id: item.typeFlag })
export default function Aside(p: {
  modules: AppModules
  folded: boolean
  navigate: (id: string) => void
  children?: JSX.Element
}) {
  const all = () => p.modules.all()
  const navRows = computed(() => {
    const rows: NavRow[] = []
    const sections = groups.map((g) => ({ id: g.id, en: g.en, zh: g.zh }))
    for (const item of all()) {
      if (item.moduleType !== "settings" && !sections.some((g) => g.id === item.moduleType))
        sections.push({ id: item.moduleType, en: item.moduleType, zh: item.moduleType })
    }
    for (const group of sections) {
      const items = all().filter((module) => module.moduleType === group.id)
      if (items.length)
        rows.push({ id: "group-" + group.id, label: group, header: true }, ...items.map(makeRow))
    }
    return rows
  })
  const menuButton = (v: () => NavRow) => (
    <View
      class={
        "h-[45px] flex-row items-center rounded-md hover:bg-accent " +
        (p.modules.activeId() === v().id ? "bg-selected" : "")
      }
      style={{ paddingHorizontal: p.folded ? 0 : 12 }}
    >
      <Button
        testID={"nav-" + v().id}
        onPress={() => p.navigate(v().id)}
        selected={p.modules.activeId() === v().id}
        accessibilityLabel={label(v())}
        tooltip={p.folded ? <Tip text={label(v())} /> : undefined}
        class="h-full flex-1 min-w-0 flex-row items-center rounded-md focus-visible:ring-2 focus-visible:ring-ring"
      >
        <View class="justify-center items-center" style={{ width: p.folded ? 45 : 36 }}>
          <Glyph
            name={v().icon ?? "module"}
            size={20}
            active={p.modules.activeId() === v().id && colorScheme() !== "dark"}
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
      <If when={!!v().isService && !p.folded}>
        <Toggle
          id={"switch-" + v().id}
          checked={v().service?.running() ?? false}
          disabled={v().service?.disabled() ?? true}
          label={v().service ? t("toggleModuleService", { module: label(v()) }) : t("unmigrated", { module: label(v()) })}
          onChange={() => v().service?.toggle()}
        />
      </If>
    </View>
  )
  return (
    <View class="bg-sidebar" style={{ width: p.folded ? 45 : 280 }}>
      {p.children}
      <List
        each={p.folded ? navRows().filter((v) => !v.header) : navRows()}
        keyExtractor={(v) => v.id}
        estimatedItemSize={45}
        initialScrollIndex={Math.max(
          0,
          navRows().findIndex((v) => v.id === p.modules.activeId()) - 7,
        )}
        class="flex-1 min-h-0"
        contentStyle={{ paddingHorizontal: p.folded ? 0 : 12 }}
      >
        {(v) => (
          <If when={v().header} else={menuButton(v)}>
            <View class="h-[45px] flex-row items-center gap-3 px-1">
              <Text class={faint}>{label(v())}</Text>
              <View class="h-px flex-1 bg-border" />
            </View>
          </If>
        )}
      </List>
      <View class="border-t border-border pb-2" style={{ paddingHorizontal: p.folded ? 0 : 12 }}>
        <Each
          of={all().filter((module) => module.moduleType === "settings")}
          key={(module) => module.typeFlag}
        >
          {(module) => menuButton(() => makeRow(module()))}
        </Each>
      </View>
    </View>
  )
}

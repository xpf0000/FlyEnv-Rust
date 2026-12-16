import { colorScheme, computed, Image, List, reduceMotion, Scroll, signal, Text, untracked, View } from "nsh"
import { Button, Select } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { ModuleTab } from "../../components/ModulePage/Index"
import { font, panel } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { t } from "../../lang"
import type { Operations, ProviderItem, StatGroup } from "./OpenCode/Wire"
import { localizeStatText } from "./StatsI18n"
import { createStatsState, type StatsState } from "./StatsState"
import emptyLight from "../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../assets/icons/mkcert-empty-dark.svg"

const spin = () => reduceMotion() ? "" : " animate-spin"

function Period(p: { model: StatsState }) {
  const expanded = signal(false)
  const choices = () => ["allTime", "last7Days", "last30Days"].map((key, i) => ({
    title: t("openCode." + key), value: String([0, 7, 30][i]),
  }))
  return <View class="ml-4">
    <Select testID="ai-stats-days" accessibilityLabel={t("openCode.stats")} value={String(p.model.days())}
      items={choices()} cover={false} offset={12}
      popupClass="rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md"
      itemClass="h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
      onOpenChange={({ open }) => expanded.set(open)}
      onChange={({ value }) => { if (value) p.model.select(Number(value)) }}
      trigger={<View class="h-6 w-[130px] flex-row items-center rounded border border-form-border bg-card px-2 hover:border-primary">
        <Text class="flex-1 text-xs text-foreground">{choices().find(item => item.value === String(p.model.days()))?.title}</Text>
        <View class={"size-[7px] mr-1 rotate-45 border-disabled " + (expanded() ? "mt-1 border-t border-l" : "mb-1 border-b border-r")} />
      </View>} />
  </View>
}

// Element Plus small bordered descriptions, vertical with up to three cells.
// The last cell of an incomplete line spans the remaining columns.
function Group(p: { group: StatGroup }) {
  const lines = computed(() => {
    const rows = p.group.rows
    return Array.from({ length: Math.ceil(rows.length / 3) }, (_, i) => rows.slice(i * 3, i * 3 + 3))
  })
  return <View class="mb-5">
    <Text class="font-semibold text-[13px] leading-[23px] mb-2 text-dialog-foreground">{localizeStatText(p.group.title)}</Text>
    <If when={lines().length}>
      <View class="border-t border-l border-border/60">
        <Each of={lines()} key={(_, i) => i}>{line =>
          <Each of={["label", "value"] as const} key={field => field}>{field =>
            <View class={field() === "label" ? "flex-row bg-muted" : "flex-row"}>
              <Each of={line()} key={(_, i) => i}>{(row, i) =>
                <View class="min-w-0 px-[7px] py-1 border-r border-b border-border/60"
                  style={{ flexBasis: 0, flexGrow: p.group.rows.length > 3 && line().length === 2 && i() === 1 ? 2 : 1 }}>
                  <Text class={"text-xs leading-[23px] text-dialog-foreground" + (field() === "label" ? " font-semibold" : "")}>
                    {field() === "label" ? localizeStatText(row().label) : row().value}
                  </Text>
                </View>
              }</Each>
            </View>
          }</Each>
        }</Each>
      </View>
    </If>
  </View>
}

function Providers(p: { rows: ProviderItem[] }) {
  const entries = computed(() => [{ id: t("openCode.providerId"), type: t("openCode.type"), key: "header" },
    ...p.rows.map(row => ({ id: row.id, type: row.type, key: "row:" + row.id }))])
  const heading = "text-sm text-muted-foreground font-semibold leading-[32.2px]"
  return <List testID="ai-providers-list" class="flex-1 min-h-0" each={entries()} estimatedItemSize={49.2}
    keyExtractor={entry => entry.key} accessibilityLabel={t("openCode.providers")}>
    {entry => {
      const style = entry().key === "header" ? heading : font + " leading-[32.2px]"
      return <View class="flex-row items-center min-h-[49.2px] border-b border-border/60 py-2">
        <View class="min-w-0 flex-1 px-3"><Text class={style}>{entry().id}</Text></View>
        <View class="w-[160px] shrink-0 px-3"><Text class={style}>{entry().type}</Text></View>
      </View>
    }}
  </List>
}

function Card(p: { model: StatsState; kind: "stats" | "providers" }) {
  const data = p.model[p.kind]
  const stats = p.kind === "stats"
  const id = "ai-" + p.kind
  untracked(() => { void data.refresh() })
  return <View testID={id} class={panel + " shadow-md"}>
    <View class="shrink-0 flex-row items-center justify-between px-3 py-3.5 border-b border-border">
      <View class="flex-row items-center">
        <Text class={font}>{t("openCode." + p.kind)}</Text>
        <If when={stats}><Period model={p.model} /></If>
      </View>
      <Button testID={id + "-refresh"} accessibilityLabel={t("refresh")} disabled={data.loading()}
        class="group size-[30px] items-center justify-center rounded active:opacity-70 focus-visible:outline disabled:opacity-40"
        onPress={() => void data.refresh()}>
        <Image src={icon("icon_refresh")}
          class={"size-6 tint-dialog-foreground group-hover:tint-primary" + (data.loading() ? spin() : "")} />
      </Button>
    </View>
    <View class="flex-1 min-h-0 min-w-0 overflow-hidden">
      <View class="p-5 flex-1 min-h-0 min-w-0 overflow-hidden">
        <If when={data.rows().length} else={
          <If when={!data.loading()}>
            <View testID={id + "-empty"} class="py-10 items-center gap-5">
              <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
              <Text class="text-sm text-muted-foreground">{t(stats ? "openCode.empty" : "openCode.noProviders")}</Text>
            </View>
          </If>
        }>
          <If when={stats} else={<Providers rows={p.model.providers.rows()} />}>
            <Scroll testID="ai-stats-list" class="flex-1 min-h-0">
              <Each of={p.model.stats.rows()} key={(_, i) => i}>{group => <Group group={group()} />}</Each>
            </Scroll>
          </If>
        </If>
      </View>
      <If when={data.loading()}>
        <View testID={id + "-loading"} class="absolute inset-0 justify-center items-center bg-card/80" accessibilityState={{ busy: true }}>
          <Image src={icon("Loading")} class={"size-10 tint-primary" + spin()} accessibilityLabel={t("loading")} />
        </View>
      </If>
    </View>
  </View>
}

export function createStats(current: () => boolean) {
  const client = new ModuleClient<Installation, Operations>("openCode")
  const model = createStatsState({
    current,
    stats: days => client.specific("getStats", { days }),
    providers: () => client.specific("listProviders", {}),
  })
  const tabs: ModuleTab[] = (["stats", "providers"] as const).map(kind => ({
    id: kind, title: () => t("openCode." + kind), page: () => <Card model={model} kind={kind} />,
  }))
  return { tabs, inUse: model.inUse, dispose: model.dispose }
}

import { Image, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Input } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Action, Empty, faint, outline, row } from "../../components/UI"
import type { ModuleDefinition } from "../../core/AppModules"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { createBase64Tool, createUriTool, createUrlTool } from "./Converter"
import { toolText as tr } from "./lang"
import type { Favorites, Operations } from "./Wire"

export function createToolsModule(): ModuleDefinition {
  const client = new ModuleClient<Installation, Operations>("tools")
  const definitions = [createUrlTool(client), createBase64Tool(client), createUriTool(client)]
  type Tool = (typeof definitions)[number]
  const active = signal<string | undefined>(undefined)
  const search = signal("")
  const expanded = signal(true)
  const favorites = signal<Favorites | null>(null)
  const busy = signal(false)
  const error = signal("")
  let alive = true

  const mutate = async (operation: () => Promise<Favorites>) => {
    if (busy()) return false
    busy.set(true)
    error.set("")
    try {
      const result = await operation()
      if (alive) favorites.set(result)
      return alive
    } catch (failure) {
      if (alive) {
        error.set(failure instanceof Error ? failure.message : String(failure))
        fail(failure)
      }
      return false
    } finally {
      if (alive) busy.set(false)
    }
  }
  const load = () => mutate(() => client.specific("favorites", {}))
  const liked = (id: string) => favorites()?.items.includes(id) ?? false
  const like = (id: string) => {
    const revision = favorites()?.revision
    if (revision && !busy()) void mutate(() => client.specific("setFavorite", { id, revision, liked: !liked(id) }))
  }
  const selected = () => definitions.find(tool => tool.id === active())
  const matchesSearch = (tool: Tool) => {
    const key = search().trim().toLowerCase()
    const label = tool.label().toLowerCase()
    return !key || key.includes(label) || `${label} ${tool.id} ${tr(tool.category)}`.toLowerCase().includes(key)
  }
  const filtered = () => definitions.filter(matchesSearch)
  const favoriteTools = () => (favorites()?.items ?? []).flatMap(id => definitions.filter(tool => tool.id === id))
  const featured = () => favoriteTools().filter(matchesSearch)
  const open = (id: string) => { active.set(id); search.set("") }

  function Card(p: { tool: Tool; prefix: string }) {
    return <View class={outline + " min-w-[158px] flex-1 max-w-[230px] p-2"}>
      <Button testID={p.prefix + "-" + p.tool.id} onPress={() => open(p.tool.id)}
        class="min-h-20 items-center justify-center gap-2 rounded hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring">
        <Image src={p.tool.icon} class="size-[30px] tint-foreground" />
        <Text class="text-sm text-foreground" style={{ numberOfLines: 1 }}>{p.tool.label()}</Text>
      </Button>
    </View>
  }

  function AsideGroup(p: { label: string; tools: Tool[]; prefix: string }) {
    return <View class="gap-1">
      <Text class={faint}>{p.label}</Text>
      <Each of={p.tools} key={tool => tool.id}>
        {item => <Button testID={p.prefix + "-" + item().id} selected={active() === item().id}
          class="min-h-8 flex-row items-center gap-2 rounded px-2 hover:bg-accent selected:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
          onPress={() => open(item().id)}>
          <Image src={item().icon} class="size-4 tint-foreground" />
          <Text class="min-w-0 flex-1 text-sm text-foreground" style={{ numberOfLines: 1 }}>{item().label()}</Text>
        </Button>}
      </Each>
    </View>
  }

  function Page() {
    const hasAside = () => expanded() && windowSize().width >= 1000
    return <View testID="tools-page" class="min-w-0 flex-1 flex-row gap-3">
      <If when={hasAside()}>
        <Scroll class={outline + " w-52 shrink-0"}>
          <View class="gap-2 p-3">
            <Text class="py-2 text-xl font-semibold text-foreground">{tr("directory")}</Text>
            <If when={(favorites()?.items.length ?? 0) > 0}>
              <AsideGroup label={tr("favorites")} tools={favoriteTools()} prefix="tools-aside-favorite" />
            </If>
            <Each of={["converter", "web"]} key={category => category}>
              {category => <AsideGroup label={tr(category())} prefix="tools-aside"
                tools={definitions.filter(tool => tool.category === category())} />}
            </Each>
          </View>
        </Scroll>
      </If>
      <View class="min-w-0 flex-1 gap-3">
        <View class={row + " flex-wrap"}>
          <If when={windowSize().width >= 1000}>
            <Action id="tools-fold" label={expanded() ? t("collapse") : t("expand")} onPress={() => expanded.set(!expanded())} />
          </If>
          <Action id="tools-home" label={tr("all")} onPress={() => { active.set(undefined); search.set("") }} />
          <Input testID="tools-search" placeholder={tr("search")} accessibilityLabel={tr("search")}
            class="h-8 min-w-36 flex-1 rounded border border-input bg-background px-2 text-sm text-foreground"
            value={search()} onChange={({ value }) => { search.set(value); if (value) active.set(undefined) }} />
        </View>
        <If when={!!error()}>
          <View class={row}>
            <Text class="min-w-0 flex-1 text-sm text-destructive">{error()}</Text>
            <Action label={t("retry")} disabled={busy()} onPress={() => void load()} />
          </View>
        </If>
        <If when={!!selected()} else={<Scroll class="min-h-0 flex-1">
          <View class="gap-3">
            <If when={featured().length > 0}>
              <Text class="text-base font-semibold text-foreground">{tr("favorites")}</Text>
              <View class={row + " flex-wrap"}>
                <Each of={featured()} key={tool => tool.id}>{item => <Card tool={item()} prefix="tools-featured" />}</Each>
              </View>
            </If>
            <Text class="text-base font-semibold text-foreground">{tr("all")}</Text>
            <View class={row + " flex-wrap"}>
              <Each of={filtered()} key={tool => tool.id}>{item => <Card tool={item()} prefix="tools-open" />}</Each>
            </View>
            <If when={!filtered().length}><Empty label={tr("noTools")} /></If>
          </View>
        </Scroll>}>
          <View class={row + " justify-between"}>
            <Text class="text-base font-semibold text-foreground">{selected()?.label()}</Text>
            <Action id="tools-favorite" label={liked(active() ?? "") ? tr("unfavorite") : tr("favorite")}
              disabled={busy() || !favorites()} onPress={() => { const tool = selected(); if (tool) like(tool.id) }} />
          </View>
          <Each of={definitions.filter(tool => tool.id === active())} key={tool => tool.id}>
            {tool => tool().page()}
          </Each>
        </If>
      </View>
    </View>
  }
  return { typeFlag: "tools", moduleType: "other", label: { en: "Tools", zh: "工具箱" }, icon: "tool",
    asideIndex: 21, isService: false, isTray: false, capabilities: [], initialize: () => favorites() ? Promise.resolve(true) : load(),
    page: () => <Page />, inUse: busy, dispose: () => { alive = false } }
}

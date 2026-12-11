import { effect, List, signal, Text, untracked, View } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Empty, Field, font, Header, IconButton, panel } from "../../components/UI"
import { registerMessages, t } from "../../lang"
import type { Candidate, Catalog, Operations } from "./Wire"

const Sdkman = { typeFlag: "sdkman", capabilities: [] } as const
const client = new ModuleClient<Installation, Operations>(Sdkman.typeFlag)

registerMessages("sdkman", {
  missing: ["SDKMAN is missing.", "未安装 SDKMAN。"],
  search: ["Search SDKMAN versions", "搜索 SDKMAN 版本"],
  local: ["Local", "本地"],
  current: ["Current", "当前"],
})

export function createSdkmanPage(candidate: Candidate, current: () => boolean) {
  const state = signal<Catalog | null>(null)
  const loading = signal(false)
  const search = signal("")
  const error = signal("")
  let disposed = false
  const load = async () => {
    if (loading() || disposed) return
    loading.set(true)
    error.set("")
    try {
      const result = await client.specific("catalog", {candidate})
      if (!disposed) state.set(result)
    } catch (cause) {
      if (!disposed) error.set(cause instanceof Error ? cause.message : String(cause))
    } finally {
      if (!disposed) loading.set(false)
    }
  }
  function page() {
    effect(() => untracked(() => {
      if (current() && !state()) void load()
    }))
    const prefix = "sdkman-" + candidate
    const rows = () => {
      const query = search().trim().toLowerCase()
      return state()?.entries.filter(row =>
        [row.identifier, row.version, row.vendor ?? ""].some(field => field.toLowerCase().includes(query))
      ) ?? []
    }
    return <View class={panel}>
      <Header label="SDKMAN" right={<IconButton id={prefix + "-refresh"} label={t("refresh")}
        name="icon_refresh" disabled={loading()} onPress={() => void load()} />}>
        <Field id={prefix + "-search"} placeholder={t("sdkman.search")} value={search()} onChange={search.set} />
      </Header>
      <If when={!!error()}><Text class="px-4 py-2 text-sm text-destructive">{error()}</Text></If>
      <If when={rows().length > 0} else={<Empty label={loading() ? t("loading") :
        state()?.available === false ? t("sdkman.missing") : t("empty")} />}>
        <List class="flex-1 min-h-0" each={rows()} keyExtractor={row => row.identifier} estimatedItemSize={48}>
          {row =>
            <View testID={prefix + "-row-" + row().identifier}
              class="min-h-12 flex-row flex-wrap items-center gap-3 border-b border-border px-4 py-2">
              <Text class={"flex-1 " + font}>{row().identifier}</Text>
              <If when={!!row().vendor}><Text class="text-sm text-muted-foreground">{row().vendor}</Text></If>
              <If when={row().installed}>
                <Text class="text-sm text-muted-foreground">{t(row().local ? "sdkman.local" : "installed")}</Text>
              </If>
              <If when={row().current}>
                <Text testID={prefix + "-current-" + row().identifier}
                  class="text-sm text-muted-foreground">{t("sdkman.current")}</Text>
              </If>
            </View>
          }
        </List>
      </If>
    </View>
  }
  return { page, dispose: () => { disposed = true } }
}

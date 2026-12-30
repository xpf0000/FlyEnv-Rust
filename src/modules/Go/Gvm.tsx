import { computed, effect, Image, List, signal, Text, untracked, View } from "nsh"
import { Button } from "nsh/base"
import installed from "../../../assets/icons/ok.svg"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { createManagedTask } from "../../components/Terminal/ManagedTask"
import { Action, button, Empty, font, Glyph, Header, IconButton, panel, Tip } from "../../components/UI"
import { TableSearch } from "../../components/UI/TableSearch"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { GvmAction, GvmCatalog, Operations } from "./Wire"

registerMessages("gvm", {
  setup: ["Install GVM?", "安装 GVM？"],
  current: ["Default", "默认"],
  setDefault: ["Set as default", "设为默认"],
})

const centered = "w-[150px] shrink-0 items-center"
const heading = "text-sm font-semibold text-muted-foreground"

export function gvmTab(current: () => boolean, refreshInstalled: () => Promise<boolean>) {
  const client = new ModuleClient<Installation, Operations>("golang")
  const snapshot = signal<GvmCatalog | undefined>(undefined)
  const search = signal("")
  const loading = signal(false)
  const failure = signal("")
  let disposed = false
  const live = () => !disposed && current()
  const task = createManagedTask("golang", live, () => "GVM", "gvm", "gvm-terminal")
  const versions = computed(() => {
    const query = search().trim()
    return (snapshot()?.versions ?? []).filter(row => row.name.includes(query) || row.version.includes(query))
  })
  async function refresh() {
    if (!live() || loading()) return
    loading.set(true)
    failure.set("")
    try {
      const result = await client.specific("gvmCatalog", {})
      if (live()) snapshot.set(result)
    } catch (error) {
      if (live()) {
        failure.set(error instanceof Error ? error.message : String(error))
        snapshot.set(undefined)
      }
    } finally {
      if (live()) loading.set(false)
    }
  }
  function change(action: GvmAction, name = "") {
    if (!live() || loading() || task.active()) return
    task.start(size => client.specific("gvmOpen", { name, action, confirmed: !size.resumeOnly, ...size }), () => {
      // Both snapshots belong to the module. A closed task or a tab switch
      // must not repeat the mutation or wait for confirmation to refresh.
      void refresh()
      if (action !== "bootstrap") void refreshInstalled().catch(fail)
    }, "finished")
  }

  function Versions() {
    return <View class="flex-1 min-h-0">
      <View class="h-[59px] flex-row border-b border-border items-center">
        <View class="flex-1 min-w-0 flex-row pl-3 pr-2 items-center gap-3">
          <Text class={heading}>{t("version")}</Text>
          <TableSearch compact height={24} prefix="gvm-" value={search()} change={search.set} />
        </View>
        <View class={centered}><Text class={heading}>{t("isInstalled")}</Text></View>
        <View class={centered}><Text class={heading}>{t("gvm.current")}</Text></View>
        <View class={centered}><Text class={heading}>{t("action")}</Text></View>
      </View>
      <If when={versions().length > 0} else={<Empty label={t(loading() ? "loading" : "languageProjects.empty")} />}>
        <List testID="gvm-versions" accessibilityLabel="GVM" class="flex-1 min-h-0"
          each={versions()} keyExtractor={row => row.name} estimatedItemSize={59}>
          {row => <View class="h-[59px] flex-row items-center border-b border-border group hover:bg-accent"
            testID={"gvm-row-" + row().name}>
            <View class="pl-[60px] pr-3 flex-1 min-w-0">
              <Text class={font} style={{numberOfLines: 1}}>{row().version}</Text>
            </View>
            <View class={centered}>
              <If when={row().installed}>
                <Image testID={"gvm-installed-" + row().name} src={installed} class="size-[18px] tint-success"
                  accessibilityLabel={t("isInstalled")} />
              </If>
            </View>
            <View class={centered}>
              <If when={row().isDefault}>
                <View testID={"gvm-default-" + row().name} accessibilityLabel={t("gvm.current")}
                  class="size-6 items-center justify-center"><Glyph name="select" active /></View>
              </If>
              <If when={row().installed && !row().isDefault}>
                <Button testID={"gvm-set-default-" + row().name}
                  accessibilityLabel={t("gvm.setDefault") + " · " + row().version}
                  tooltip={<Tip text={t("gvm.setDefault")} />} disabled={loading()}
                  class={button + " size-6 opacity-0 group-hover:opacity-100 focus-visible:opacity-100 transition-opacity"}
                  onPress={() => change("default", row().name)}><Glyph name="select" /></Button>
              </If>
            </View>
            <View class={centered}>
              <Button testID={"gvm-change-" + row().name} accessibilityLabel={t(row().installed ? "uninstall" : "install")}
                disabled={loading()} class="h-5 px-1 justify-center focus-visible:outline disabled:opacity-50"
                onPress={() => change(row().installed ? "uninstall" : "install", row().name)}>
                <Text class="text-sm text-primary">{t(row().installed ? "uninstall" : "install")}</Text>
              </Button>
            </View>
          </View>}
        </List>
      </If>
    </View>
  }

  function GvmView() {
    effect(() => untracked(() => { if (!snapshot() && !task.active()) void refresh() }))
    return <View class={panel} testID="gvm-panel">
      <Header label="GVM" right={<IconButton id="gvm-refresh" name="icon_refresh" size={20}
        label={t("refresh")} loading={loading()} disabled={loading() || task.active()}
        onPress={() => { if (snapshot()?.available !== false) void refresh() }} />} />
      <If when={task.active()} else={<>
        <If when={!!failure()}><Text class="text-sm p-4 text-destructive" accessibilityLiveRegion="assertive">{failure()}</Text></If>
        <If when={!snapshot() && !failure()}><Empty label={t("loading")} /></If>
        <If when={snapshot()?.available === false}>
          <View class="flex-1 items-center justify-center p-10 gap-5" testID="gvm-missing">
            <Text class={font}>{t("gvm.setup")}</Text>
            <Action id="gvm-install-manager" primary label={t("confirm")} onPress={() => change("bootstrap")} />
          </View>
        </If>
        <If when={snapshot()?.available}><Versions /></If>
      </>}>
        <View class="flex-1 min-h-0 p-5">{task.terminal()}</View>
        <View class="h-[69px] border-t border-border flex-row items-center gap-3 px-5">
          <If when={task.finished()} else={<Action id="gvm-cancel" label={t("cancel")} onPress={task.cancel} />}>
            <Action id="gvm-confirm" primary label={t("confirm")} onPress={task.confirm} />
          </If>
        </View>
      </If>
    </View>
  }
  return {
    tabs: [{ id: "gvm", title: () => "GVM", page: GvmView }],
    pending: () => task.active() || loading(),
    dispose() { disposed = true; task.dispose() },
  }
}

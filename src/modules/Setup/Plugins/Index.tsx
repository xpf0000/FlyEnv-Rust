import { AlertDialog } from "nsh/base"
import { cleanup, Scroll, signal, Text, View } from "nsh"
import type { MarketItem } from "../../../bridge"
import { Action, confirm, faint, font, outline, Segments } from "../../../components/UI"
import { fail } from "../../../core/Notification"
import { t } from "../../../lang"
import { Item } from "../PluginCatalog"
import { Alert } from "./Alert"
import { BoxIcon, Card, Refresh, type Actions } from "./Cards"
import { market } from "./controller"
import { tr } from "./lang"
import { Sources } from "./Sources"

interface Navigation {
  licenses(): void
  restart?(): void | Promise<void>
}

function actions(nav: Navigation): Actions {
  let open = true
  cleanup(() => { open = false })
  async function change(item: MarketItem, action: keyof Actions) {
    if (market.busyById().has(item.id)) return
    if (action === "install") {
      if (!item.compatible) return
      if (!market.licensed()) {
        const answer = await AlertDialog.show({
          title: tr("LicenseRequiredTitle"), description: tr("LicenseRequiredTips"),
          actions: [
            { id: "cancel", label: t("cancel"), role: "cancel" },
            { id: "accept", label: tr("OK"), role: "default" },
          ],
        })
        if (answer.action === "accept" && open) nav.licenses()
        return
      }
      if (!item.official && !market.acknowledgedSources.has(item.source) &&
          !await confirm(tr("Title"), tr("ThirdPartyInstallConfirm"))) return
    }
    if (action === "uninstall" && !await confirm(item.name, tr("UninstallConfirm"))) return
    if (!open) return
    const rows = action === "install" ? market.catalog() : market.installed()
    if (!rows.includes(item)) throw new Error(tr("Changed"))
    if (action === "install") await market.install(item, true)
    else if (action === "uninstall") await market.uninstall(item)
    else await market.toggle(item)
    if (open && market.restartRequired() && nav.restart &&
        await confirm(tr("Title"), tr("RestartConfirm")) && open) await nav.restart()
  }
  return {
    install: item => void change(item, "install").catch(fail),
    uninstall: item => void change(item, "uninstall").catch(fail),
    toggle: item => void change(item, "toggle").catch(fail),
  }
}

function EmptyCatalog(p: { installed: boolean }) {
  return <View class="h-full items-center justify-center px-4 py-16">
    <BoxIcon large />
    <Text class="mt-5 text-base font-semibold text-foreground">{tr(p.installed ? "Empty" : "EmptyOfficial")}</Text>
    <Text class="mt-1.5 text-[13px] text-muted-foreground">{tr("Description")}</Text>
    <If when={!p.installed}><View class="mt-5"><Refresh again /></View></If>
  </View>
}

function Catalog(p: { installed: boolean; actions: Actions }) {
  const rows = () => p.installed ? market.installed() : market.catalog().filter(item => item.official)
  const details = signal(false)
  const local = () => p.installed ? market.report().items : []
  const issues = () => p.installed ? market.report().diagnostics : []
  return <View class="min-h-0 flex-1 rounded-lg border border-border bg-card p-4 shadow-sm">
    <Scroll testID={p.installed ? "plugin-local-catalog" : "plugin-official-catalog"} class="flex-1">
      <View class="min-h-full gap-3 pr-2">
        <If when={(p.installed || !market.loading()) && !rows().length && !local().length && !issues().length}>
          <EmptyCatalog installed={p.installed} />
        </If>
        <Each of={rows()} key={item => item.id}>
          {item => <Card item={item()} installed={p.installed} actions={p.actions} />}
        </Each>
        <If when={local().length > 0}>
          <View class="self-start">
            <Action id="plugin-show-details" label={tr(details() ? "HideDetails" : "ShowDetails")}
              onPress={() => details.set(!details())} />
          </View>
          <If when={details()}>
            <Each of={local()} key={item => item.relativePath}>
              {item => <Item item={item()} />}
            </Each>
          </If>
        </If>
        <If when={issues().length > 0}>
          <View class={outline + " gap-2 p-4"}>
            <Text class={font + " font-semibold"}>{t("plugins.issues")}</Text>
            <Each of={issues()} key={issue => JSON.stringify(issue)}>
              {issue => <Text class={faint}>{[issue().path, issue().message].filter(Boolean).join(" · ")}</Text>}
            </Each>
          </View>
        </If>
      </View>
    </Scroll>
  </View>
}

// Setup/Plugins/index.vue: the heading stays fixed, each pane owns its scroll area.
export function PluginMarket(p: Navigation) {
  const tab = signal("official")
  const sourceInput = signal("")
  const handlers = actions(p)
  void market.refresh()
  return (
    <View testID="plugin-market" class="mt-2 flex-1 min-h-0 overflow-hidden">
      <View class="shrink-0 px-6 pb-5 pt-5">
        <View class="flex-row flex-wrap items-center justify-between gap-4">
          <View class="flex-row items-center gap-4">
            <BoxIcon />
            <View>
              <Text class="text-xl font-bold text-foreground">{tr("Title")}</Text>
              <Text class="text-xs text-foreground opacity-[0.55] mt-1">{tr("Description")}</Text>
            </View>
          </View>
          <View class="flex-row items-center gap-3">
            <Segments id="plugin-market-tabs" value={tab()} onChange={value => tab.set(value)} items={[
              {value:"official", title:tr("Official")},
              {value:"installed", title:tr("Installed")},
              {value:"sources", title:tr("ThirdParty")},
            ]} />
            <Refresh />
          </View>
        </View>
      </View>
      <View class="min-h-0 flex-1 gap-5 px-6 pb-5">
        <If when={!!market.error()}>
          <Alert type="error" id="plugin-market-error" text={market.error()} />
        </If>
        <If when={market.restartRequired()}>
          <Alert type="info" id="plugin-market-restart" text={tr("RestartTip")} />
        </If>
        <If when={tab() === "official"}><Catalog installed={false} actions={handlers} /></If>
        <If when={tab() === "installed"}><Catalog installed actions={handlers} /></If>
        <If when={tab() === "sources"}><Sources actions={handlers} input={sourceInput} /></If>
      </View>
    </View>
  )
}

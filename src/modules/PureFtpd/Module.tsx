import { platform, signal, untracked, View } from "nsh"
import { BackendError, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { FtpService, type Outcome, type User } from "../../components/Ftp/Service"
import ModulePage from "../../components/ModulePage/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { ChoiceField, confirm, Tip } from "../../components/UI"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyService } from "../../core/Module/LazyService"
import { ownedServiceControls } from "../../core/Module/OwnedServiceControls"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations, State } from "./Wire"

registerMessages("pureFtpd", {
  invalid: ["Version error", "版本错误"],
  refresh: ["Account saved locally. The Helper could not confirm the running service update.",
    "账户已保存到本地，Helper 未确认运行中的服务已更新。"],
  select: ["Select", "请选择"],
  saved: ["Saved, but the account list could not be refreshed.", "已保存，但无法刷新账户列表。"],
})

export function createPureFtpdModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "pure-ftpd", moduleType: "ftpServer", label: { en: "Pure-FTPd", zh: "Pure-FTPd" },
    icon: "ftp", asideIcon: { size: 20 }, asideIndex: 14,
    isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "config", "packageCatalog"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("pure-ftpd")
    const { list, provider } = serviceInstallationTable("pure-ftpd", "Pure-FTPd", client, current, {
      bindRowStop: true, selectFirst: true,
    })
    const catalogs = new PackageSources(platform.os, false, client)
    const navigation = versionTabs(catalogs.options.length > 0)
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "pure-ftpd", label: "Pure-FTPd", installed: list.refreshAfterChange,
    })
    const document = new DocumentController({
      read: client.readConfig,
      save: list.saveWithRestart(client.saveConfig),
      fail,
      discard: () => confirm(t("reload"),t("discard")),
      saved: file => notify("saved",file.path),
    })
    const empty = (): State => ({ users: [], revision: "", port: 21, addresses: [] })
    const accounts = signal<State>(empty())
    const pending = signal(false)
    const busy = () => list.serviceBusy() || pending()
    const stopping = () => list.service()?.state === "stopping"
    const active = () => list.running() || stopping()
    const unavailable = () => stopping() || !list.current() || list.fetching() ||
      (list.running() && list.selected() !== list.service()?.bin)
    let generation = 0
    async function refresh(saved = false) {
      const turn = ++generation
      try {
        const next = await client.specific("accounts", {})
        if (turn === generation && current()) accounts.set(next)
        return true
      } catch {
        if (turn === generation && current()) {
          accounts.set(empty())
          notify(saved ? "pureFtpd.saved" : "operationFailed",undefined,true)
        }
        return false
      }
    }
    async function update(action: () => Promise<boolean>): Promise<Outcome> {
      if (!current() || busy() || unavailable()) return false
      pending.set(true)
      ++generation
      try {
        const ok = await action()
        if (!current()) return false
        const loaded = await refresh(ok)
        return ok && !loaded ? "savedWithWarning" : ok
      } catch (error) {
        if (current()) {
          await refresh()
          if (error instanceof BackendError && ["ftpRefresh", "helperUnavailable"].includes(error.code)) {
            notify("pureFtpd.refresh", undefined, true)
            return "savedWithWarning"
          }
          notify("operationFailed", undefined, true)
          if (error instanceof BackendError && error.code === "directory") return "directory"
        }
        return false
      } finally { if (current()) pending.set(false) }
    }
    const target = (item: User) => ({ user: item.user, revision: accounts().revision })
    const choices = () => [
      ...list.installations().map(item => ({value:item.bin, title:item.version + " - " + item.installDir})),
      ...list.issues().map(item => ({value:item.bin, title:t("pureFtpd.invalid") + " - " + item.installDir, disabled:true})),
    ]
    const version = () => <View tooltip={list.issues().length ?
      <Tip text={list.issues().map(row => row.installDir + " — " + row.error.message).join("\n")} /> : undefined}>
      <ChoiceField dropdown fill id="pure-ftpd-version" label={t("versions")} items={choices()}
        value={list.selected() || t("pureFtpd.select")} disabled={busy() || stopping()}
        onChange={bin => {
          if (!list.installations().some(v => v.bin === bin) || bin === list.selected()) return
          if (list.running()) void list.serviceAction("start",bin)
          else provider.selectVersion(bin)
        }} />
    </View>
    const tabs = [
      { id:"service", title:() => t("service"), page:() => {
        untracked(() => { void refresh() })
        return <FtpService pure version={version} running={list.running()} stopping={stopping()} busy={busy()}
          disabled={unavailable()}
          users={accounts().users} port={accounts().port} addresses={accounts().addresses}
          control={action => { void list.serviceAction(action, active() ? list.service()?.bin ?? "" : list.selected(), action === "stop") }}
          password={() => client.specific("password",{})}
          save={(item,editing) => update(() => client.specific("save",{
            item,editing,bin:list.selected(),revision:accounts().revision,
          }))}
          open={item => client.specific("open",target(item))}
          remove={item => update(() => client.specific("remove",{...target(item),bin:list.selected()}))} />
      }},
      { id:"versions", title:() => t("versions"), page:() => <VersionManager provider={{catalogs,operations}} /> },
      { id:"config", title:() => t("config"), page:() =>
        <Configuration editorId="pure-ftpd-config" language="conf" fileCard document={document} tools={client.configTools} /> },
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    const controls = ownedServiceControls(list,scan)
    return {
      page:()=> <ModulePage id="pure-ftpd-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      ...controls,
      initialize:async () => (await Promise.all([scan(),list.refreshStatus()])).every(Boolean),
      tick:() => { void list.refreshStatus() },
      dirty:document.dirty,
      inUse:() => controls.monitor() || pending() || document.saving() || operations.pending() || sessions.owns("pure-ftpd"),
      refreshInstalled:() => { void list.refreshAfterChange() },
      dispose:() => { ++generation; accounts.set(empty()); operations.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}

import { signal } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import ModulePage from "../../components/ModulePage/Index"
import { confirm } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyModule } from "../../core/Module/LazyService"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import { Common } from "./Config"
import { Service } from "./Service"
import type { Action, LogEntry, Operations, Status } from "./Wire"

export function createDnsModule() {
  return lazyModule({
    typeFlag: "dns", moduleType: "dnsServer", label: { en: "DNS Server", zh: "DNS Server" },
    icon: "dns2", asideIcon: { size: 20 }, asideIndex: 15, asideSwitch: true,
    isService: false, isTray: true, platforms: ["macOS"], capabilities: ["config"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("dns")
    const tab = signal("service")
    const status = signal<Status | undefined>(undefined)
    const running = () => !!status()?.running
    const busy = signal(false)
    const clearing = signal(false)
    const history = signal<LogEntry[]>([])
    let visible = false
    let generation = 0
    let reading: Promise<boolean> | undefined
    let logGeneration = 0
    let fetching = false
    let historyError = false

    function refresh() {
      if (reading) return reading
      if (!current() || busy()) return Promise.resolve(false)
      const request = ++generation
      reading = client.specific("state", {}).then(value => {
        if (!current() || request !== generation) return false
        if (value.warning && status()?.warning !== value.warning) notify(undefined, value.warning, true)
        status.set(value)
        return true
      }).catch(error => {
        if (current() && request === generation) fail(error)
        return false
      }).finally(() => { if (request === generation) reading = undefined })
      return reading
    }

    async function readHistory() {
      if (!current() || !visible || fetching || clearing()) return
      const request = ++logGeneration
      fetching = true
      try {
        const rows = await client.specific("history", {})
        if (current() && request === logGeneration) {
          historyError = false
          history.set(rows)
        }
      } catch (error) {
        if (current() && request === logGeneration && !historyError) {
          historyError = true
          fail(error)
        }
      } finally {
        if (request === logGeneration) fetching = false
      }
    }

    async function clear() {
      if (!current() || clearing()) return
      ++logGeneration
      fetching = false
      clearing.set(true)
      try {
        await client.specific("clearHistory", {})
        if (current()) history.set([])
      } catch (error) {
        if (current()) fail(error)
      } finally { clearing.set(false) }
    }

    async function control(action: Action) {
      if (!current() || busy()) return
      ++generation
      reading = undefined
      busy.set(true)
      try {
        const next = await client.specific("control", { action })
        if (!current()) return
        status.set(next)
        notify("success")
      } catch (error) {
        if (!current()) return
        fail(error)
        // A restart may have closed the old listener before the new bind failed.
        try { const next = await client.specific("state", {}); if (current()) status.set(next) }
        catch (cause) { if (current()) fail(cause) }
      } finally {
        busy.set(false)
        void readHistory()
      }
    }

    function observe() {
      visible = true
      void refresh()
      void readHistory()
      return () => { visible = false }
    }

    const reloadNeeded = signal(false)
    const document = new DocumentController({
      read: async () => {
        const file = await client.readConfig()
        reloadNeeded.set(false)
        return file
      },
      save: client.saveConfig,
      fail: error => { reloadNeeded.set(true); fail(error) },
      discard: () => confirm(t("reload"), t("discard")),
      saved: file => { reloadNeeded.set(false); notify("saved", file.path); void refresh() },
    })
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <Service status={status()} busy={busy()} observe={observe} control={control}
          rows={history()} clearing={clearing()} clear={clear} /> },
      { id: "config", title: () => t("config"), page: () => {
        if (document.file() && !document.dirty()) void document.load()
        return <Configuration fileCard reloadNeeded={reloadNeeded} document={document} editorId="dns-config-editor" tools={client.configTools} language="json"
          common={setValid => <Common document={document} addresses={status()?.addresses ?? []} setValid={setValid} />} />
      } },
    ]
    return {
      page: () => <ModulePage id="dns-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      initialize: refresh,
      service: {
        running, disabled: busy, disabledReason: () => busy() ? "busy" : undefined,
        toggle: () => void control(running() ? "stop" : "start"),
      },
      monitor: running,
      tick: () => { void refresh(); void readHistory() },
      inUse: () => running() || busy() || clearing() || document.saving(),
      dirty: document.dirty,
    }
  })
}

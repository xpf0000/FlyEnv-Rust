import { signal, View } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation, Service } from "../../bridge"
import ModulePage, { type ModuleTab } from "../../components/ModulePage/Index"
import { VersionDocuments, type FileOwner } from "../../components/ModulePage/VersionDocuments"
import ServiceManager from "../../components/ServiceManager/Index"
import { installationTable } from "../../components/ServiceManager/Installations"
import { Action, confirm } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { ProcessRuns } from "../../core/Module/ProcessRuns"
import { ConfigRestarts } from "../../core/Module/ConfigRestarts"
import type { MemberState, StartupTarget } from "../../core/Module/StartupTargets"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang/index"
import type { DocumentType, Operations } from "./Wire"

registerMessages("phpFiles", {
  fpm: ["FPM configuration", "FPM 配置"],
})

type Child = {
  tabs: ModuleTab[]
  pending(): boolean
  refreshInstalled(): void
  dispose(): void
}

export function createPhpModules(active: () => string,
  createComposer?: (current: () => boolean, php: () => Installation[]) => Child) {
  const php = lazyService({
    typeFlag: "php",
    moduleType: "language",
    label: { en: "PHP", zh: "PHP" },
    icon: "php",
    asideIndex: 5,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("php")
    const { list, provider } = installationTable("php", "PHP", client, current)
    const composer = createComposer?.(current, list.installations)
    const identified = (id: string, service: Service) => {
      if (service.bin && service.bin !== id) throw Error(t("serviceStatusUnavailable"))
      return { id, state: service.state, generation: service.generation, pid: service.pid, error: service.error }
    }
    const runs = new ProcessRuns({
      statuses: async () => (await client.specific("serviceStatuses", {}))
        .flatMap(item => item.bin ? [identified(item.bin, item)] : []),
      start: async bin => identified(bin, await client.startVersion(bin)),
      stop: async bin => identified(bin, await client.stopVersion(bin)),
      restart: async bin => identified(bin, await client.control("restart", bin)),
    }, current)
    const tab = signal("service")
    const opened = signal<Installation | undefined>(undefined)
    const configFlights = signal(0)
    const restartOwners = new Map<string, ConfigRestarts>()
    const summary = (): Service | null => {
      const item = runs.items().find(row => row.pid) ?? runs.state(list.selected())
      return item ? { ...item, bin: item.id } : null
    }
    const status = (bin: string): Service | null => {
      const item = runs.state(bin)
      if (item) return { ...item, bin }
      if (!runs.ready()) return null
      return { state: "stopped", bin, generation: 0, pid: null, error: null }
    }
    const operation = async (action: "start" | "stop" | "restart", bin: string) => {
      if (!bin) return false
      restartOwners.get(bin)?.cancel()
      const succeeded = await runs.run(bin, action)
      if (!succeeded && current()) fail(runs.rowError(bin) || runs.error() || t("serviceStatusUnavailable"))
      return succeeded
    }
    provider.service = {
      status: summary,
      rowStatus: status,
      busy: bin => bin ? !!runs.pending(bin) || (!runs.ready() && !runs.owned(bin)) : runs.groupBusy(),
      run: operation,
    }
    const groupControl = async (action: "start" | "stop") => {
      const minor = (version: string) => version.split(".").slice(0, 2).join(".")
      const series = new Set(list.installations().filter(row => runs.owned(row.bin)).map(row => minor(row.version)))
      const bins = action === "stop" ? runs.items().filter(row => runs.owned(row.id)).map(row => row.id)
        : list.installations().filter(row => {
            const version = minor(row.version)
            if (series.has(version)) return false
            series.add(version)
            return true
          }).map(row => row.bin)
      return bins.length > 0 && (await Promise.all(bins.map(bin => operation(action, bin)))).every(Boolean)
    }
    const serviceState = (bin: string): MemberState => {
      const phase = runs.state(bin)?.state
      if (runs.pending(bin) || phase === "starting" || phase === "stopping") return "executing"
      return phase === "running" ? "running" : "stopped"
    }
    const fileVersion = () => opened() ?? list.current()
    const restartsFor = (bin: string) => {
      let owner = restartOwners.get(bin)
      if (!owner) {
        owner = new ConfigRestarts({
          status: () => status(bin),
          selected: () => bin,
          available: current,
          busy: () => !!runs.pending(bin),
          restart: client.restartSaved,
          observe: () => { void runs.refresh() },
          activity: delta => configFlights.update(count => count + delta),
          fail,
        })
        restartOwners.set(bin, owner)
      }
      return owner
    }
    const save: FileOwner["save"] = async (text, revision, target) => {
      const committed = target.bin ? restartsFor(target.bin).capture() : undefined
      const value = await client.saveConfig(text, revision)
      if (value.revision !== revision) committed?.()
      return value
    }
    const verify = {
      disabled: () => !fileVersion() || !!runs.pending(fileVersion()!.bin),
      run: () => {
        const bin = fileVersion()?.bin
        if (bin) void client.check(bin).then(result => notify("checkOk", result.output), fail)
      },
    }
    const documents = (document: DocumentType, logs = false) => new VersionDocuments({
      current: fileVersion,
      target: async bin => {
        const info = await client.specific("documentTarget", { bin, document })
        return { bin, kind: logs ? info.logKind : info.kind }
      },
      read: client.readConfig,
      save,
      tools: target => client.configToolsFor(target),
      log: client.readLog,
      clear: client.clearLog,
      reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: verify,
    }, {
      configId: "php-" + document + "-editor",
      logId: "php-error-log",
      language: "ini",
      logLabel: () => t("errorLog"),
    })
    const ini = documents("ini"), fpm = documents("fpm"), logs = documents("fpm", true)
    const choose = (id: string) => {
      if (id === "service") opened.set(undefined)
      tab.set(id)
    }
    const filesFor = (row: Installation, id: string, close: () => void) => {
      close()
      opened.set(row)
      tab.set(id)
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider}
        detailActions={(item, close) => <View class="flex-row flex-wrap gap-2">
          <Action id="php-open-ini" label="php.ini" onPress={() => filesFor(item, "config", close)} />
          <Action id="php-open-fpm" label={t("phpFiles.fpm")} onPress={() => filesFor(item, "fpm", close)} />
          <Action id="php-open-log" label={t("errorLog")} onPress={() => filesFor(item, "logs", close)} />
        </View>} /> },
      { id: "config", title: () => "php.ini", page: ini.config },
      { id: "fpm", title: () => t("phpFiles.fpm"), page: fpm.config },
      { id: "logs", title: () => t("errorLog"), page: logs.log },
    ]
    const phpTabs = [...tabs, ...(composer?.tabs ?? [])]
    const visible = () => active() === "php" ? phpTabs : tabs
    const scan = () => list.scan(false)
    const running = () => runs.items().some(item => item.state === "running")
    return {
      page: () => <ModulePage id="php-tabs" tabs={visible()} selected={visible().some(entry => entry.id === tab()) ? tab() : "service"} onChange={choose} />,
      initialize: async () => (await Promise.all([scan(), runs.refresh()])).every(Boolean),
      service: {
        running,
        disabled: () => runs.groupBusy() || (!running() && (!runs.ready() || !list.installations().length)),
        disabledReason: () => runs.groupBusy() ? "busy" : !runs.ready() ? "serviceStatusUnavailable" : "notSelected",
        toggle: () => { void groupControl(running() ? "stop" : "start") },
      },
      groupControl,
      startupTargets: async (): Promise<StartupTarget[]> => {
        if (!await scan()) throw Error(list.scanError() || t("serviceStatusUnavailable"))
        if (!await runs.refresh()) throw Error(runs.error() || t("serviceStatusUnavailable"))
        return list.installations().map(row => ({
          kind: "service-version", identity: row.bin, path: row.installDir, legacyPath: row.installDir,
          bin: row.bin, label: row.version,
          state: () => serviceState(row.bin),
          async run(action) {
            if (!await operation(action, row.bin)) throw Error(runs.rowError(row.bin) || t("serviceStatusUnavailable"))
          },
        }))
      },
      monitor: runs.inUse,
      tick: () => { void runs.refresh() },
      refreshInstalled: () => { void list.refreshAfterChange(); composer?.refreshInstalled() },
      dirty: () => ini.dirty() || fpm.dirty(),
      inUse: () => !!composer?.pending() || runs.inUse() || ini.busy() || fpm.busy() || configFlights() > 0,
      dispose: () => {
        for (const owner of restartOwners.values()) owner.cancel()
        composer?.dispose()
        list.invalidate()
      },
    }
  })
  // PHP-FPM and the PHP installation view reach the same provider and foreground owners.
  const phpFpm = {
    ...php, typeFlag: "php-fpm", label: { en: "PHP-FPM", zh: "PHP-FPM" }, asideIndex: 6,
    dispose: undefined, refreshInstalled: undefined,
  }
  return [{
    ...php, service: undefined, groupControl: undefined, startupTargets: undefined,
    tick: undefined, monitor: undefined,
  }, phpFpm]
}

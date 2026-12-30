import { platform, signal, type Signal } from "nsh"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { windowsPrivilege } from "../../components/FlyEnvHelper/WindowsController"
import { VersionDocuments, type FileOwner } from "../../components/ModulePage/VersionDocuments"
import ServiceManager from "../../components/ServiceManager/Index"
import type { ServiceManagerProvider } from "../../components/ServiceManager/Provider"
import { confirm } from "../../components/UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang/index"
import { DisabledFunctions } from "./DisabledFunctions"
import { PhpSettings } from "./PhpSettings"
import { VersionDrawer, type VersionPanel } from "./VersionDrawer"
import type { DocumentType, Operations } from "./Wire"

type Client = ModuleClient<Installation, Operations>

export function phpDocuments(
  client: Client,
  fileVersion: FileOwner["current"],
  opened: Signal<Installation | undefined>,
  save: FileOwner["save"],
  configFlights: Signal<number>,
) {
  function file<T>(operation: () => Promise<T>) {
    return platform.os === "windows" ? windowsPrivilege.file(operation) : operation()
  }
  const ca = signal("")
  const prepareCa = () => {
    void client.specific("initCaCert", {}).then(path => ca.set(path)).catch(fail)
  }
  const documents = (document: DocumentType, log?: "logKind" | "slowLogKind" | "errorLogKind") => new VersionDocuments({
    current: fileVersion,
    target: async bin => {
      const info = await client.specific("documentTarget", {
        bin, document,
        ...(platform.os === "windows" && log === "errorLogKind" ? { errorLog: true } : {}),
      })
      return { bin, kind: log ? info[log] : info.kind }
    },
    read: target => file(() => client.readConfig(target)),
    save: (text, revision, target) => file(() => save(text, revision, target)),
    tools: target => {
      const tools = client.configToolsFor(target)
      if (platform.os !== "windows") return tools
      return {
        ...tools,
        compareWithImported: true,
        exportFile: (_name: string, text: string) => tools.exportFile("apache.conf", text, "ini"),
        defaultAvailable: async () => (await client.specific("documentState", { kind: target })).exists,
        defaults: () => file(tools.defaults),
      }
    },
    logState: platform.os === "windows" ? kind => client.specific("documentState", { kind }) : undefined,
    log: (kind, cursor) => file(() => client.readLog(kind, cursor)),
    clear: client.clearLog,
    clearConfirmed: (kind, cursor) => file(() => client.clearConfirmedLog(kind, cursor)),
    reveal: client.revealLog,
    discard: () => confirm(t("reload"), t("discard")),
  }, {
    drawer: true,
    common: document === "ini" && !log ? (model, setValid) =>
      <PhpSettings document={model} setValid={setValid} ca={ca()} /> : undefined,
    configId: "php-" + document + "-editor",
    logId: log === "slowLogKind" ? "php-slow-log" : log === "errorLogKind" ? "php-error-log" : "php-fpm-log",
    language: "ini",
    logLabel: () => t(log === "slowLogKind" ? "phpFiles.slowLog" : log === "errorLogKind" ? "errorLog" : "phpFiles.fpmLog"),
  })
  const ini = documents("ini"), fpm = documents("fpm"), logs = documents("fpm", "logKind")
  const slow = documents("fpm", "slowLogKind"), errors = documents("ini", "errorLogKind")

  function dialogs(pools: boolean, extension?: (row: Installation) => void) {
    const panel = signal<VersionPanel | null>(null)
    const disabledFor = signal<Installation | null>(null)
    const openIni = (row: Installation) => {
      opened.set(row)
      prepareCa()
      panel.set({ title: "php.ini - " + row.version + " - " + row.installDir, page: ini.config })
    }
    const DisabledPanel = (props: { row: Installation }) => {
      const row = props.row
      const bin = row.bin
      const identity = row.version + " - " + row.installDir
      let last: { selected: string[]; candidates: string[] }
      const saving = async (persist: () => Promise<void>) => {
        configFlights.update(n => n + 1)
        try { await persist() } finally { configFlights.update(n => n - 1) }
      }
      return <DisabledFunctions title={t("phpDisabled.title") + " - " + identity}
        close={() => disabledFor.set(null)}
        openIni={() => openIni(row)}
        read={async () => last = await client.specific("disabledFunctions", { bin })}
        save={selected => saving(async () => {
          const edit = { bin, previous: [...last.selected], selected: [...selected] }
          await file(() => client.specific("saveDisabledFunctions", edit))
          last.selected = selected
        })}
        saveCandidates={candidates => saving(async () => {
          await client.specific("saveFunctionCandidates", { previous: last.candidates, candidates })
          last.candidates = candidates
        })} />
    }
    const actions = (row: Installation) => {
      const bind = (id: string, label: string, title: string, page: VersionPanel["page"], icon = "config") => ({
        id, label, icon,
        run: () => {
          opened.set(row)
          panel.set({ title, page, dismissOutside: page === fpm.config })
        },
      })
      const identity = row.version + " - " + row.installDir
      return [
        { id: "php-open-ini", label: t("phpFiles.ini"), icon: "config", run: () => openIni(row) },
        { id: "php-open-disabled", label: t("phpDisabled.title"), icon: "config",
          run: () => { opened.set(row); disabledFor.set(row) } },
        bind("php-open-error", t("errorLog"), t("errorLog") + " - " + identity, errors.log, "log"),
        ...(pools ? [
          bind("php-open-fpm", "php-fpm.conf", identity + " - php-fpm.conf", fpm.config),
          bind("php-open-log", t("phpFiles.fpmLog"), t("phpFiles.fpmLog"), logs.log, "log"),
          bind("php-open-slow", t("phpFiles.slowLog"), t("phpFiles.slowLog"), slow.log, "log"),
        ] : []),
        ...(extension ? [{ id: "php-open-extensions", label: t("phpFiles.extensions"), icon: "extend",
          run: () => extension(row) }] : []),
      ]
    }
    return { panel, disabledFor, openIni, DisabledPanel, actions }
  }
  return { ini, fpm, dialogs }
}

// Both Windows tables use the same CGI row. The Unix pool documents are
// never offered by the Windows FPM alias.
export function windowsPhpFiles(client: Client) {
  const opened = signal<Installation | undefined>(undefined)
  const flights = signal(0)
  const { ini, dialogs } = phpDocuments(client, opened, opened, client.saveConfig, flights)
  return {
    dirty: ini.dirty,
    inUse: () => ini.busy() || flights() > 0,
    page(provider: ServiceManagerProvider<Installation>) {
      const { panel, disabledFor, DisabledPanel, actions } = dialogs(false)
      return <>
        <ServiceManager provider={{ ...provider, rowActions: actions }} />
        <If when={!!disabledFor()}><DisabledPanel row={disabledFor()!} /></If>
        <If when={!!panel()}>
          <VersionDrawer panel={panel()!} close={() => panel.set(null)} />
        </If>
      </>
    },
  }
}

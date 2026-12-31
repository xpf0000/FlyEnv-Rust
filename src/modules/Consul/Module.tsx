import { cleanup, openUrl, platform, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { lazyService } from "../../core/Module/LazyService"
import type { Installation } from "../../bridge"
import { configDialogTools, logOpenHint, missingConfigMessage } from "../../components/Conf/FileTools"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import { button, confirm, Glyph, IconButton, Tip, font } from "../../components/UI"
import { PanelButton } from "../../components/UI/PanelButton"
import { managedServicePages } from "../../components/VersionManager/ManagedService"
import { messageError as fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("consul", {
  cleanup: ["Consul was removed. Some files remain.", "已移除 Consul，仍有部分文件需要清理。"],
  open: ["Open Consul UI", "打开 Consul 界面"],
  directory: ["Data Directory", "数据文件夹"],
  choose: ["Choose data directory", "选择数据目录"],
  log: ["Log", "日志"],
})

type Client = ModuleClient<Installation, Operations>

// The usual directory controls belong to the running member. An imported
// directory without a receipt must be selectable before the first start.
function PendingDirectory(p: { client: Client; bin: string }) {
  const bin = p.bin
  const path = signal("")
  const choosing = signal(false)
  let mounted = true
  cleanup(() => { mounted = false })
  void p.client.specific("pendingStorage", { bin }).then(value => {
    if (mounted && value) path.set(value)
  }).catch(error => { if (mounted) fail(error) })
  const choose = async () => {
    if (choosing()) return
    choosing.set(true)
    try {
      const selected = await FlyEnv.chooseServiceDataDirectory("consul", bin, true)
      if (mounted && selected) path.set("")
    } catch (error) {
      if (mounted) fail(error)
    } finally {
      if (mounted) choosing.set(false)
    }
  }
  return <If when={!!path()}>
    <View class="flex-row min-w-0 shrink items-center gap-1">
      <Text class={font + " pl-3 shrink"} style={{ numberOfLines: 1 }}>{t("consul.choose")} · {path()}</Text>
      <IconButton name="edit" id="consul-choose" label={t("consul.choose")}
        disabled={choosing()} onPress={() => void choose()} />
    </View>
  </If>
}

function RunningTools(p: { client: Client; bin: string }) {
  const bin = p.bin
  let active = true
  cleanup(() => { active = false })
  const path = signal("")
  const choosing = signal(false)
  void p.client.specific("storage", { bin }).then(result => {
    if (active) path.set(result.path)
  }).catch(error => { if (active) fail(error) })
  const choose = async () => {
    if (choosing()) return
    choosing.set(true)
    try {
      const selected = await FlyEnv.chooseServiceDataDirectory("consul", bin, true)
      if (selected && active) path.set(selected)
    } catch (error) {
      if (active) fail(error)
    } finally {
      if (active) choosing.set(false)
    }
  }
  const web = async () => {
    const url = await p.client.specific("consoleUrl", { bin })
    if (active) await openUrl(url).catch(() => undefined)
  }
  return <>
    <PanelButton class="ml-[11px]" id="consul-web" label={t("consul.open")} onPress={() => void web().catch(fail)} />
    <View class="flex-row min-w-0 shrink items-center gap-1 pl-2 pr-2">
      <Text class="shrink-0 text-sm text-helper-heading">{t("consul.directory") + ":"}</Text>
      <Button testID="consul-data" class="group min-w-0 shrink h-[30px] justify-center items-start focus-visible:ring-2 focus-visible:ring-ring"
        disabled={!path()} accessibilityLabel={path()} tooltip={<Tip text={path()} />}
        onPress={() => void FlyEnv.openServiceDataDirectory("consul", bin).catch(fail)}>
        <Text class="min-w-0 shrink text-sm text-helper-heading group-hover:text-yellow-500"
          style={{numberOfLines: 1, textOverflow: "ellipsis"}}>{path()}</Text>
      </Button>
      <Button testID="consul-choose" class={button + " size-5 shrink-0"} accessibilityLabel={t("consul.choose")}
        disabled={!path() || choosing()} onPress={() => void choose()}>
        <Glyph size={14} name="Edit" />
      </Button>
    </View>
  </>
}

export function createConsulModule(sessions: TerminalSessions) {
  return lazyService({
    loadingReason: "sidebarSwitch.loading", sidebarColors: true,
    typeFlag: "consul", moduleType: "serviceGovernance", label: { en: "Consul", zh: "Consul" },
    icon: "consul", asideIcon: { size: 18, contain: true, expandedEndPadding: 10 },
    asideIndex: 3, isService: true, isTray: true, platforms: ["macOS", "Linux", "Windows"],
    capabilities: ["installations", "service", "check", "config", "logs", "versions",
      ...(platform.os !== "windows" ? ["packageCatalog" as const] : []),
      ...(platform.os !== "windows" ? ["terminal" as const] : []),
    ],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("consul")
    const pages = managedServicePages(client, current, {
      silentExitName: "Consul",
      module: "consul", unrecognizedCandidate: true, label: "Consul",
      windowsExecutable: "consul.exe",
      homepage: platform.os === "linux" ? undefined : "https://developer.hashicorp.com/consul/install",
      brew: {
        sessions, macPorts: true, tap: "hashicorp/tap", tapCommand: "hashicorp/tap",
        tapAttempted: attempted => client.specific("brewInitiated", { attempted }),
      },
    })
    const { list, lifecycle } = pages
    const documents = new VersionDocuments({
      refreshOnOpen: true, missingMessage: missingConfigMessage,
      current: list.current,
      target: async bin => {
        const row = list.current()
        if (!row || row.bin !== bin) throw new Error(t("notSelected"))
        return { kind: row.version.split(".")[0] }
      },
      read: client.readConfig,
      save: list.saveWithRestart(client.saveConfig),
      tools: key => configDialogTools(client, "conf", key),
      log: client.readLog,
      clear: client.clearLog,
      clearConfirmed: client.clearConfirmedLog,
      reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
    }, {
      configId: "consul-config-editor", language: "ini",
      fileCard: true, sourceOnly: true, showLoadDefault: true, missingFile: () => t("configNotFound"), monacoLogLayout: true, logOpenHint,
      logId: "consul-log", sharedLog: "consul", logLabel: () => t("consul.log"),
    })
    const running = () => !list.changingService() && list.running() && !list.service()?.error &&
      list.installations().some(row => row.bin === list.service()?.bin)
    const Tools = () => <Each of={list.current() ? [list.current()!.bin] : []} key={bin => bin}>
      {bin => <If when={running()} else={<PendingDirectory client={client} bin={bin()} />}>
        <RunningTools client={client} bin={bin()} />
      </If>}
    </Each>
    const tabs = [
      pages.serviceTab(Tools), pages.versionTab,
      { id: "config", title: () => t("config"), page: () => {
        list.beginConfigEditor()
        return <documents.config />
      } },
      { id: "logs", title: () => t("consul.log"), page: documents.log },
    ]
    return {
      ...lifecycle,
      page: pages.page(tabs),
      inUse: () => lifecycle.inUse() || documents.busy(),
      dirty: documents.dirty,
    }
  })
}

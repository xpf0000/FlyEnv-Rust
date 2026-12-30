// FlyEnv c39c72d plugins/ntp-server/render/{Module.ts,aside.vue,Index.vue}
import { cleanup, effect, Image, reduceMotion, signal, Text, View, windowSize } from "nsh"
import { Button, Dialog } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { button, Glyph, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import VersionManager from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { registerMessages, t as common } from "../../lang"
import { ntpModuleId, type NtpSettings } from "./config"
import { Config } from "./render/Config"
import { t } from "./render/lang"
import { Logs } from "./render/Logs"
import { createSettings, type SettingsController } from "./render/settings"
import { ntpVersions } from "./Versions"
import type { Operations } from "./Wire"

const title = "NTP Server"
registerMessages(ntpModuleId, {
  cleanup: ["NTP Server was removed. Some files remain.", "已移除 NTP Server，仍有部分文件需要清理。"],
})

function clientAddress(host: string) {
  if (host === "0.0.0.0") return "127.0.0.1"
  if (host === "::") return "::1"
  return host
}

function Usage(p: { instance: string; controller: SettingsController }) {
  const visible = signal(false)
  const settings = signal<NtpSettings>()
  let revision = 0
  function close() {
    revision++
    visible.set(false)
  }
  let previous = p.instance
  effect(() => {
    if (previous !== p.instance) close()
    previous = p.instance
  })
  cleanup(() => { revision++ })
  async function open() {
    const instance = p.instance
    if (!instance || visible()) return
    const request = ++revision
    settings.set(undefined)
    visible.set(true)
    const result = await p.controller.load()
    if (revision === request && instance === p.instance) settings.set(result?.settings)
  }

  const text = "text-sm leading-[21px] text-dialog-foreground"
  return <If when={!!p.instance}>
    <Button testID="ntp-usage" accessibilityLabel={t("usageTitle")} onPress={() => void open()}
      class={button + " ml-2.5 size-5"} tooltip={<Tip text={t("usageTitle")} fileTool />}>
      <Glyph name="http" size={20} success />
    </Button>
    <If when={visible()}>
      <Dialog testID="ntp-usage-dialog" role="dialog" accessibilityLabel={t("usageTitle")}
        animation={reduceMotion() ? "none" : "fade"} onOpenChange={e => { if (!e.open) close() }}
        class="mx-auto mb-auto rounded bg-dialog p-4 shadow-lg" backdropClass="bg-black/50"
        style={{ width: Math.min(560, windowSize().width * .92), marginTop: windowSize().height * .15 }}>
        <View class="h-[40.5px] flex-row justify-between">
          <Text class="text-lg leading-[25px] text-dialog-foreground">{t("usageTitle")}</Text>
          <Button testID="ntp-usage-close" accessibilityLabel={common("close")}
            class="size-7 -mr-1.5 -mt-2 items-center justify-center focus-visible:outline" onPress={close}>
            <Image src={icon("close")} class="size-3 tint-disabled" />
          </Button>
        </View>
        <View class="gap-3">
          <Text class={text}>{t("usageClient")}</Text>
          <If when={!!settings()} else={<Text testID="ntp-usage-unavailable" class={text}>{t("usageCheckConfig")}</Text>}>
            <View class="flex-row gap-4">
              <View class="gap-2">
                <Text class={text}>{t("usageAddress")}</Text>
                <Text class={text}>{t("listenPort")}</Text>
              </View>
              <View class="flex-1 min-w-0 gap-2">
                <Text testID="ntp-usage-address" class={text + " font-mono select-text"}>
                  {clientAddress(settings()?.host ?? "")}
                </Text>
                <Text testID="ntp-usage-port" class={text + " font-mono select-text"}>{settings()?.port}</Text>
              </View>
            </View>
          </If>
          <Text class={text}>{t("usageLan")}</Text>
          <Text class={text}>{t("usageStandardPort")}</Text>
        </View>
      </Dialog>
    </If>
  </If>
}

// The registry constructs a fresh lazy service on every activation.
export function createNtpModule() {
  return lazyService({
    typeFlag: "ntp-server", moduleType: "other", label: { en: title, zh: title },
    icon: ntpModuleId, asideIcon: { size: 18, contain: true }, asideIndex: 72,
    isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>(ntpModuleId)
    const table = serviceInstallationTable(ntpModuleId, title, client, current, {
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    provider.keepColumns = true
    provider.versionLabelOnly = true
    const navigation = versionTabs(true)
    const { source, removal } = ntpVersions(client, table)
    const RemovalPrompt = removal.view
    const versions = { static: source, homepage: { label: title, url: "https://github.com/xpf0000/ntp-server/releases" } }
    const controller = createSettings(client, list.saveWithRestart(client.saveConfig), current)
    const instance = () => {
      const state = list.service()
      if (!state || state.state !== "running" || state.error || !state.bin || list.serviceBusy() ||
          !list.installations().some(item => item.bin === state.bin)) return ""
      return JSON.stringify([state.bin, state.pid, state.generation])
    }
    const tabs = [
      { id: "service", title: () => common("service"), page: () =>
        <ServiceManager provider={provider} onNavigate={navigation.choose}
          tools={() => <Usage instance={instance()} controller={controller} />} /> },
      { id: "versions", title: () => common("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "config", title: () => common("config"), page: () => <Config client={client} controller={controller} /> },
      { id: "logs", title: () => common("accessLog"), page: () => <Logs client={client} busy={list.serviceBusy()} /> },
    ]
    async function scan() {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="ntp-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || !list.selected(),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || controller.document.saving() || source.busy() || source.active(),
      dirty: controller.document.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); list.invalidate() },
    }
  })
}

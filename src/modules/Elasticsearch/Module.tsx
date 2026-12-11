import { cleanup, signal, Text, View } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import { Action, confirm } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { registerMessages, t } from "../../lang"
import type { Operations, Profile } from "./Wire"

registerMessages("elasticsearch", {
  log: ["Log", "日志"],
  enable: ["Enable local development", "启用本地开发模式"],
  confirm: [
    "Create a private single-node database for this installation? Local applications can read and write it without a password.",
    "为此安装创建私有单节点数据库？本机应用可以免密码读写该数据库。",
  ],
  required: [
    "Enable local development on the Service tab for this installation.",
    "请在服务页为该安装启用本地开发模式。",
  ],
  local: ["Local development", "本地开发模式"],
})

const configs = ["elasticsearch.yml", "jvm.options", "log4j2.properties"] as const

export function createElasticsearchModule() {
  return lazyService(
    {
      typeFlag: "elasticsearch",
      moduleType: "searchEngine",
      label: { en: "Elasticsearch", zh: "Elasticsearch" },
      icon: "elasticsearch",
      asideIndex: 3,
      isService: true,
      isTray: true,
      platforms: ["macOS", "Linux"],
      capabilities: ["installations", "service", "check", "config", "logs"],
    },
    (current) => {
      const client = new ModuleClient<Installation, Operations>("elasticsearch")
      const { list, provider } = serviceInstallationTable("elasticsearch", "Elasticsearch", client, current, {
        switchVersion: (bin) => client.control("start", bin),
      })
      const tab = signal("service")
      const working = signal(false)
      const confirmedSave = list.saveWithRestart(client.saveConfig)
      const documents = configs.map(
        (name, i) =>
          new VersionDocuments(
            {
              current: list.current,
              target: async (bin) => {
                const profile = await client.specific("documentTarget", { bin })
                if (!profile.enabled) throw new Error(t("elasticsearch.required"))
                return {
                  bin,
                  kind: profile.id + ":" + name,
                  logs: { engine: profile.id + ":elasticsearch.log" },
                }
              },
              read: client.readConfig,
              save: confirmedSave,
              tools: (key) => client.configToolsFor(key),
              log: client.readLog,
              reveal: client.revealLog,
              clear: client.clearLog,
              clearConfirmed: (kind, cursor) => {
                if (!cursor) throw new Error(t("reload"))
                return client.clearLog(kind, cursor.id)
              },
              discard: () => confirm(t("reload"), t("discard")),
              check: {
                disabled: () => !list.selected() || list.serviceBusy(),
                run: () => void list.serviceAction("check"),
              },
            },
            {
              configId: "elasticsearch-config-" + i,
              language: ["yaml", "conf", "properties"][i],
              logId: "elasticsearch-log",
              logLabel: () => "Elasticsearch",
              logName: "engine",
            },
          ),
      )
      const scan = () => list.scan(false)
      return {
        page: () => (
          <ModulePage
            id="elasticsearch-tabs"
            selected={tab()}
            onChange={tab.set}
            tabs={[
              {
                id: "service",
                title: () => t("service"),
                page: () => (
                  <View class="flex-1">
                    <Each of={list.current() ? [list.current()!] : []} key={(r) => r.bin}>
                      {(r) => (
                        <ProfileControls
                          bin={r().bin}
                          client={client}
                          working={working}
                          current={() => current() && list.selected() === r().bin}
                        />
                      )}
                    </Each>
                    <ServiceManager provider={provider} />
                  </View>
                ),
              },
              ...configs.map((name, i) => ({
                id: "config-" + i,
                title: () => name,
                page: documents[i]!.config,
              })),
              { id: "logs", title: () => t("elasticsearch.log"), page: documents[0]!.log },
            ]}
          />
        ),
        service: {
          running: list.running,
          disabled: () =>
            working() || list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
          disabledReason: () =>
            working() || list.serviceBusy()
              ? "busy"
              : !list.selected()
                ? "notSelected"
                : "serviceStatusUnavailable",
          toggle: list.toggleService,
        },
        groupControl: list.groupControl,
        startupTargets: serviceTargets(list, scan),
        initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
        monitor: list.serviceInUse,
        tick: () => {
          void list.refreshStatus()
        },
        inUse: () => working() || list.serviceInUse() || documents.some((doc) => doc.busy()),
        dirty: () => documents.some((doc) => doc.dirty()),
        refreshInstalled: () => {
          void list.refreshAfterChange()
        },
        dispose: list.invalidate,
      }
    },
  )
}

function ProfileControls(p: {
  bin: string
  current(): boolean
  client: ModuleClient<Installation, Operations>
  working: ReturnType<typeof signal<boolean>>
}) {
  const profile = signal<Profile | null>(null),
    error = signal("")
  let open = true
  cleanup(() => {
    open = false
  })
  const load = async () => {
    error.set("")
    try {
      const value = await p.client.specific("documentTarget", { bin: p.bin })
      if (open) profile.set(value)
    } catch (cause) {
      if (open) error.set(String(cause))
    }
  }
  const enable = async () => {
    if (p.working()) return
    p.working.set(true)
    try {
      if (!(await confirm(t("elasticsearch.enable"), t("elasticsearch.confirm"))) || !open || !p.current())
        return
      const value = await p.client.specific("enableDevelopment", { bin: p.bin })
      if (open) {
        profile.set(value)
        error.set("")
      }
    } catch (cause) {
      if (open) error.set(String(cause))
    } finally {
      p.working.set(false)
    }
  }
  void load()
  return (
    <View class="min-w-0 flex-row items-center gap-2 px-4 py-2">
      <If when={!!profile() && !profile()!.enabled}>
        <Action
          id="elasticsearch-enable"
          label={t("elasticsearch.enable")}
          disabled={p.working()}
          onPress={() => void enable()}
        />
      </If>
      <If when={profile()?.enabled}>
        <Text
          testID="elasticsearch-profile"
          class="min-w-0 shrink select-text text-xs text-muted-foreground"
          style={{ numberOfLines: 1, textOverflow: "ellipsis-middle" }}
        >
          {t("elasticsearch.local") + " · " + profile()!.directory}
        </Text>
      </If>
      <If when={!!error()}>
        <Text class="text-xs text-destructive">{error()}</Text>
        <Action label={t("retry")} onPress={() => void load()} />
      </If>
    </View>
  )
}

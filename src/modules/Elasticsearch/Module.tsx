import { cleanup, signal, Text, View } from "nsh"
import { BackendError, type Installation } from "../../bridge"
import { configDialogTools, logOpenHint } from "../../components/Conf/FileTools"
import { ModuleClient } from "../../bridge/ModuleClient"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import { managedServicePages } from "../../components/VersionManager/ManagedService"
import { Action, confirm } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { registerMessages, t } from "../../lang"
import type { Operations, Profile } from "./Wire"

registerMessages("elasticsearch", {
  cleanup: ["Elasticsearch was removed. Some files remain.", "已移除 Elasticsearch，仍有部分文件需要清理。"],
  enable: ["Enable local development", "启用本地开发模式"],
  confirm: [
    "Create a private single-node database for this installation? Local applications can read and write it without a password.",
    "为此安装创建私有单节点数据库？本机应用可以免密码读写该数据库。",
  ],
  missing: ["No config file found, please reselect the version", "未找到配置文件, 请重新选择版本"],
  required: [
    "Enable local development on the Service tab for this installation.",
    "请在服务页为该安装启用本地开发模式。",
  ],
})

const configs = ["elasticsearch.yml", "jvm.options", "log4j2.properties"] as const

export function createElasticsearchModule() {
  return lazyService(
    {
      typeFlag: "elasticsearch",
      moduleType: "searchEngine",
      loadingReason: "sidebarSwitch.loading",
      sidebarColors: true,
      label: { en: "Elasticsearch", zh: "Elasticsearch" },
      icon: "elasticsearch",
      asideIcon: { size: 18, contain: true, expandedEndPadding: 10 },
      asideIndex: 3,
      isService: true,
      isTray: true,
      platforms: ["macOS", "Linux"],
      capabilities: ["installations", "service", "check", "config", "logs", "versions"],
    },
    (current) => {
      const client = new ModuleClient<Installation, Operations>("elasticsearch")
      const pages = managedServicePages(client, current, {
        module: "elasticsearch", unrecognizedCandidate: true, label: "Elasticsearch", executable: "bin/elasticsearch",
        homepage: "https://github.com/elastic/elasticsearch",
      })
      const { list, lifecycle } = pages
      const working = signal(false)
      const confirmedSave = list.saveWithRestart(client.saveConfig)
      const documents = configs.map(
        (name, i) =>
          new VersionDocuments(
            {
              current: list.current,
              refreshOnOpen: true,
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
              missingMessage: error => error instanceof BackendError && error.code === "missing"
                ? t("elasticsearch.missing") : undefined,
              save: confirmedSave,
              tools: (key) => configDialogTools(client, name.split(".").pop()!, key),
              log: client.readLog,
              reveal: client.revealLog,
              clear: client.clearLog,
              clearConfirmed: (kind, cursor) => {
                if (!cursor) throw new Error(t("reload"))
                return client.clearLog(kind, cursor.id)
              },
              discard: () => confirm(t("reload"), t("discard")),
            },
            {
              configId: "elasticsearch-config-" + i,
              language: "ini", fileCard: true, sourceOnly: true, monacoLogLayout: true,
              missingFile: () => t("elasticsearch.missing"),
              logId: "elasticsearch-log", logOpenHint,
              logLabel: () => "Elasticsearch",
              logName: "engine",
            },
          ),
      )
      const tabs = [
        pages.serviceTab(() => <Each of={list.current() ? [list.current()!] : []}
          key={r => JSON.stringify([r.bin, r.version])}>
          {r => <ProfileControls bin={r().bin} client={client} working={working}
            current={() => current() && list.selected() === r().bin} />}
        </Each>),
        pages.versionTab,
        ...configs.map((name, i) => ({
          id: "config-" + i, title: () => name,
          page: () => { list.beginConfigEditor(); return documents[i]!.config() },
        })),
        { id: "logs", title: () => t("managedService.log"), page: documents[0]!.log },
      ]
      return {
        ...lifecycle,
        page: pages.page(tabs),
        service: {
          ...lifecycle.service,
          disabled: () => working() || lifecycle.service.disabled(),
          disabledReason: () => working() ? "sidebarSwitch.busy" : lifecycle.service.disabledReason(),
        },
        inUse: () => working() || lifecycle.inUse() || documents.some(doc => doc.busy()),
        dirty: () => documents.some(doc => doc.dirty()),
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
    <If when={!!error() || (!!profile() && !profile()!.enabled)}>
      <View class="min-w-0 flex-row items-center gap-2 px-4">
        <If when={!!profile() && !profile()!.enabled}>
          <Action id="elasticsearch-enable" label={t("elasticsearch.enable")}
            disabled={p.working()} onPress={() => void enable()} />
        </If>
        <If when={!!error()}>
          <Text class="text-xs text-destructive">{error()}</Text>
          <Action label={t("retry")} onPress={() => void load()} />
        </If>
      </View>
    </If>
  )
}

// FlyEnv c39c72d plugins/kafka/render/{Module.ts,Index.vue,aside.vue,Config.vue,Logs.vue}
import { effect, Text, untracked, View } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { confirm } from "../../components/UI"
import VersionManager from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { t } from "../../lang"
import { parallelArchiveSource } from "../ParallelArchiveSource"
import { JavaColumn } from "./render/JavaColumn"
import { kafkaError, KafkaT } from "./render/lang"
import { createKafkaStore } from "./render/store"
import { createTopics } from "./render/TopicController"
import { Topics } from "./render/Topics"
import type { Operations } from "./Wire"

export function createKafkaModule(openJava: () => void) {
  return lazyService({
    typeFlag: "kafka", moduleType: "cacheAndQueue", label: { en: "Kafka", zh: "Kafka" },
    icon: "kafka", asideIcon: { size: 18, contain: true }, asideIndex: 49,
    isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("kafka")
    const localized = <T,>(result: Promise<T>) => result.catch(cause => { throw kafkaError(cause) })
    const service = {
      ...client,
      control: (...args: Parameters<typeof client.control>) => localized(client.control(...args)),
      startVersion: (bin: string) => localized(client.startVersion(bin)),
      restartSaved: (bin: string, generation: number) => localized(client.restartSaved(bin, generation)),
    }
    const table = serviceInstallationTable("kafka", "Kafka", service, current, {
      switchVersion: (bin, interactive) => service.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    const navigation = versionTabs(true)
    const java = createKafkaStore(client, current, bin => {
      const state = list.service()
      return list.serviceBusy() || (state?.bin === bin &&
        (state.state === "running" || state.state === "starting" || state.state === "stopping"))
    })
    const topics = createTopics(client, current)
    provider.keepColumns = true
    provider.rowColumn = {
      label: "Java", width: 160,
      content: row => <JavaColumn store={java} bin={row.bin} openJava={openJava} />,
      issueContent: row => <JavaColumn store={java} bin={row.bin} openJava={openJava} />,
    }
    const initialRows = list.installations()
    let manualScan = false
    provider.scan = async () => {
      manualScan = true
      try {
        const ok = await list.scan()
        if (ok && current()) await java.refresh(true)
        return ok
      } finally {
        manualScan = false
      }
    }
    const { source, removal } = parallelArchiveSource(client, table, {
      module: "kafka", label: "Kafka", name: version => "Kafka-" + version,
      matches: (directory, bin, version) => bin === directory + "/bin/kafka-server-start.sh" &&
        directory.endsWith("/kafka/packages/" + version),
    })
    const RemovalPrompt = removal.view
    const versions = { static: source, homepage: { label: "Kafka", url: "https://kafka.apache.org/downloads" } }

    // Both the log resolver and the configuration revision belong to this bin.
    const save = list.saveWithRestart(client.saveConfig)
    const files = new VersionDocuments({
      current: list.current,
      refreshOnOpen: true,
      target: async bin => ({ kind: bin, bin, cacheKey: JSON.stringify([bin, list.current()?.version]) }),
      read: client.readConfig,
      save: (text, revision, target) => {
        if (!current() || list.current()?.bin !== target.bin) throw new Error(t("notSelected"))
        return save(text, revision)
      },
      tools: bin => client.configToolsFor(bin),
      log: client.readLog, clear: client.clearLog, clearConfirmed: client.clearConfirmedLog, reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
    }, { configId: "kafka-config-editor", language: "ini", logId: "kafka-log", logLabel: () => t("accessLog") })

    function Service() {
      return <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose}
        emptyState={() => <View class="h-[60px] items-center justify-center">
          <Text class="text-sm text-muted-foreground">{t("kafka.noData")}</Text>
        </View>} />
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: Service },
      { id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "topics", title: () => KafkaT("topics"), page: () =>
        <Topics model={topics} bin={list.current()?.bin} javaHome={java.getBinding(list.current()?.bin)?.javaHome} /> },
      { id: "config", title: () => t("config"), page: files.config },
      { id: "logs", title: () => t("accessLog"), page: files.log },
    ]
    function Page() {
      // Reconcile on page re-entry (the Java page may just have changed) and
      // after successful scans, including a transfer that published a new row.
      effect(() => {
        if (list.installations() !== initialRows && !list.fetching() && !list.scanError() && !manualScan)
          untracked(() => { void java.refresh() })
      })
      return <ModulePage id="kafka-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />
    }
    async function scan() {
      const ok = await list.scan(false)
      if (ok && current()) {
        navigation.scanned(list.selected())
        await java.refresh()
      }
      return ok
    }
    return {
      page: () => <Page />,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && (!list.selected() || java.busy())),
        disabledReason: () => list.serviceBusy() || java.busy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || files.busy() || java.busy() || topics.busy() || source.busy() || source.active(),
      dirty: files.dirty,
      refreshInstalled: () => {
        void list.refreshAfterChange().then(ok => { if (ok && current()) void java.refresh() })
      },
      dispose: () => { removal.close(); source.dispose(); list.invalidate() },
    }
  })
}

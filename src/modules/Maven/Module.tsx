import { effect, platform, signal, untracked, View, type JSX } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { installationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { Segments } from "../../components/UI"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { t } from "../../lang"

const Maven = {
  typeFlag: "maven",
  label: "Maven",
  capabilities: ["installations", "packageCatalog"],
} as const

type ProviderPage = { page: () => JSX.Element; pending: () => boolean; dispose: () => void }

export function createMavenTab(
  sessions: TerminalSessions, current: () => boolean,
  createSdkman?: (refreshInstalled: () => Promise<boolean>) => ProviderPage,
) {
  const client = new ModuleClient<Installation>(Maven.typeFlag)
  const { list, provider } = installationTable(Maven.typeFlag, Maven.label, client, current)
  provider.highlightEnvironment = true
  const source = signal("local")
  const sdkman = createSdkman?.(list.refreshAfterChange)
  const catalogs = new PackageSources(platform.os, false, client)
  const operations = new CatalogOperations(sessions, catalogs, {
    module: Maven.typeFlag,
    label: Maven.label,
    installed: list.refreshAfterChange,
  })
  let loaded = false
  const page = () => {
    effect(() => {
      if (source() !== "local") return
      untracked(() => {
        if (!loaded && !list.fetching()) void list.scan(false).then(result => { loaded = result })
      })
    })
    return <View class="flex-1 min-h-0 gap-3">
      <If when={catalogs.options.length > 0}>
        <Segments id="maven-source" value={source()} onChange={source.set}
          items={[
            { value: "local", title: t("installed") },
            { value: "library", title: t("versions") },
            ...(sdkman ? [{ value: "maven-sdkman", title: "SDKMAN" }] : []),
          ]} />
      </If>
      <If when={source() === "local"}><ServiceManager provider={provider} /></If>
      <If when={source() === "library"}><VersionManager provider={{
        title: Maven.label,
        catalogs,
        operations,
        homepage: { label: "maven.apache.org", url: "https://maven.apache.org/" },
      }} /></If>
      <If when={source() === "maven-sdkman" && !!sdkman}>{sdkman?.page()}</If>
    </View>
  }
  return {
    tabs: [{ id: "maven", title: () => Maven.label, page }],
    pending: () => operations.pending() || sessions.owns(Maven.typeFlag) || !!sdkman?.pending(),
    refreshInstalled: () => {
      if (loaded || list.fetching()) void list.refreshAfterChange()
    },
    dispose: () => {
      sdkman?.dispose()
      operations.dispose()
      catalogs.dispose()
      list.invalidate()
    },
  }
}

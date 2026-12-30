import { platform, signal } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { projectWorkspace } from "../../components/LanguageProjects/Module"
import ModulePage, { type ModuleTab } from "../../components/ModulePage/Index"
import { runtimeServiceTable } from "../../components/LanguageProjects/RuntimeService"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { lazyModule } from "../../core/Module/LazyService"
import { registerMessages, t } from "../../lang"
import { createAndroid } from "./AndroidToolchain"
import { flutterChannels } from "./Channels"
import { createGeneral } from "./General"
import { ProjectDrawer } from "./ProjectDrawer"
import { projectLabel } from "./ProjectMessages"
import type { Operations } from "./Wire"

registerMessages("flutter", {
  projects: ["Flutter Projects", "Flutter 项目"],
  cleanup: ["Flutter was removed. Some files remain.", "已移除 Flutter，仍有部分文件需要清理。"],
})

export function createFlutterModule(openLicense: () => void) {
  const windows = platform.os === "windows"
  return lazyModule({
    typeFlag: "flutter", moduleType: "language", label: { en: "Flutter", zh: "Flutter" },
    icon: "flutter", asideIcon: { size: 18 }, asideIndex: 20, isService: true, isTray: true,
    platforms: ["macOS", "Windows"], capabilities: ["installations", "versions", "projectServices", "config", "logs", "terminal"],
    ...(windows ? { capabilities: ["installations", "projectServices", "config", "logs"] as const } : {}),
  }, current => {
    const client = new ModuleClient<Installation, Operations>("flutter")
    const table = runtimeServiceTable("flutter", "Flutter", client, current)
    const { list } = table
    const tab = signal(windows ? "projects" : "general")
    const platformTabs = () => {
      const archive = managedArchiveSource("flutter", "Flutter", client, table, {
        prefix: "flutter", executable: "bin/flutter",
        localRemoval: platform.os === "macos" ? client.removalIdentity : undefined,
        refreshOnTransferEnd: platform.os === "macos",
      })
      const Removal = archive.removal.view
      const versions = { static: flutterChannels(archive.source), insetLibrary: platform.os === "macos",
        homepage: { label: "Flutter", url: "https://docs.flutter.dev/release/archive" } }
      const general = createGeneral(client, current)
      const android = createAndroid(client, current)
      return {
        general: { id: "general", title: () => "General", page: general.page },
        additional: [
          { id: "versions", title: () => t("versions"), page: () => <><VersionManager provider={versions} /><Removal /></> },
          { id: "android", title: () => "Android", page: android.page },
        ],
        inUse: () => general.pending() || android.pending() || archive.source.active() || archive.source.busy(),
        dispose() {
          general.dispose()
          android.dispose()
          archive.removal.close()
          archive.source.dispose()
        },
      }
    }
    const extras = windows ? undefined : platformTabs()
    const context = { client, current, installations: list.installations, scan: () => list.scan(false),
      dirty: signal(false), pending: signal(false), created: () => tab.set("projects") }
    const projects = projectWorkspace("flutter", current, {
      runtimeProjects: true, interactiveSudo: platform.os === "macos",
      title: () => t("flutter.projects"), runtimeLabel: () => "Flutter", openLicense,
      headerAction: {
        id: "flutter-project-new", icon: "code_library", title: () => projectLabel("createProjectTitle"),
        render: (store, close) => <ProjectDrawer context={context} store={store} close={close} />,
      },
      rowAction: {
        id: "flutter-edit", icon: "edit", replaceEdit: true,
        get title() { return t("languageProjects.editAction") + " (Flutter)" },
        render: (id, close, store) => <ProjectDrawer context={context} store={store} id={id} close={close} />,
      },
    }, { installations: list.installations, scanError: list.scanError, scan: context.scan })
    const tabs: ModuleTab[] = [
      ...(extras ? [extras.general] : []),
      { id: "projects", title: () => t("flutter.projects"), page: projects.page },
      { id: "service", title: () => t("service"), page: table.page },
      ...(extras?.additional ?? []),
    ]
    const choose = (id: string) => {
      tab.set(id)
      if (id === "service") void list.scan(false)
    }
    return {
      ...projects,
      page: () => <ModulePage id="flutter-tabs" tabs={tabs} selected={tab()} onChange={choose} />,
      dirty: () => projects.dirty() || context.dirty(),
      inUse: () => context.pending() || projects.inUse() || !!extras?.inUse(),
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose() {
        extras?.dispose()
        list.invalidate()
      },
    }
  })
}

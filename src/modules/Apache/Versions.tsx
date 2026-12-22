import { platform } from "nsh"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { t } from "../../lang"

export function apacheVersions(sessions: TerminalSessions, client: ModuleClient, installed: () => Promise<boolean>) {
  const catalogs = new PackageSources(platform.os, false, client)
  const operations = new CatalogOperations(sessions, catalogs, {
    module: "apache", label: "Apache", installed, inlineBrew: true, portPresenceOnly: true,
  })
  const provider = {
    catalogs, operations,
    homepage: { label: "Apache", url: "https://www.apachelounge.com/download/" },
  }
  return {
    navigation: versionTabs(catalogs.options.length > 0),
    tab: { id: "versions", title: () => t("versions"), page: () => <VersionManager provider={provider} /> },
    inUse: () => operations.pending() || sessions.owns("apache"),
    dispose: () => { operations.dispose(); catalogs.dispose() },
  }
}

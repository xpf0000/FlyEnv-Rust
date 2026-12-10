import { profile, profileLoaded } from "./Store"
import { effect, signal } from "nsh"
import { t } from "../../lang/index"
import ServiceManager from "../../components/ServiceManager/Index"
import VersionManager from "../../components/VersionManager/Index"
import { Configuration, Logs } from "./Files"
import ModulePage, { type ModuleTab } from "../../components/ModulePage/Index"
import { installedProvider } from "./ServiceProvider"
import type { VersionManagerProvider } from "../../components/VersionManager/Provider"

const tab = signal("service")
export default function NginxPage(p: { versions: VersionManagerProvider }) {
  let chooseOnEntry = true
  effect(() => {
    if (chooseOnEntry && profileLoaded()) {
      chooseOnEntry = false
      if (!profile().selected) tab.set("versions")
    }
  })
  const choose = (id: string) => {
    chooseOnEntry = false
    tab.set(id)
  }
  const tabs: ModuleTab[] = [
    {
      id: "service",
      title: () => t("service"),
      page: () => (
        <ServiceManager provider={installedProvider} onVersions={() => choose("versions")} />
      ),
    },
    {
      id: "versions",
      title: () => t("versions"),
      page: () => <VersionManager provider={p.versions} />,
    },
    { id: "config", title: () => t("config"), page: Configuration },
    { id: "errorLog", title: () => t("errorLog"), page: () => <Logs kind="error" /> },
    { id: "accessLog", title: () => t("accessLog"), page: () => <Logs kind="access" /> },
  ]
  return <ModulePage id="nginx-tabs" tabs={tabs} selected={tab()} onChange={choose} />
}

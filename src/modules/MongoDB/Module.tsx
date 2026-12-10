import { ModuleClient } from "../../bridge/ModuleClient"
import ServiceManager from "../../components/ServiceManager/Index"
import { installationTable } from "../../components/ServiceManager/Installations"
import ModulePage from "../../components/ModulePage/Index"
import type { ModuleDefinition } from "../../core/AppModules"
import { lazyModule } from "../../core/Module/LazyService"
import { t } from "../../lang/index"

export function createMongoModule(): ModuleDefinition {
  return lazyModule({
    typeFlag: "mongodb", moduleType: "dataBaseServer", label: {en: "MongoDB", zh: "MongoDB"},
    icon: "mongodb", asideIndex: 8, isService: true, isTray: true, capabilities: ["installations"],
  }, current => {
    const { list, provider } = installationTable("mongodb", "MongoDB", new ModuleClient("mongodb"), current)
    const tabs = [{id: "service", title: () => t("service"), page: () => <ServiceManager provider={provider} />}]
    return {
      page: () => <ModulePage id="mongodb-tabs" tabs={tabs} selected="service" onChange={() => {}} />,
      initialize: () => list.scan(false),
      refreshInstalled: () => void list.refreshAfterChange(),
      dispose: list.invalidate,
    }
  })
}

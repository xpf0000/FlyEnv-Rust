import { effect, mount, View } from "nsh"
import { Window } from "nsh/desktop"
import { BackendError } from "../../src/bridge"
import { ManagerTable } from "../../src/components/VersionManager/ManagerTable"
import { ManagerCatalog } from "../../src/components/VersionManager/PackageSources"

export default function PortMissingProbe() {
  const catalog = new ManagerCatalog(async () => {
    throw new BackendError("managerMissing", "Package manager is not installed")
  })
  effect(() => { void catalog.load() })
  return <View class="flex-1">
    <ManagerTable manager="port" catalog={catalog} />
  </View>
}

mount(() => <Window id="main"><PortMissingProbe /></Window>)

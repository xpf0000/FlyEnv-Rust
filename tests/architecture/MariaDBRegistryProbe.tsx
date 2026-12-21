import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { modules } from "../../src/app/Composition"

function checkRegistry() {
  const maria = modules.get("mariadb")
  if (!maria || maria.moduleType !== "dataBaseServer" || maria.asideIndex !== 7 ||
      maria.label.zh !== "MariaDB" || maria.label.en !== "MariaDB" || maria.icon !== "mariadb")
    throw new Error("MariaDB sidebar metadata")
  if (!maria.isTray || !maria.service?.toggle || !maria.groupControl || !maria.startupTargets)
    throw new Error("MariaDB tray or startup hooks")
  if (maria.capabilities?.join() !== "installations,packageCatalog,service,check,config,logs")
    throw new Error("MariaDB capabilities")
  modules.applyVisibility({ mariadb: true })
  if (!modules.select("mariadb")) throw new Error("Cannot select MariaDB")
  modules.applyVisibility({ mariadb: false })
  if (modules.select("mariadb") || modules.get("mariadb") !== maria)
    throw new Error("Hidden MariaDB lost its owner or is still selectable")
  modules.applyVisibility({ mariadb: true })
  if (!modules.navigation().includes(maria)) throw new Error("Cannot restore MariaDB")
}

const result = signal("Ready")
function verify() {
  try { checkRegistry(); result.set("MariaDB registry passed") }
  catch (error) { result.set(String(error)) }
}

mount(() => <Window id="main"><View>
  <Button testID="verify" onPress={verify}><Text>Run</Text></Button>
  <Text>{result()}</Text>
</View></Window>)

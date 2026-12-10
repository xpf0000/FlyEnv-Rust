import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { TerminalSessions } from "../../src/components/Terminal/Sessions"
import { createRedisModule } from "../../src/modules/Redis/Module"
import { createNginxModule } from "../../src/modules/Nginx/Module"
import { nginxPaths } from "../../src/modules/Nginx/Api"
import { request } from "../../src/bridge"

function Probe() {
  const result = signal("Ready")
  async function verify() {
    const sessions = new TerminalSessions(() => {})
    const local = [createNginxModule(sessions), createRedisModule(sessions)]
    const manifests = await request<{typeFlag: string; capabilities: string[]}[]>("application.modules")
    if (manifests.length !== local.length) throw Error("Unexpected registered module count")
    for (const item of local) {
      const remote = manifests.find(m => m.typeFlag === item.typeFlag)
      if (!remote || [...remote.capabilities].sort().join() !== [...(item.capabilities ?? [])].sort().join())
        throw Error("Incorrect capabilities for " + item.typeFlag)
    }
    const prefix = await nginxPaths.prefix()
    if (await nginxPaths.log("access") !== prefix + "/logs/access.log") throw Error("incorrect module paths")
    result.set("Registered manifests match")
  }
  return <View>
    <Action id="verify" label="Verify registered modules" onPress={() => void verify().catch(e => result.set(String(e)))}/>
    <Text>{result()}</Text>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

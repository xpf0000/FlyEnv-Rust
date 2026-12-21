import { mount, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import { messageError } from "../../src/core/Notification"
import { createPgAdmin } from "../../src/modules/PostgreSQL/PgAdmin"
import { locale } from "../../src/lang"

function Probe() {
  locale.set("zh-CN")
  let finish: () => void
  const client = {
    specific: (name: string) => name === "pgAdminOpen"
      ? new Promise<{url: string}>(resolve => { finish = () => resolve({ url: "http://127.0.0.1:5050" }) })
      : Promise.resolve({ phase: "installing" }),
  }
  const panel = createPgAdmin(client as unknown as Parameters<typeof createPgAdmin>[0], () => true, async () => ({opened: true}))
  return <View class="flex-1 justify-center">
    <Action id="install" label="Install" onPress={() => { void panel.open(); void panel.tick() }} />
    <Action id="poll" label="Poll" onPress={() => void panel.tick()} />
    <Action id="finish" label="Finish" disabled={!panel.opening()} onPress={() => finish()} />
    <Action id="error" label="Error" onPress={() => messageError("Other task")} />
    <Action id="dispose" label="Dispose" onPress={() => panel.dispose()} />
    <MessageLayer />
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

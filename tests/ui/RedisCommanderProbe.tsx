import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI/index"
import { message, notice } from "../../src/core/Notification"
import { CommanderButton, RedisCommander } from "../../src/modules/Redis/Commander"
import "../../src/modules/Redis/lang"

const calls = signal(0), browsed = signal(0)
let issue: ((result: {url: string}) => void) | undefined
let browserFailed = true
const panel = new RedisCommander({
  open: () => { calls.update(count => count + 1); return new Promise(done => { issue = done }) },
  status: async () => ({phase: "installing", pid: null, port: null, error: null})
}, () => true, async () => {
  if (browserFailed) { browserFailed = false; throw Error("sensitive URL from platform") }
  browsed.update(count => count + 1)
  return { opened: true }
})
const local = "http://127.0.0.1:8081/sso?access_token=fixture.only.unit"
mount(() => <Window id="probe" title="Panel lifecycle"><View>
  <CommanderButton commander={panel} />
  <Action id="duplicate" label="Repeat request" onPress={() => void panel.open()} />
  <Action id="progress" label="Read progress" onPress={() => void panel.tick()} />
  <Action id="local" label="Return local target" onPress={() => issue?.({url:local})} />
  <Action id="foreign" label="Return unbound target" onPress={() => issue?.({url:"http://example.invalid"})} />
  <Action id="dispose" label="End module session" onPress={() => panel.dispose()} />
  <Text>{calls() + " requests / " + browsed() + " opened"}</Text>
  <Text>{notice() ? message(notice()!) : ""}</Text>
</View></Window>)

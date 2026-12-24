import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { FlyEnv } from "flyenv-native"
import { Action } from "../../src/components/UI"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import { createHttpServeModule } from "../../src/modules/HttpServe/Module"

const url = "http://localhost:8080/"
const rows = [{ path: "/example", host: [url], port: 8080, run: true }]
const image = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
const exportsStarted = signal(0)
const panels = signal(0)
let release: (() => void) | undefined

FlyEnv.request = async (route, args) => {
  if (route === "httpserver.ext.list") return JSON.stringify(rows)
  const target = JSON.parse(args)
  if (route !== "httpserver.ext.qr" || target.path !== "/example" || target.url !== url) throw new Error(route)
  if (target.export) {
    exportsStarted.update(count => count + 1)
    if (exportsStarted() === 1) throw new Error("fixture encoding failure")
    await new Promise<void>(resolve => { release = resolve })
  }
  return JSON.stringify(image)
}
const module = createHttpServeModule({
  choose: async () => false, watch: () => () => {}, openDirectory: async () => {},
  saveQr: async () => { panels.update(count => count + 1) },
})
void module.initialize?.()
mount(() => <Window id="main"><View class="flex-1 p-3">
  <Text>{"exports " + exportsStarted() + " panels " + panels()}</Text>
  <Action id="release" label="Release" onPress={() => release?.()} />
  {module.page?.()}
  <MessageLayer />
</View></Window>)

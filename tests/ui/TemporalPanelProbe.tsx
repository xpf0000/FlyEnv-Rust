// Keep the real bridge decoder, running row, module button and message layer.
import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { FlyEnv } from "flyenv-native"
import { AppModules } from "../../src/core/AppModules"
import { Action } from "../../src/components/UI"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import { createTemporalModule } from "../../src/modules/Temporal/Module"
import { locale } from "../../src/lang"

function Probe() {
  locale.set("en")
  const module = new AppModules("Linux", [createTemporalModule()]).get("temporal")!
  const dir = "/srv/test/app/temporal/1.31.2"
  const bin = dir + "/temporal-server"
  const active = signal(false)
  const attempts = signal(0)
  const unexpected = signal("")
  const failures = [
    {code:"network", message:"HTTP 403 for releases/latest"},
    {code:"download", message:"HTTP 403 for ui-server.tar.gz"},
    {code:"source", message:"No matching Temporal UI release asset"},
    {code:"ownership", message:"UI owner changed"},
  ]
  FlyEnv.request = async route => {
    if (route === "application.commandEnvironment") return JSON.stringify({
      revision:"1", isolated:true, managed:[], inherited:[], completed:[], failures:[], aliases:[], refreshError:null,
    })
    if (route === "application.installed") return JSON.stringify([{module:"temporal", issues:[], items:[{
      source:"FlyEnv", version:"1.31.2", bin, installDir:dir, aliases:[], inPath:false, inEnvironment:false,
    }]}])
    if (route === "temporalPreferences.get") return JSON.stringify({selected:bin, dirs:[], notes:{}})
    if (route === "temporal.status") return JSON.stringify({state:"running",pid:23,bin,generation:1})
    if (route === "temporal.ext.openPanel" && attempts() < failures.length) {
      const failure = failures[attempts()]
      attempts.update(n => n + 1)
      throw Error(JSON.stringify(failure))
    }
    unexpected.set(route)
    throw Error("Unexpected " + route)
  }
  const Page = module.page!
  return <View class="flex-1">
    <Action id="init" label="Initialize" onPress={async () => { if (await module.initialize?.()) active.set(true) }} />
    <Text>{"Requests " + attempts() + " unexpected " + (unexpected() || "none")}</Text>
    <If when={active()}><Page /></If>
    <MessageLayer />
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)

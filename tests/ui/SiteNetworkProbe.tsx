import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { createSiteNetwork } from "../../src/modules/Hosts/SiteNetwork"
import type { SiteDnsStatus } from "../../src/modules/Hosts/Wire"

function Probe() {
  let status: SiteDnsStatus = {
    available: false, helper: "outdated", revision: "v50", port: 1053, enabled: false,
    writeHosts: false, ipv6: true, running: false, domains: [], installed: [], conflicts: [], error: null,
  }
  const requests = signal<string[]>([])
  const result = signal("initial")
  const mark = (what: string) => requests.set([...requests(), what])
  let fail = true
  const network = createSiteNetwork({
    read: async () => status,
    enroll: async revision => {
      mark("enroll-" + revision)
      status = { ...status, available: true, helper: "ready", revision: "v51" }
      return status
    },
    apply: async args => {
      mark("apply-" + args.revision)
      if (fail) {
        fail = false
        throw new Error("foreign resolver")
      }
      status = { ...status, ...args, revision: "saved" }
      return status
    },
  }, () => true)
  const configure = (revision: string) => {
    result.set("pending")
    void network.configure({ revision, enabled: true, ipv6: true, writeHosts: false })
      .then(reply => result.set(reply.enabled ? "enabled" : "unchanged"))
      .catch(e => result.set(e.message === "foreign resolver" ? "conflict" : "stale"))
  }
  void network.status()
  return <View class="flex-1">
    <Text>{result()}</Text>
    <Text>{network.state()?.revision ?? "loading"}</Text>
    <Text>{"events " + requests().join(",")}</Text>
    <Button testID="repair" onPress={() => {
      status = {...status, enabled:true}
      fail = false
      void network.install().then(() => result.set("repaired"))
    }}><Text>Repair</Text></Button>
    <Button testID="toggle" onPress={() => configure(network.state()!.revision)}><Text>Configure</Text></Button>
    <Button testID="stale" onPress={() => configure("v50")}><Text>Stale</Text></Button>
    <Button testID="twice" onPress={() => {
      void Promise.allSettled([network.enableWriter(), network.enableWriter()]).then(replies =>
        result.set(replies.map(r => r.status).join(",")))
    }}><Text>Manual writer</Text></Button>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

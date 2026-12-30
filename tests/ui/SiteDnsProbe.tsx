import { keymap, mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { BackendError } from "../../src/bridge"
import { SiteDns, dnsPending, type SiteDnsActions } from "../../src/modules/Hosts/SiteDns"
import type { SiteDnsStatus } from "../../src/modules/Hosts/Wire"

function Probe() {
  const mode = signal("read")
  const result = signal("")
  let extended = false
  let finishReveal: (() => void) | undefined
  let reveals = 0
  keymap.bind("mod+j", () => finishReveal?.())
  const writes = signal(0)
  let release: (() => void) | undefined
  let attempts = 0
  let state: SiteDnsStatus = {
    available: false, helper: "unavailable", enabled: false, writeHosts: false, running: false, ipv6: true, port: 1053, revision: "0",
    domains: ["test", "demo.invalid"], installed: [], conflicts: [], error: null,
  }
  if (dnsPending({ ...state, enabled: true, domains: [] })) throw Error("Last site should release the listener")
  if (!dnsPending({ ...state, enabled: true, running: true, domains: [] })) throw Error("Stray listener")
  const actions: SiteDnsActions = {
    status: async () => {
      if (extended) return state
      if (++attempts === 1) throw Error("read failed")
      if (attempts === 3) return new Promise(resolve => {
        release = () => resolve({ ...state, error: "stale result" })
      })
      if (attempts === 4) setTimeout(() => { release?.(); result.set("stale read returned") }, 180)
      return state
    },
    install: async () => {
      state = { ...state, available: true, helper: "ready" }
      result.set("installed")
      return state
    },
    configure: async args => {
      if (args.revision !== state.revision) throw Error("stale revision")
      writes.update(count => count + 1)
      if (writes() === 1) throw Error("access denied")
      const conflict = writes() === 2
      state = {
        ...state, ...args, running: args.enabled, revision: String(writes()),
        installed: !args.enabled ? [] : conflict ? ["demo.invalid"] : state.domains,
        conflicts: conflict ? ["test"] : [],
      }
      result.set([String(args.enabled), String(args.ipv6), String(args.writeHosts)].join(" "))
      return state
    },
  }
  const close = () => mode.set("")
  return <View class="flex-1">
    <Action id="probe-open" label="Open" onPress={() => mode.set("read")} />
    <Action id="probe-slow" label="Pending reveal" onPress={() => {
      extended = true
      state = { ...state, domains: ["slow.test","unavailable.invalid"] }
      mode.set("read")
    }} />
    <Action id="probe-rules" label="Mixed rules" onPress={() => {
      extended = true
      state = { ...state, domains: ["test", "taken.invalid", "a".repeat(63) + "." + "b".repeat(63) + ".invalid"],
        installed: ["test", "stray.invalid"], conflicts: ["taken.invalid"], helper:"outdated" }
      mode.set("read")
    }} />
    <Action id="probe-empty" label="Clear" onPress={() => {
      extended = true
      state = { ...state, domains: [], installed: [], conflicts: [], helper: "otherRoot", enabled: true }
      mode.set("read")
    }} />
    <Text>{result()}</Text>
    <Text>{"changes " + writes()}</Text>
    <If when={mode() === "read"}><SiteDns actions={actions} close={close} reveal={async rule => {
      if (rule.domain === "slow.test") {
        result.set("pending " + ++reveals)
        return new Promise<boolean>(resolve => {
          finishReveal = () => { result.set("returned " + reveals); resolve(false) }
        })
      }
      if (rule.domain === "unavailable.invalid") return false
      result.set("reveal " + rule.domain + " " + rule.revision)
      if (rule.domain === "taken.invalid") throw new BackendError("siteResolverMissing", "/private/etc/resolver/taken.invalid")
      return rule.revision === state.revision
    }} /></If>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)

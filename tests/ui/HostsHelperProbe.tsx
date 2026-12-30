import { keymap, mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { nativeFailure, onHelperUnavailable } from "../../src/bridge"
import { createHelper } from "../../src/components/FlyEnvHelper/Controller"
import { HelperDialog } from "../../src/components/FlyEnvHelper/Index"
import { SystemHosts, type HostsWriter } from "../../src/modules/Hosts/SystemHosts"
import { createHelperSync } from "../../src/modules/Hosts/SiteNetwork"
import "../../src/components/FlyEnvHelper/lang"
import { locale } from "../../src/lang"
import { applyAppearance } from "../../src/theme"

// Exercise the global desktop installer and the editor together. Replace
// only privileged I/O. The first read fails before file dispatch.
function Probe() {
  const log = signal("steps")
  const record = (step: string) => log.set(log() + "/" + step)
  const fail = async (): Promise<never> => { throw Error("unexpected privileged operation") }
  let complete: (() => void) | undefined
  let ready = false
  let reloading = false
  let failSync: (() => void) | undefined
  let delaySync = false
  const { helperRevision, syncAfterHelper } = createHelperSync(async () => {
    record("sync")
    if (!delaySync) return true
    return new Promise<boolean>((_, reject) => {
      failSync = () => { record("failed"); reject(Error("pending hosts write failed")) }
    })
  })
  const controller = createHelper({
    os:"macos", check:fail, info:fail,
    install: () => new Promise(resolve => {
      record("install")
      complete = () => { ready = true; resolve(true) }
    }),
    sync: syncAfterHelper,
    terminal:{ namespace:"settings", key:"test", title:()=>"test", open:fail,
      channel:{read:fail, close:fail, write:fail, resize:fail} },
  })
  onHelperUnavailable(reason => { void controller.need(reason) })
  keymap.bind("mod+j", () => complete?.())
  keymap.bind("mod+y", () => { delaySync = true; complete?.() })
  keymap.bind("mod+k", () => failSync?.())
  keymap.bind("mod+l", () => { locale.set("zh-CN"); applyAppearance("dark","#409eff") })
  const unavailable = () => nativeFailure(Error(JSON.stringify({
    code:"helperUnavailable", causeCode:"helper_key_missing", message:"The FlyEnv Helper is not installed",
  })))
  const path = "/private/etc/hosts"
  const writer: HostsWriter = {
    helperBusy: () => controller.phase() !== "idle",
    helperRevision,
    status: async () => ({available:ready, reason:null, path}),
    enable: async () => { record("enable"); return false },
    prepare: async args => ({id:"test", path, action:args.action, changed:true, digest:args.digest}),
    commit: async () => { record("commit"); reloading = true; return {changed:true,warning:null} },
    cancel: fail,
  }
  return <View class="flex-1 bg-background">
    <Text>{log()}</Text>
    <SystemHosts writer={writer} close={() => record("close")} reveal={fail}
      read={async () => {
        record("read")
        if (!ready || reloading) throw unavailable()
        return {path,content:"127.0.0.1     example.test",digest:"ready",entries:"",merged:"",error:null}
      }} />
    <HelperDialog controller={controller} />
  </View>
}
mount(() => <Window id="main" titleBar={{style:"hidden",height:30}}>{Probe}</Window>)

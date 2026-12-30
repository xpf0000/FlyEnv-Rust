// Only the outer app, the fixed document and IPC are fixtures. The drawer,
// editor, confirmation and message overlay come from the registered module.
import { mount, signal, Text, View, windowSize } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { BackendError } from "../../src/bridge"
import { SystemHosts } from "../../src/modules/Hosts/SystemHosts"
import { applyAppearance } from "../../src/theme"
import { settings } from "../../src/store/Preferences"
import { locale } from "../../src/lang"
import { message, notices, windowMessages } from "../../src/core/Notification"

function ManualHostsCapture() {
  const mode = signal("")
  const path = "/private/etc/hosts"
  const content = "127.0.0.1     localhost\n# FlyEnv\n127.0.0.1     helper.invalid\n"
  const result = signal("")
  let events: string[] = []
  const select = (state:string) => {
    const dark = windowSize().width <= 960
    applyAppearance(dark ? "dark" : "light",dark ? "#409eff" : "#1573e6")
    locale.set(dark ? "zh-CN" : "en")
    settings.update(value => ({...value, codeFont:"Menlo"}))
    events = []
    notices.set([])
    mode.set(state)
  }
  const close = () => {
    result.set(JSON.stringify([events, notices().slice().reverse().map(message)]))
    windowMessages().forEach(item => item.dismiss())
    mode.set("")
  }
  return <View class="flex-1 bg-background">
    <If when={!mode()}>
      <Each of={["ready","read","write","reload"]} key={state => state}>
        {state => <Action label={state()} id={state()} onPress={() => select(state())} />}
      </Each>
      <Text>{result()}</Text>
    </If>
    <If when={!!mode()}>
      <SystemHosts reveal={async () => { events.push("reveal"); return true }} close={close}
        read={async () => {
          events.push("readHosts")
          if (mode() === "read" || (mode() === "reload" && events.length > 1)) throw Error("private read failure")
          return { path, content, digest:"test", entries:"", merged:content, error:null }
        }}
        writer={{
          status:async () => ({available:true, reason:null}),
          prepare:async args => ({path,id:"fixture",action:args.action,digest:args.digest,changed:false}),
          cancel:async () => true,
          commit:async () => {
            events.push("replaceHosts")
            if (mode() === "write") throw new BackendError("helperRejected","write denied")
            return {changed:false,warning:null}
          },
        }} />
    </If>
  </View>
}
mount(() => <Window id="main" titleBar={{style:"hidden",height:30}}>{ManualHostsCapture}</Window>)

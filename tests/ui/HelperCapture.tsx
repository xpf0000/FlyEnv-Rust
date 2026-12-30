// Geometry comparison with the original renderer. Both replace only the
// surrounding unrelated settings, the installer and its asynchronous PTY.
import { mount, signal, View, windowSize } from "nsh"
import { Window } from "nsh/desktop"
import { AutoStartService } from "../../src/modules/Setup/AutoStartService"
import { BaseScroll, SettingsLayout } from "../../src/modules/Setup/Layout"
import "../../src/modules/Setup/lang"
import { Action } from "../../src/components/UI"
import { createHelper } from "../../src/components/FlyEnvHelper/Controller"
import { HelperDialog, HelperSettings } from "../../src/components/FlyEnvHelper/Index"
import { WindowsChoice, WindowsSettings } from "../../src/components/FlyEnvHelper/Windows"
import { createWindowsPrivilege } from "../../src/components/FlyEnvHelper/WindowsController"
import { applyAppearance } from "../../src/theme"
import { locale } from "../../src/lang"
import { briefMessage, messageError, messagePending, messageSuccess, messageWarning, windowMessages } from "../../src/core/Notification"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import { label } from "../../src/components/FlyEnvHelper/lang"
import type { TerminalBatch } from "../../src/bridge"
import transcript from "../parity/original-renderer/helper-terminal.json"

function Capture() {
  const tab=signal("base")
  const os=signal("")
  const autoStart=signal(false)
  const login=signal(false)
  const grid=signal("")
  const collapsed=signal(false)
  let elevated=false
  let start=0
  let duration=2750
  const batch=(done:boolean, data=""):TerminalBatch=>({data,next:done ? 2 : 1,more:false,truncated:false,error:null,
    code:done ? 0 : null,canceled:false,finished:done,signal:null})
  const makeHelper=(name:keyof typeof transcript)=>createHelper({
    os:name, check:async()=>{throw Error("Offline")}, install:async()=>true,sync:async()=>{},
    terminal:{
      title:()=>"Capture", namespace:"settings",key:"measure",
      open:async()=>{start=Date.now();return {id:7,pid:42,resumed:false}},
      channel:{
        read:async(_id, after)=>{
          if (!after) return batch(false, transcript[name].prompt)
          return Date.now()-start>duration ? batch(true, transcript[name].beforeResult + transcript[name].result) : batch(false)
        },
        close:async()=>batch(true),write:async()=>{},
        resize:async(_id, {cols,rows})=>{ grid.set(cols+"x"+rows) },
      },
    },
    info:async()=>{},
  })
  const mac=makeHelper("macos"), linux=makeHelper("linux")
  const messages = [
    () => messagePending("helper.helperInstalling"),
    () => briefMessage("helper.flyenvHelperFixSuccess"),
    () => briefMessage("helper.helperInstallFailTips", true),
    () => messageSuccess("helper.helperInstallSuccessTips"),
    () => messageSuccess("helper.flyenvHelperFixSuccess"),
    () => messageError(label("helperInstallFailTips") + ": Error: Terminal exited with code 1", ""),
    () => messageError(label("hostsSaveFailed") + ": Error: Hosts rejected", ""),
    () => messageWarning("", label("windowsPrivilege.disableFailed") + " Service unavailable"),
    () => messageError(label("helperInstallFailTips") + ": Error: " + "Unable to complete installation.\n".repeat(45) + "Last line", ""),
  ]
  // As in the renderer harness, the button only selects the next visual state.
  const notifications = { ...mac, fix: async () => {
    windowMessages().forEach(item => item.dismiss())
    messages.shift()?.()
  }}
  const win=createWindowsPrivilege({
    snapshot:async()=>({method:null,choiceVersion:0,revision:0,elevated,recovery:null,choiceId:null}),
    save:async(method)=>({method,choiceVersion:1,revision:1,elevated,recovery:null,choiceId:null}),
    repair:async()=>true,cancel:async()=>{},disable:async()=>{},recover:async()=>true,
  })
  function select(mode:string) {
    const dark = windowSize().width === 800
    applyAppearance(dark ? "dark" : "light",dark ? "#409eff" : "#1573e6")
    locale.set(dark ? "zh-CN" : "en")
    elevated = mode==="elevated"
    if (elevated) win.apply({...win.state(),elevated})
    collapsed.set(mode==="collapsed")
    os.set(elevated || collapsed() ? "windows" : mode)
    if (mode==="confirm") void mac.need("helperUnavailable")
    if (mode==="choice") void win.showChoice({
      id:"capture", operation:"tools/ensureFlyEnvDataDirectory",
      reason:{items:[{kind:"ensureFlyEnvDataDirectory",target:"C:\\Users\\Owner\\AppData\\Local\\FlyEnv-Native-PoC"}]},
    })
  }
  return <View testID="fixture-screen" accessibilityLabel={grid()} class="flex-1 bg-background"
    style={{paddingTop:20,paddingBottom:20,paddingLeft:(windowSize().width>=960 && !collapsed() ? 280 : 45)+14,paddingRight:22}}>
    <If when={!os()}>
      <Each of={["macos","windows","linux","choice","confirm","messages","elevated","collapsed"]} key={s=>s}>
        {name=><Action id={name()} label={name()} onPress={()=>select(name())} />}
      </Each>
      {/* The AppKit test driver needs several seconds to complete a drag. */}
      <Action id="allow-drag" label="Wait for selection" onPress={()=>{ duration=8000 }} />
    </If>
    <If when={!!os()}>
      <SettingsLayout tab={tab}>
        <If when={tab()==="base"}>
          <BaseScroll>
            <AutoStartService checked={autoStart()} change={value=>autoStart.set(value)}
              login={os()==="windows" || os()==="choice" ? {checked:login(),change: value=>login.set(value)} : undefined} />
            <If when={os()==="macos" || os()==="confirm"}><HelperSettings controller={mac} /></If>
            <If when={os()==="messages"}><HelperSettings controller={notifications} /></If>
            <If when={os()==="linux"}><HelperSettings controller={linux} /></If>
            <If when={os()==="windows" || os()==="choice"}><WindowsSettings controller={win} /></If>
          </BaseScroll>
        </If>
      </SettingsLayout>
    </If>
    <If when={os()==="messages"}><MessageLayer /></If>
    <HelperDialog controller={mac} />
    <HelperDialog controller={linux} />
    <WindowsChoice controller={win} />
  </View>
}
mount(()=><Window id="main" titleBar={{style:"hidden",height:30}}>{Capture}</Window>)

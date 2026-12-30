import { mount, setColorScheme, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import { BackendError, type TerminalBatch } from "../../src/bridge"
import { createHelper } from "../../src/components/FlyEnvHelper/Controller"
import { HelperDialog, HelperSettings } from "../../src/components/FlyEnvHelper/Index"
import { locale } from "../../src/lang"

function Probe() {
  const calls = signal("")
  const mounted = signal(true)
  const mark = (text: string) => calls.update(previous => previous + text)
  let mode = ""
  let start = 0
  let closeFailed = false
  const batch = (done: boolean): TerminalBatch => ({
    data: "FlyEnv\r\n", next: 1, more: false, truncated: false, error: null,
    code: done ? (mode === "interrupt" ? 130 : mode === "exit" ? 7 : 0) : null,
    canceled: done && mode === "interrupt", finished: done, signal: null, postprocessError: done && mode === "verify" ? "Bad policy" : undefined,
  })
  const create = (os: string, prompt = false) => createHelper({
    os,
    check: async () => {
      mark("check ")
      if (mode === "healthy") return true
      throw new BackendError(mode, "check failed")
    },
    install: async () => {
      mark("install ")
      if (mode === "diagnostic") throw new BackendError("helper_signature_invalid",
        "connect ENOENT /private/var/run/flyenv-helper/helper.sock " + "x".repeat(1024) + "-tail")
      if (mode === "windows-ready") return false
      if (!["auto","prompt","windows-install","windows-setting"].includes(mode)) throw new BackendError(mode, "connect ENOENT /private/var/run/flyenv-helper/helper.sock")
      return true
    },
    sync: async () => {
      mark("sync ")
      if (mode === "unmount-complete") setTimeout(() => mounted.set(false), 100)
      if (mode === "sync") throw Error("Hosts rejected")
    },
    terminal: {
      title: () => "test", namespace:"settings",key:"helper",
      open: async ({resumeOnly}) => {
        mark(resumeOnly ? "resume " : "open ")
        if (mode === "unmount-running") setTimeout(() => mounted.set(false), 100)
        if (mode === "open-lost" && !resumeOnly) throw Error("lost open receipt")
        if (mode === "rejected") throw new BackendError("terminal","denied")
        start = Date.now()
        return {id:32,pid:42,resumed:resumeOnly}
      },
      channel: {
        read: async (_id, after) => ({
          ...batch(Date.now() - start > (mode === "long" ? 60000 : mode === "manual" ? 5000 : 750)),
          data: after ? "" : "FlyEnv\r\n",
        }),
        close: async () => {
          mark("close ")
          if (mode === "close-gone" && closeFailed) throw new BackendError("terminal","terminal.session_missing")
          if ((mode === "close-retry" || mode === "close-gone") && !closeFailed) { closeFailed = true; throw Error("lost close") }
          return batch(true)
        },
        write: async () => {}, resize: async () => {},
      },
    },
    ask: prompt ? undefined : async () => { mark("ask "); return mode !== "cancel" },
    info: async message => {
      if (mode === "diagnostic") {
        const detail = message.slice(message.lastIndexOf("\n\n") + 2)
        mark(!detail.includes("helper.sock") && !detail.includes("-tail") && detail.length === 1024 ? "trim " : "leak ")
      } else mark(message.includes("helper.sock") ? "leak " : "info ")
    },
  })
  const mac = create("macos")
  const linux = create("linux")
  const question = create("macos", true)
  const windows = create("windows")
  const useLinux = signal(false)
  const owner = () => useLinux() ? linux : mac
  function run(name: string) {
    calls.set("")
    mode = name
    if (name.startsWith("windows-")) {
      if (name === "windows-setting") void windows.repair(true)
      else void windows.need("helperUnavailable")
      return
    }
    if (name === "linux") { useLinux.set(true); return }
    if (name === "dark") { setColorScheme("dark"); locale.set("zh-CN"); return }
    if (name === "prompt") {
      void question.need("helperUnavailable")
      void question.need("helperUnavailable")
      return
    }
    if (name.startsWith("unmount-") || ["long","healthy","manual","verify","interrupt","exit","sync","close-retry","open-lost","close-gone","rejected","helper_binary_missing"].includes(name)) {
      void owner().fix()
      void owner().fix()
    } else {
      void owner().need("helperUnavailable")
      void owner().need("helperUnavailable")
    }
  }
  return <View class="flex-1 bg-background px-5">
    <If when={useLinux()} else={<HelperSettings controller={mac} />}><HelperSettings controller={linux} /></If>
    <Text class="text-foreground">{calls() + owner().phase()}</Text>
    <View class="flex-row flex-wrap gap-2">
      <Action id="unmount-running" label="detach while busy" onPress={() => run("unmount-running")} />
      <Action id="unmount-complete" label="detach on success" onPress={() => run("unmount-complete")} />
      <Each of={["long","linux","healthy","manual","verify","interrupt","exit","sync","helper_binary_missing","cancel","elevation_cancelled","helper_signature_invalid","elevation_status_timeout","fallback","auto","dark","prompt","close-retry","open-lost","close-gone","rejected","windows-install","windows-ready","windows-setting","diagnostic"]} key={v=>v}>
        {item => <Action id={item()} label={item()} onPress={() => run(item())} />}
      </Each>
    </View>
    <MessageLayer />
    <If when={mounted()}><HelperDialog controller={mac} /></If>
    <HelperDialog controller={linux} />
    <HelperDialog controller={question} />
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

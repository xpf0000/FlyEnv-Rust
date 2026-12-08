import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { TerminalSessions } from "../../src/components/Terminal/Sessions"
import type { TerminalBatch } from "../../src/components/Terminal/Provider"
import {
  HomebrewController,
  type PackageResult,
} from "../../src/components/VersionManager/brew/Controller"

function assert(condition: unknown, message: string) {
  if (!condition) throw new Error(message)
}
function deferred<T>() {
  let resolve!: (value: T) => void
  const promise = new Promise<T>((done) => {
    resolve = done
  })
  return { promise, resolve }
}
async function verify() {
  const sessions = new TerminalSessions(() => {})
  let confirm = deferred<boolean>()
  let confirmations = 0,
    starts = 0,
    busy = 0,
    refreshes = 0,
    code: number | null = null
  let refreshOK = true,
    failOpen = false
  const notices: PackageResult[] = []
  const channel = {
    read: async () =>
      ({
        code,
        finished: code !== null,
        next: 0,
        signal: null,
        data: "",
        truncated: false,
        more: false,
        error: null,
      }) satisfies TerminalBatch,
    write: async () => {},
    resize: async () => {},
    close: async () => channel.read(),
  }
  const controller = new HomebrewController({
    sessions,
    confirm: () => {
      confirmations++
      return confirm.promise
    },
    request: (action) => ({
      key: "test-" + action,
      title: () => "sample-" + action,
      channel,
      open: async ({ resumeOnly }) => {
        if (!resumeOnly) starts++
        if (failOpen) throw new Error("test transport failed")
        return { id: starts, pid: 100, resumed: resumeOnly }
      },
    }),
    refresh: [
      {
        name: "scan",
        run: async () => {
          refreshes++
          return refreshOK
        },
      },
      {
        name: "catalog",
        run: async () => {
          refreshes++
          return true
        },
      },
    ],
    complete: (result) => notices.push(result),
    busy: () => {
      busy++
    },
  })
  const first = controller.run("install")
  await controller.run("install")
  await controller.run("uninstall")
  assert(confirmations === 1 && busy === 1 && starts === 0, "confirmation and admission")
  confirm.resolve(true)
  await first
  sessions.hide()
  refreshOK = false
  code = 0
  sessions.tick()
  sessions.tick()
  await new Promise((resolve) => setTimeout(resolve, 30))
  const partial = notices[0]
  assert(
    partial?.outcome === "partial" && partial.code === 0 && partial.refreshErrors[0] === "scan",
    "preserved successful exit after refresh failure",
  )
  assert(refreshes === 2 && notices.length === 1, "once-only hidden completion")
  await controller.run("install")
  assert(sessions.current()?.resume && starts === 1 && confirmations === 1, "resume without replay")
  sessions.ended("test-install", 1)
  sessions.hide()
  code = 12
  refreshOK = true
  await controller.run("install")
  sessions.hide()
  sessions.tick()
  await new Promise((resolve) => setTimeout(resolve, 30))
  const failed = notices[1]
  assert(failed?.outcome === "failed" && failed.code === 12, "preserved failed command")
  sessions.ended("test-install", 2)
  code = 0
  await controller.run("version")
  sessions.hide()
  sessions.tick()
  await new Promise((resolve) => setTimeout(resolve, 30))
  assert(notices[2]?.outcome === "succeeded", "success path")
  failOpen = true
  await controller.run("uninstall")
  assert(notices[3]?.outcome === "openFailed", "open failure")
  confirm = deferred<boolean>()
  const pending = controller.run("uninstall")
  controller.dispose()
  sessions.dispose()
  sessions.activate()
  controller.activate()
  confirm.resolve(true)
  await pending
  assert(starts === 4 && notices.length === 4, "late confirmation cannot start after disposal")
}
function Probe() {
  const state = signal("")
  return (
    <View>
      <Action
        label="Verify package lifecycle"
        onPress={() => {
          void verify().then(
            () => state.set("Package lifecycle verified"),
            (error) => state.set(String(error)),
          )
        }}
      />
      <Text>{state()}</Text>
    </View>
  )
}
mount(() => (
  <Window id="main" title="Package operation controller">
    {Probe}
  </Window>
))

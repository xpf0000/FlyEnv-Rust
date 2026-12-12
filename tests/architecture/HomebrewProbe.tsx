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
  let canceled = false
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
        canceled,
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
    shell: sessions.shell,
    confirm: () => {
      confirmations++
      return confirm.promise
    },
    request: (action) => ({
      namespace: "test",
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
  await controller.runTask("install", {...sessions.shell, namespace: "test", key: "install-another-version"}, [])
  assert(confirmations === 1 && busy === 2 && starts === 0, "same target coalesces; a different target reports the active change")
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
  sessions.show(sessions.known()[0].target, true)
  assert(sessions.current()?.resume && starts === 1 && confirmations === 1, "resume without replay")
  sessions.hide()
  code = 12
  refreshOK = true
  await controller.run("install")
  sessions.hide()
  sessions.tick()
  await new Promise((resolve) => setTimeout(resolve, 30))
  const failed = notices[1]
  assert(failed?.outcome === "failed" && failed.code === 12, "preserved failed command")
  code = 0
  await controller.run("version")
  sessions.hide()
  sessions.tick()
  await new Promise((resolve) => setTimeout(resolve, 30))
  assert(notices[2]?.outcome === "succeeded", "success path")
  canceled = true
  const before = refreshes
  await controller.run("install")
  sessions.hide()
  sessions.tick()
  sessions.tick()
  await new Promise((resolve) => setTimeout(resolve, 30))
  const aborted = notices[3]
  assert(aborted?.outcome === "canceled" && aborted.code === 0 && refreshes === before + 2,
    "canceled zero exit keeps its code and refreshes each source exactly once")
  canceled = false
  failOpen = true
  await controller.run("uninstall")
  assert(notices[4]?.outcome === "openFailed", "open failure")
  confirm = deferred<boolean>()
  const pending = controller.run("uninstall")
  controller.dispose()
  sessions.dispose()
  sessions.activate()
  controller.activate()
  confirm.resolve(true)
  await pending
  assert(starts === 5 && notices.length === 5, "late confirmation cannot start after disposal")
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

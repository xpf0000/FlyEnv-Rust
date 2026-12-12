import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import {
  StaticController,
  type Transfer,
  type ModuleStaticItem,
} from "../../src/core/Module/ModuleStaticItem"

function deferred<T>() {
  let resolve!: (value: T) => void
  const promise = new Promise<T>((done) => {
    resolve = done
  })
  return { promise, resolve }
}
const pause = () => new Promise<void>((done) => setTimeout(done, 0))
const item = (version: string, installed = false): ModuleStaticItem => ({
  version,
  installed,
  url: "fixture",
})
const status = (version: string, state: Transfer["state"]): Transfer => ({
  version,
  state,
  bytes: 100,
  total: 100,
  percent: 100,
  speed: 0,
  warning: null,
  sha256: null,
  metadataSource: null,
  error: state === "error" ? "bad checksum" : null,
})

function source(version: string) {
  let updates: ((next: Transfer) => void)[] = []
  let start = deferred<Transfer>()
  let stop = deferred<Transfer>()
  let confirm = deferred<boolean>()
  const counts = {
    read: 0,
    scan: 0,
    fail: 0,
    unwatch: 0,
    partial: 0,
    warning: "",
    confirms: 0,
    cancel: 0,
    deleted: "",
    removedIdentity: "",
    started: "",
  }
  let empty = false
  let catalogOK = true
  const controller = new StaticController({
    catalog: async () => {
      counts.read++
      if (!catalogOK) throw Error("catalog offline")
      return empty ? [] : [item(version)]
    },
    download: (request) => {
      counts.started += request.version
      return start.promise
    },
    cancel: () => {
      counts.cancel++
      return stop.promise
    },
    confirmUninstall: () => {
      counts.confirms++
      return confirm.promise
    },
    uninstall: async (request) => {
      counts.deleted += request.version
      counts.removedIdentity = request.removalIdentity ?? ""
    },
    refreshInstalled: async () => {
      counts.scan++
      return true
    },
    partial: () => {
      counts.partial++
    },
    installedWarning: message => { counts.warning += message },
    fail: () => {
      counts.fail++
    },
    watch: (listener) => {
      updates.push(listener)
      return () => {
        counts.unwatch++
      }
    },
  })
  return {
    controller,
    counts,
    updates,
    start: () => start,
    stop: () => stop,
    confirm: () => confirm,
    nextStart: () => {
      start = deferred<Transfer>()
    },
    nextConfirm: () => {
      confirm = deferred<boolean>()
    },
    setEmpty: (value: boolean) => { empty = value },
    setCatalog: (ok: boolean) => {
      catalogOK = ok
    },
    emit: (state: Transfer["state"]) =>
      updates[updates.length - 1](status(version, state)),
  }
}
async function verify() {
  function check(ok: boolean, what: string) {
    if (!ok) throw Error(what)
  }
  const blank = source("recovered")
  blank.setEmpty(true)
  const detach = blank.controller.enter()
  await blank.controller.refresh()
  detach()
  blank.setEmpty(false)
  const returned = blank.controller.enter()
  await pause()
  check(blank.counts.read === 2 && blank.controller.catalog()[0]?.version === "recovered", "reload on empty")
  returned()
  blank.controller.dispose()
  const a = source("one"),
    b = source("two")
  const leave = a.controller.enter(),
    close = b.controller.enter()
  await Promise.all([a.controller.refresh(), b.controller.refresh()])
  check(
    a.counts.read === 1 && b.controller.catalog()[0].version === "two",
    "independent catalogs",
  )
  const first = a.controller.download(item("one"))
  await a.controller.download(item("one"))
  leave()
  a.start().resolve(status("one", "downloading"))
  await first
  check(
    a.counts.started === "one" && a.controller.active() && a.controller.transfer()?.url === "fixture",
    "hidden start; only one request",
  )
  a.emit("verifying")
  a.emit("installing")
  check(
    a.counts.scan === 0 && !b.controller.transfer(),
    "bytes complete is not publication",
  )
  const lastSubscription = a.updates[a.updates.length - 1]
  const cancel = a.controller.cancel()
  await a.controller.cancel()
  a.emit("error")
  a.stop().resolve(status("one", "downloading"))
  await cancel
  check(
    a.counts.cancel === 1 &&
      a.controller.transfer()?.state === "error" &&
      a.counts.fail === 1,
    "late cancellation must not undo a native failure",
  )
  const priorReleases = a.counts.unwatch
  a.nextStart()
  const retry = a.controller.download(item("one"))
  a.start().resolve(status("one", "downloading"))
  await retry
  a.setCatalog(false)
  const restored = a.controller.enter()
  restored()
  a.updates[a.updates.length - 1]({ ...status("one", "installed"), warning: "optional files unavailable" })
  lastSubscription(status("one", "cancelled"))
  await pause()
  check(
    a.controller.transfer()?.state === "installed" &&
      a.controller.catalog()[0].installed &&
      a.counts.warning === "optional files unavailable" &&
      a.counts.partial === 1 &&
      a.counts.scan === 1,
    "publication plus failed catalog",
  )
  check(
    a.counts.unwatch === priorReleases + 1,
    "terminal releases subscription",
  )
  a.setCatalog(true)
  await a.controller.refresh()
  const installed = item("one", true)
  const remove = a.controller.uninstall(installed)
  installed.version = "changed selection"
  await a.controller.uninstall(installed)
  a.confirm().resolve(false)
  await remove
  check(a.counts.confirms === 1 && !a.counts.deleted, "cancelled confirmation")
  a.nextConfirm()
  installed.removalIdentity = "before"
  const again = a.controller.uninstall(installed)
  installed.removalIdentity = "replaced"
  installed.version = "next selection"
  a.confirm().resolve(true)
  await again
  check(
    a.counts.deleted === "changed selection" && a.counts.removedIdentity === "before" && a.counts.scan === 2,
    "immutable target",
  )
  const reenter = a.controller.enter()
  a.emit("installed")
  check(
    a.counts.scan === 2 && b.counts.scan === 0,
    "no duplicate reconciliation on reentry",
  )
  reenter()
  close()
  a.controller.dispose()
  b.controller.dispose()
  a.emit("error")
  check(
    a.controller.transfer()?.state === "installed",
    "disposed callbacks are ignored",
  )
}
function Probe() {
  const result = signal("Ready")
  return (
    <View>
      <Button
        testID="exercise"
        onPress={() =>
          void verify()
            .then(() => result.set("Static contracts passed"))
            .catch((error) => {
              console.error(error)
              result.set(String(error))
            })
        }
      >
        <Text>Run</Text>
      </Button>
      <Text>{result()}</Text>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)

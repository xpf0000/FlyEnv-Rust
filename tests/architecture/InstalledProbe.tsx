import { signal, mount, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { InstallationsController, InstalledController } from "../../src/core/Module/ModuleInstalledItem"
import { AppModules } from "../../src/core/AppModules"
import type { Service } from "../../src/bridge"

async function checkRemovalDuringDrain() {
  const first: Service = { state: "running", bin: "/tested", pid: 22, generation: 1, error: null }
  let resolveStart!: () => void
  let finish!: (state: Service) => void
  const admitted = new Promise<void>((resolve) => { resolveStart = resolve })
  const service = new InstalledController({
    scan: async () => [{ bin: "/tested" }],
    status: async () => first,
    control: async () => first,
    restartSaved: () => {
      resolveStart()
      return new Promise<Service>((resolve) => { finish = resolve })
    },
    fail: (error) => { throw error },
  })
  const registry = new AppModules("macos", [{
    typeFlag: "tested", label: { en: "Test", zh: "测试" }, moduleType: "webServer", icon: "",
    asideIndex: 0, isService: true, inUse: service.serviceInUse, dispose: service.invalidate,
  }])
  await service.scan()
  await service.refreshStatus()
  const save = service.saveWithRestart(async (text) => ({ path: "/tested.conf", text, revision: "2" }))
  await save("changed", "1")
  await admitted
  service.service.set({ ...first, state: "stopping" })
  if (registry.remove("tested")) throw Error("Module released its restarting service")
  finish({ ...first, pid: 23, generation: 2 })
  await new Promise((resolve) => setTimeout(resolve, 1))
  if (service.service()?.generation !== 2) throw Error("New generation not observed")
  service.service.set({ ...first, state: "stopped", pid: null })
  if (!registry.remove("tested")) throw Error("Finished service still owns the module")
}

function InstalledProbe() {
  const result = signal("Waiting")
  async function exercise() {
    function assert(ok: boolean, label: string) {
      if (!ok) throw Error(label)
    }
    function fixture(bin: string) {
      let remote: Service = { state: "stopped", bin: null, generation: 0, pid: null, error: null }
      let unblock!: (value: Service) => void
      let first = true
      let failure = false
      const errors: unknown[] = []
      const module = new InstalledController({
        scan: async () => [{ bin }],
        status: () => {
          if (first) {
            first = false
            return new Promise<Service>((resolve) => {
              unblock = resolve
            })
          }
          return Promise.resolve(remote)
        },
        control: async (action, selected) => {
          if (failure) throw Error("bind failed")
          assert(selected === bin, "wrong executable")
          remote = { state: action === "stop" ? "stopped" : "running", bin, generation: 1, pid: 23, error: null }
          return remote
        },
        check: { run: async () => ({ output: "ok" }), checked: () => {} },
        fail: (e) => errors.push(e),
      })
      return {
        module,
        errors,
        stale: () => unblock({ state: "stopped", bin, generation: 0, pid: null, error: null }),
        fail: () => {
          failure = true
        },
      }
    }
    const discover = new InstallationsController({ scan: async () => [{bin: "/rt"}], fail: (e) => { throw e } })
    assert(await discover.scan() && discover.selected() === "/rt", "scan without a service")
    const service = new InstalledController({
      scan: async () => [{bin: "/rt"}],
      status: async () => ({state:"stopped", generation:0, pid:null, bin:null, error:null}),
      control: async () => ({state:"stopped", generation:0, pid:null, bin:null, error:null}),
      fail: (e) => { throw e },
    })
    await service.scan()
    assert(!(await service.serviceAction("check")), "service without a syntax checker")
    const sameVersion = [{bin:"/one/bin/tool"}, {bin:"/two/bin/tool"}]
    let reportFailed = false, controls = 0
    const retried = new InstalledController({
      scan: async () => ({items:sameVersion, issues:[], error:reportFailed ? new Error("Scan failed") : null}),
      status: async () => ({state:"stopped", generation:0, pid:null, bin:null, error:null}),
      control: async () => {controls++; return {state:"stopped", generation:0, pid:null, bin:null,error:null}},
      fail:()=>{},
    })
    await retried.scan()
    retried.selected.set(sameVersion[1].bin)
    reportFailed = true
    assert(!(await retried.scan()) && retried.selected()==="" && retried.staleInstallations().length===2,"failed rows read only")
    assert(!(await retried.serviceAction("start",sameVersion[1].bin)) && controls===0,"stale controls rejected")
    reportFailed = false
    assert(await retried.scan() && retried.selected()===sameVersion[1].bin,"restore explicit choice after retry")
    const one = fixture("/one/service")
    const two = fixture("/two/service")
    assert(one.module.scan() === one.module.scan(), "duplicate scan")
    await Promise.all([one.module.scan(), two.module.scan()])
    const pending = one.module.refreshStatus()
    const start = one.module.serviceAction("start")
    assert(!(await one.module.serviceAction("stop")), "concurrent command")
    assert(await start, "start failed")
    one.stale()
    await pending
    assert(one.module.running() && !two.module.running(), "stale status or module state leak")
    one.fail()
    assert(!(await one.module.serviceAction("restart")), "execution failed")
    assert(
      one.errors.length === 1 && !one.module.serviceBusy() && !two.module.serviceBusy(),
      "failure cleanup",
    )
    assert(two.module.selected() === "/two/service", "independent selection")
    await checkRemovalDuringDrain()
    result.set("Installed contracts passed")
  }
  return (
    <View>
      <Button
        testID="exercise"
        onPress={() => void exercise().catch((error) => result.set(String(error)))}
      >
        <Text>Run</Text>
      </Button>
      <Text>{result()}</Text>
    </View>
  )
}
mount(() => <Window id="main">{InstalledProbe}</Window>)

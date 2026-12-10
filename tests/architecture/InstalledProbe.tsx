import { signal, mount, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { InstallationsController, InstalledController } from "../../src/core/Module/ModuleInstalledItem"
import type { Service } from "../../src/bridge"

function InstalledProbe() {
  const result = signal("Waiting")
  async function exercise() {
    function assert(ok: boolean, label: string) {
      if (!ok) throw Error(label)
    }
    function fixture(bin: string) {
      let remote: Service = { state: "stopped", bin: null, pid: null, error: null }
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
          remote = { state: action === "stop" ? "stopped" : "running", bin, pid: 23, error: null }
          return remote
        },
        check: { run: async () => ({ output: "ok" }), checked: () => {} },
        fail: (e) => errors.push(e),
      })
      return {
        module,
        errors,
        stale: () => unblock({ state: "stopped", bin, pid: null, error: null }),
        fail: () => {
          failure = true
        },
      }
    }
    const discover = new InstallationsController({ scan: async () => [{bin: "/rt"}], fail: (e) => { throw e } })
    assert(await discover.scan() && discover.selected() === "/rt", "scan without a service")
    const service = new InstalledController({
      scan: async () => [{bin: "/rt"}],
      status: async () => ({state:"stopped", pid:null, bin:null, error:null}),
      control: async () => ({state:"stopped", pid:null, bin:null, error:null}),
      fail: (e) => { throw e },
    })
    await service.scan()
    assert(!(await service.serviceAction("check")), "service without a syntax checker")
    const sameVersion = [{bin:"/one/bin/tool"}, {bin:"/two/bin/tool"}]
    let reportFailed = false, controls = 0
    const retried = new InstalledController({
      scan: async () => ({items:sameVersion, issues:[], error:reportFailed ? new Error("Scan failed") : null}),
      status: async () => ({state:"stopped", pid:null, bin:null, error:null}),
      control: async () => {controls++; return {state:"stopped", pid:null, bin:null,error:null}},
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

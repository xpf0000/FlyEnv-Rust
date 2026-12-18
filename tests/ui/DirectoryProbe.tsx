import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action, Header, panel } from "../../src/components/UI"
import { Directories, DirectoryButton } from "../../src/components/ServiceManager/Directories"
import { checkScanDirectories } from "../../src/core/Module/VersionPreferences"
import "../../src/components/ServiceManager/Index"
import { locale } from "../../src/lang"

// Match custom-path-captures.cjs. Only the provider is simulated.
const a = "/Volumes/Dev Tools/已安装"
const b = "/Users/fixture/Runtime"
const c = "/Users/fixture/New SDK"
const long = "/Volumes/Build Tools/开发环境/" + "SDK and Packages/".repeat(6)
const scenarios = ["nginx", "composer", "unchanged", "read", "write", "partial", "unmount", "unmount-failure", "reopen", "reverted", "external-change"] as const
type Scenario = typeof scenarios[number]

function DirectoryCase(p: { scenario: Scenario }) {
  const mode = p.scenario
  const compact = mode === "composer"
  const visual = compact || mode === "nginx"
  locale.set(compact ? "zh-CN" : "en")
  const choices = mode === "nginx" ? [a, b, a, c, long + mode]
    : compact ? [a, c, long + mode]
    : mode === "unchanged" ? [null, "", a] : [b, c]
  const opened = signal(false)
  const saved = signal<string[]>(mode === "nginx" ? [] : compact ? [a, b] : [a])
  const scans = signal<string[][]>([])
  const writes = signal<string[][]>([])
  const reads = signal(0)
  const picks = signal(0)
  const pause = () => new Promise<void>(resolve => setTimeout(resolve, 1500))
  const finishing = signal(false)
  let release: () => void
  let ready = false
  const provider = {
    get: () => ready ? saved() : [],
    load: async () => {
      reads.update(n => n + 1)
      if (mode === "read" && reads() === 1) {
        await pause()
        throw Error("preferences unavailable")
      }
      ready = true
    },
    choose: async () => {
      picks.update(n => n + 1)
      if (mode === "external-change" && picks() === 1) {
        saved.update(current => [...current, "/Volumes/Imported Versions"])
      }
      return choices.shift() ?? null
    },
    save: async (next: string[], baseline?: readonly string[]) => {
      checkScanDirectories(saved(), baseline)
      writes.update(rows => [...rows, [...next]])
      if (mode === "write" && writes().length === 1) {
        await pause()
        throw Error("save denied")
      }
      if (mode === "partial" && writes().length === 2) throw Error("save denied")
      if (mode === "reopen" && writes().length === 1) {
        opened.set(false)
        await pause()
      }
      if (mode.startsWith("unmount") && writes().length === 2) {
        // The host can remove the page even when dialog dismissal is locked.
        opened.set(false)
        finishing.set(true)
        await new Promise<void>(resolve => { release = resolve })
        finishing.set(false)
        if (mode === "unmount-failure") throw Error("write failed after close")
      }
      saved.set([...next])
    },
    refresh: async () => {
      scans.update(rows => [...rows, [...saved()]])
      return mode !== "partial"
    },
  }
  return (
    <View class="flex-1 bg-background pt-[78px] pr-[22px] pb-5" style={{ paddingLeft: compact ? 59 : 294 }}>
      <View class={panel}>
        <Header>
          <View class="flex-row items-center">
            <Text class="text-sm text-foreground">{compact ? "Composer" : "Nginx"}</Text>
            <DirectoryButton compact={compact} open={() => opened.set(true)} />
          </View>
        </Header>
        <If when={!visual}>
          <If when={finishing()}>
            <Action id="settle" label="Settle write" onPress={() => release()} />
          </If>
          <Text>{"reads " + reads() + " picks " + picks()}</Text>
          <Text>{"writes " + JSON.stringify(writes())}</Text>
          <Text>{"saved " + JSON.stringify(saved())}</Text>
          <Text>{"scans " + JSON.stringify(scans())}</Text>
        </If>
      </View>
      <If when={opened()}>
        <Directories provider={provider} close={() => opened.set(false)} />
      </If>
    </View>
  )
}

function Probe() {
  const scenario = signal<Scenario | null>(null)
  return (
    <If when={!!scenario()} else={
      <View class="flex-1">
        <Each of={scenarios}>
          {id => <Action id={id()} label={id()} onPress={() => scenario.set(id())} />}
        </Each>
      </View>
    }>
      <DirectoryCase scenario={scenario()!} />
    </If>
  )
}

mount(() => <Window id="main">{Probe}</Window>)

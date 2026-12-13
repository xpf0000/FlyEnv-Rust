import { cleanup, mount, signal, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { createNodeModule } from "../../src/modules/Nodejs/Module"
import { TerminalSessions } from "../../src/components/Terminal/Sessions"
import ModulePage from "../../src/components/ModulePage/Index"
import type { TerminalBatch } from "../../src/components/Terminal/Provider"
import { languageCreation, type LanguageProvider } from "../../src/components/ProjectCreation/Language"
import { projectCreation } from "../../src/modules/PHP/Create/Page"
import { applyAppearance } from "../../src/theme"
import { locale, t } from "../../src/lang"
import nodeCatalog from "../../contracts/node-templates.json"
import pythonCatalog from "../../contracts/python-templates.json"
import goCatalog from "../../contracts/golang-templates.json"

const modules = ["node", "python", "golang"] as const
type Language = typeof modules[number]
type Request = Parameters<LanguageProvider["open"]>[0]
const base = "/private/tmp/flyenv-language/"
const dir = base + "New Site"
const output = "Creating project in " + dir + "\r\n"
const done = "Done\r\n"

function Probe() {
  const shown = signal(false)
  const current = signal<Language>("node")
  const selected = signal("projects")
  const picker = signal(false)
  const trace = signal({
    scans: [] as Language[], visits: [] as string[], launches: [] as (Request & { module: Language })[],
    closed: [] as number[], stops: [] as number[], entered: [] as number[], resized: [] as number[],
    opened: [] as string[], handoffs: 0,
  })

  // Same rows and PTY output as language-create-adapters.mjs. Only Enter from
  // the mounted terminal completes a job. Ctrl+C instead drains as cancelled.
  const batch = (id: number, after: number): TerminalBatch => {
    const canceled = trace().stops.includes(id)
    const finished = canceled || trace().entered.includes(id)
    const text = output + (finished && !canceled ? done : "")
    return {
      data: text.slice(after), next: text.length, more: false, truncated: false, error: null, signal: null,
      finished, canceled, code: finished ? (canceled ? 130 : 0) : null,
    }
  }
  const provider = (module: Language, binary: string, versions: string[]): LanguageProvider => {
    const installed = versions.map((version, i) => {
      const installDir = base + module + "-" + version
      return { version, bin: installDir + "/bin/" + binary, installDir, enable: i === 0,
        source: "fixture", aliases: [], inPath: false }
    })
    return {
      async choose() { return dir },
      async installed() {
        trace.update(s => ({ ...s, scans: [...s.scans, module] }))
        // After the uv run, emulate a runtime removed between visits.
        return module === "python" && trace().launches.length === 7 ? [] : installed
      },
      visit(url) { trace.update(s => ({ ...s, visits: [...s.visits, url] })) },
      async reveal(path) {
        trace.update(s => ({ ...s, opened: [...s.opened, path] }))
        return true
      },
      async open(args) {
        trace.update(s => ({ ...s, launches: [...s.launches, { ...args, module }] }))
        return { id: trace().launches.length, resumed: false, pid: null }
      },
      channel: {
        async read(id, after) { return batch(id, after) },
        async write(id, data) {
          if (data === "\x03") trace.update(s => ({ ...s, stops: [...s.stops, id] }))
          if (data === "\r" || data === "\n") trace.update(s => ({ ...s, entered: [...s.entered, id] }))
        },
        async resize(id, size) {
          if (size.cols > 0 && size.rows > 0 && !trace().resized.includes(id))
            trace.update(s => ({ ...s, resized: [...s.resized, id] }))
        },
        async close(id) {
          trace.update(s => ({ ...s, closed: [...s.closed, id] }))
          return batch(id, output.length + done.length)
        },
      },
    }
  }
  const node = languageCreation("node", nodeCatalog, provider("node", "node", ["24.14.0", "22.14.0"]))
  const python = languageCreation("python", pythonCatalog, provider("python", "python3", ["3.13.3", "3.12.9"]))
  const golang = languageCreation("golang", goCatalog, provider("golang", "go", ["1.24.1", "1.23.5"]))
  const creators = { node, python, golang }
  // Only mount the gallery below. Leave this production definition lazy,
  // exactly as it is when Site runs a template before a visit to Node.
  const definition = createNodeModule(new TerminalSessions(() => {}), () => {}, node)
  const host = projectCreation(async () => {
    trace.update(s => ({ ...s, handoffs: s.handoffs + 1 }))
    return true
  }, () => <></>, undefined, undefined, [node, python, golang])
  const Picker = host.sitePicker
  cleanup(() => {
    host.dispose()
    definition.dispose?.()
    python.dispose()
    golang.dispose()
  })

  // Retain the original neighbours and blank navigation gutter, just as the
  // isolated Electron renderer does. Only the New Project pages are exercised.
  const tabs = (key: Language) => {
    const prefix = { node: "Node", python: "Python", golang: "Go" }[key]
    const tab = (id: string, title: () => string) => ({ id, title, page: () => <View /> })
    return [
      tab("projects", () => prefix + (locale() === "en" ? " Projects" : "项目")),
      tab("service", () => t("service")),
      tab("versions", () => t("versions")),
      ...(key === "node" ? [tab("npmrc", () => ".npmrc")] : []),
      creators[key].tab,
      ...(key === "golang" ? [tab("gvm", () => "GVM")] : []),
    ]
  }
  const show = (dark: boolean) => {
    applyAppearance(dark ? "dark" : "light", "blue", undefined, "vs-dark")
    locale.set(dark ? "zh-CN" : "en")
    shown.set(true)
  }
  return <View class="flex-1 bg-background">
    <If when={!shown()}>
      <Action id="en" label="English" onPress={() => show(false)} />
      <Action id="zh" label="中文" onPress={() => show(true)} />
    </If>
    <If when={shown()}>
      <View class="flex-1 pr-[22px] pb-5 pt-5 gap-5" style={{ paddingLeft: locale() === "en" ? 294 : 59 }}>
        <Each of={[current()]} key={key => key}>
          {key => <ModulePage id={key() + "-tabs"} tabs={tabs(key())} selected={selected()} onChange={selected.set} />}
        </Each>
      </View>
      <View class="absolute left-1 top-1 gap-1">
        <Each of={modules} key={key => key}>
          {key => <Button testID={"probe-" + key()} class="size-6" accessibilityLabel={key()}
            onPress={() => { selected.set("projects"); current.set(key()) }} />}
        </Each>
        <Button testID="probe-host" class="size-6" accessibilityLabel={JSON.stringify({...trace(), nodeBusy: definition.inUse?.()})}
          onPress={() => { picker.set(true); host.fromSite() }} />
      </View>
      <If when={picker()}><Picker /></If>
    </If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

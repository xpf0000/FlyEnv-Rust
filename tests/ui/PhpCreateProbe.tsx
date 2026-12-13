import { cleanup, effect, mount, signal, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import ModulePage from "../../src/components/ModulePage/Index"
import type { TerminalBatch } from "../../src/components/Terminal/Provider"
import { applyAppearance } from "../../src/theme"
import { locale, t } from "../../src/lang"
import { Creation, type CreationProvider } from "../../src/modules/PHP/Create/Controller"
import { projectCreation } from "../../src/modules/PHP/Create/Page"
import type { CreationRequest } from "../../src/modules/PHP/Wire"
import "../../src/modules/PHP/Module"

// Same candidates, directory, transcript and conflict as php-create-adapters.mjs.
// No native directory picker, Composer process, browser or site write.
const base = "/private/tmp/flyenv-php/"
const php = ["8.4.23", "8.3.32", "8.2.0"].map((version, i) => {
  const installDir = base + "php-" + version
  return {
    version, installDir, bin: installDir + "/sbin/php-fpm", enable: i !== 2,
    phpBin: i === 0 ? installDir + "/bin/php84" : undefined,
    inPath: false, aliases: [], source: "fixture",
  }
})
const composer = ["2.8.7", "2.7.9"].map(version => {
  const installDir = base + "composer-" + version
  return { version, installDir, bin: installDir + "/composer.phar", inPath: false, aliases: [], source: "fixture" }
})
const output = "Loading composer repositories with package information\r\n"

function Probe() {
  const shown = signal(false)
  const selected = signal("projects")
  const picker = signal(false)
  const trace = signal({
    retries: [] as CreationRequest[], scans: [] as string[], launches: [] as CreationRequest[], closed: [] as number[], stops: [] as number[],
    visits: [] as string[], hosts: [] as { root: string; nginxRewrite: string }[],
  })
  let hidden = false, reattached = false
  const batch = (id: number, after: number): TerminalBatch => {
    // Hold the first result until the dialog is reattached. The third
    // command only drains in response to the real cancel handler's Ctrl+C.
    const canceled = trace().stops.includes(id)
    const finished = !!after && (id === 1 ? reattached : id !== 3 || canceled)
    return {
      data: after ? "" : output, next: output.length, more: false, truncated: false, error: null, signal: null,
      finished, canceled, code: finished ? (canceled ? 130 : 0) : null,
      postprocessError: finished && id === 1 ? "Project entry already exists: .env" : undefined,
    }
  }
  const provider: CreationProvider = {
    async choose() { return base + "New Site" },
    async installed(module) {
      trace.update(s => ({ ...s, scans: [...s.scans, module] }))
      return module === "php" ? php : composer
    },
    async retry(request) {
      trace.update(s => ({ ...s, retries: [...s.retries, request] }))
      return true
    },
    async open(request) {
      trace.update(s => ({ ...s, launches: [...s.launches, request] }))
      return { id: trace().launches.length, resumed: false, pid: null }
    },
    channel: {
      async read(id, after) { return batch(id, after) },
      async write(id, data) {
        if (data === "\x03") trace.update(s => ({ ...s, stops: [...s.stops, id] }))
      },
      async resize() {},
      async close(id) {
        trace.update(s => ({ ...s, closed: [...s.closed, id] }))
        return batch(id, output.length)
      },
    },
  }
  const state = new Creation(provider)
  effect(() => {
    if (state.phase() !== "running" || trace().launches.length !== 1) return
    if (!state.visible()) hidden = true
    else if (hidden) reattached = true
  })
  const creation = projectCreation(async site => {
    trace.update(s => ({ ...s, hosts: [...s.hosts, site] }))
    return true
  }, () => <></>, state, url => trace.update(s => ({ ...s, visits: [...s.visits, url] })))
  cleanup(creation.dispose)
  const Picker = creation.sitePicker
  const tabs = [
    { id: "projects", title: () => t("php.projects"), page: () => <View /> },
    { id: "service", title: () => t("service"), page: () => <View /> },
    { id: "versions", title: () => t("versions"), page: () => <View /> },
    { id: "composer", title: () => "Composer", page: () => <View /> },
    creation.tab,
  ]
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
        <ModulePage id="php-tabs" tabs={tabs} selected={selected()} onChange={selected.set} />
      </View>
      {/* Keep the same empty sidebar and PHP backdrop as the renderer fixture. */}
      <Button testID="probe-host" class="absolute left-1 top-1 size-6"
        accessibilityLabel={JSON.stringify(trace())} onPress={() => { picker.set(true); creation.fromSite() }} />
      <If when={picker()}><Picker /></If>
    </If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

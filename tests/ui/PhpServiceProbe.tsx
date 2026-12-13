import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { commands } from "../../src/components/ServiceManager/Commands"
import ServiceManager from "../../src/components/ServiceManager/Index"
import type { ServiceManagerProvider } from "../../src/components/ServiceManager/Provider"
import { Action } from "../../src/components/UI"
import { locale } from "../../src/lang"

// Same two paths and running state as php-service-adapters.mjs.
// Only record actions. Never write profiles or run a service in this component probe.
const rows = ["8.4.23", "8.3.32"].map((version, index) => {
  const installDir = "/private/tmp/flyenv-php/php-" + version
  return {
    version, installDir, source: "fixture", bin: installDir + "/sbin/php-fpm",
    aliases: index ? [] : ["php84"], inEnvironment: index === 1,
  }
})
const invalid = "/private/tmp/invalid"

function Table(p: { fpm: boolean; dark: boolean }) {
  const fpm = p.fpm
  const text = (en: string, zh: string) => p.dark ? zh : en
  const last = signal("")
  const showIssue = signal(false)
  const busy = signal("")
  const running = signal([rows[1].bin])
  const actions = [
    ["ini", "config", text("Edit php.ini", "编辑 php.ini")],
    ["disable", "config", text("Disable Functions", "禁用函数")],
    ["error", "log", text("Error Log", "错误日志")],
    ...(fpm ? [
      ["conf", "config", "php-fpm.conf"],
      ["fpm-log", "log", text("FPM Log", "FPM日志")],
      ["slow", "log", text("Slow Log", "慢日志")],
    ] : []),
    ["extensions", "extend", text("Extensions", "扩展")],
  ]
  const provider: ServiceManagerProvider = {
    name: fpm ? "PHP-FPM" : "PHP", moduleId: "php",
    installations: () => rows, selected: () => rows[0].bin,
    issues: () => showIssue() ? [{
      source: "Custom", bin: invalid + "/sbin/php-fpm", installDir: invalid,
      error: { code: "version", message: "php-fpm: missing library" },
    }] : [],
    environment: true, aliases: true, keepColumns: true, versionLabelOnly: true,
    selectVersion: () => {}, fetching: () => false, scan: async () => {},
    openInstallation: async bin => last.set("open " + bin),
    directories: {
      get: () => [], save: async () => {}, refresh: async () => {}, choose: async () => null,
    },
    notes: fpm ? undefined : { get: bin => bin === rows[0].bin ? "CLI" : "", save: async () => {} },
    rowActions: item => actions.map(([id, icon, label]) => ({
      id, icon, label, run: () => last.set(id + " " + item.bin),
    })),
    service: fpm ? {
      rowControlsOnly: true,
      status: () => ({ state: "running", bin: rows[1].bin, pid: 42, error: null }),
      rowStatus: bin => {
        const active = running().includes(bin)
        return { state: active ? "running" : "stopped", bin, pid: active ? 42 : null, error: null }
      },
      busy: bin => busy() === bin,
      run: async (action, bin) => {
        last.set(action + " " + bin)
        if (action === "start") busy.set(bin)
        if (action === "stop") running.update(items => items.filter(item => item !== bin))
      },
    } : undefined,
  }
  return (
    <View class="flex-1 bg-background pr-[22px] pb-5" style={{ paddingLeft: p.dark ? 59 : 294 }}>
      <View class="h-[79px] flex-row items-center gap-2">
        <Action id="ready" label="Ready" onPress={() => {
          if (busy()) running.update(items => [...items, busy()])
          busy.set("")
        }} />
        <Action id="invalid" label="Invalid path" onPress={() => showIssue.set(true)} />
        <Text>{last()}</Text>
      </View>
      <ServiceManager provider={provider} />
    </View>
  )
}

function Probe() {
  const mode = signal("")
  const choose = async (name: string) => {
    locale.set(name.endsWith("dark") ? "zh-CN" : "en")
    commands.state.set({
      revision: "fixture", managed: [rows[0].bin], aliases: [], completed: [],
      failures: [], isolated: true, refreshError: null,
    })
    await commands.change("", async previous => previous)
    mode.set(name)
  }
  return <If when={!!mode()} else={
    <View class="flex-1">
      <Each of={["cli", "fpm", "cli-dark", "fpm-dark"]}>
        {name => <Action id={name()} label={name()} onPress={() => void choose(name())} />}
      </Each>
    </View>
  }>
    <Table fpm={mode().startsWith("fpm")} dark={mode().endsWith("dark")} />
  </If>
}

mount(() => <Window id="main">{Probe}</Window>)

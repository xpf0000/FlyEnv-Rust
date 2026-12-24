import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { applyAppearance } from "../../src/theme"
import { locale, t } from "../../src/lang"
import { projectWorkspace } from "../../src/components/LanguageProjects/Module"
import { newProject } from "../../src/components/LanguageProjects/ProjectStore"
import type { Operations } from "../../src/components/LanguageProjects/Wire"
import { ModuleClient } from "../../src/bridge/ModuleClient"
import type { Installation } from "../../src/bridge"
import { projectRuntimes } from "../../src/modules/PHP/ProjectRuntimes"
import ModulePage from "../../src/components/ModulePage/Index"
import "../../src/modules/PHP/Module"

// The same two projects and three candidates as php-projects-adapters.mjs.
const base = "/private/tmp/flyenv-php/"
const cli = projectRuntimes(["8.4.23", "8.3.32", "8.2.0"].map((version, i) => {
  const installDir = base + "php-" + version
  return { version, installDir, enable: i !== 2, bin: installDir + "/sbin/php-fpm",
    phpBin: i === 0 ? installDir + "/bin/php84" : undefined, inPath: false, aliases: [], source: "fixture" }
}))
const items = cli.map(({ version, installDir, bin }, i) => ({
  ...newProject(), id: "php-" + i, path: base + (i ? "worker" : "site"), isService: !i,
  comment: i ? "CLI worker" : "PHP site", binVersion: version, binPath: installDir, binBin: bin,
  runCommand: i ? "" : "php -S 127.0.0.1:8080", projectPort: i ? 3000 : 8080, additionalProjectPorts: i ? [] : [8081],
}))
const elevated = { ...items[0], isSudo: true }

class Sample extends ModuleClient<Installation, Operations> {
  private started = false
  readonly terminalDispatched = signal(false)
  override async specific<K extends keyof Operations>(name: K, args: Operations[K]["args"]): Promise<Operations[K]["result"]> {
    if (name === "projects") return { revision: "fixture", items: [elevated, items[1]], portInputs: [] }
    if (name === "projectTerminal" && "id" in args && args.id === elevated.id && "revision" in args && args.revision === "fixture") {
      this.terminalDispatched.set(true)
      return true
    }
    const item = items[0]
    if (name === "groupProjects") return [{ id: item.id, label: item.comment, path: item.path, port: item.projectPort }]
    if (name === "projectStart" || name === "projectStop") this.started = name === "projectStart"
    const state = { id: item.id, generation: 1, state: this.started ? "running" as const : "stopped" as const,
      pid: this.started ? 5001 : null, error: null }
    if (name === "projectStatuses") return this.started ? [state] : []
    if (name === "projectStart" || name === "projectStop") return state
    throw Error(name)
  }
}

function Probe() {
  const shown = signal(false)
  const title = () => t("php.projects")
  const client = new Sample("php")
  const controller = projectWorkspace("php", () => true, {
    title, runtimeLabel: () => t("php.runtime"), openLicense: () => {},
    interactiveSudo: true,
  }, { installations: () => cli, scan: async () => true, scanError: () => "" }, client)
  const tabs = [
    { id: "projects", title, page: controller.page },
    { id: "service", title: () => t("service"), page: () => <View /> },
    { id: "versions", title: () => t("versions"), page: () => <View /> },
    { id: "composer", title: () => "Composer", page: () => <View /> },
  ]
  const show = async (dark: boolean) => {
    applyAppearance(dark ? "dark" : "light", "blue", undefined, "vs-dark")
    locale.set(dark ? "zh-CN" : "en")
    const [entry] = await controller.startupTargets()
    await entry.run("start", false)
    if (!controller.service.running()) throw Error("Cold startup did not update the sidebar")
    await entry.run("stop", false)
    if (controller.service.running()) throw Error("Stop did not clear the sidebar")
    if (await controller.initialize()) shown.set(true)
  }
  return <View class="flex-1 bg-background">
    <If when={!shown()}>
      <Action id="en" label="English" onPress={() => void show(false)} />
      <Action id="zh" label="中文" onPress={() => void show(true)} />
    </If>
    <If when={client.terminalDispatched()}><Text testID="php-terminal-dispatched">Terminal dispatch recorded</Text></If>
    <If when={shown()}>
      <View class="flex-1 pr-[22px] pb-5 pt-5 gap-5" style={{ paddingLeft: locale() === "en" ? 294 : 59 }}>
        <ModulePage id="php-tabs" tabs={tabs} selected="projects" onChange={() => {}} />
      </View>
    </If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

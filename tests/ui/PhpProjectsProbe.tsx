import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { applyAppearance } from "../../src/theme"
import { locale, t } from "../../src/lang"
import { notice, notices } from "../../src/core/Notification"
import { AppModules } from "../../src/core/AppModules"
import { GroupModel } from "../../src/modules/StartupGroup/Model"
import { createGroupPower } from "../../src/modules/StartupGroup/Power"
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
  readonly started = new Set<string>()
  readonly calls: string[] = []
  readonly terminalDispatched = signal(false)
  rows = [elevated, items[1]]
  rejectTerminal = false
  override async specific<K extends keyof Operations>(name: K, args: Operations[K]["args"]): Promise<Operations[K]["result"]> {
    if (name === "projects") return { revision: "fixture", items: this.rows, portInputs: [] }
    if (name === "projectTerminal" && "id" in args && args.id === elevated.id && "revision" in args && args.revision === "fixture") {
      this.calls.push(name + ":" + args.id)
      if (this.rejectTerminal) throw Error("Terminal declined")
      this.terminalDispatched.set(true)
      return true
    }
    if (name === "groupProjects" && "includeTerminalRevision" in args) return this.rows.filter(row => row.isService).map(row => ({
      id: row.id, label: row.comment, path: row.path, port: row.projectPort,
      terminalRevision: row.isSudo && args.includeTerminalRevision ? "fixture" : undefined,
    }))
    const state = (id: string) => ({ id, generation: 1, state: this.started.has(id) ? "running" as const : "stopped" as const,
      pid: this.started.has(id) ? 5001 : null, error: null })
    if (name === "projectStatuses") return Array.from(this.started, state)
    if ((name === "projectStart" || name === "projectStop") && "id" in args) {
      this.calls.push(name + ":" + args.id)
      if (name === "projectStop") this.started.delete(args.id)
      else if (this.rows.find(row => row.id === args.id)?.isSudo) throw Error("sudo requires Terminal")
      else this.started.add(args.id)
      return state(args.id)
    }
    throw Error(name)
  }
}

function Probe() {
  const shown = signal(false)
  const groupProof = signal("")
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
    client.rows = items
    const [entry] = await controller.startupTargets()
    await entry.run("start", false)
    if (!controller.service.running()) throw Error("Cold startup did not update the sidebar")
    await entry.run("stop", false)
    if (controller.service.running()) throw Error("Stop did not clear the sidebar")
    client.rows = [elevated, items[1]]
    if (await controller.initialize()) shown.set(true)
  }
  const verifyGroups = async (reverse: boolean) => {
    try {
      const duplicate = { ...items[0], id: "duplicate" }
      const ordinary = { ...duplicate, id: "ordinary", projectPort: 8082 }
      client.rows = reverse ? [duplicate, elevated, ordinary] : [elevated, duplicate, ordinary]
      if (!await controller.initialize()) throw Error("Projects did not load")
      const expectCalls = (...expected: string[]) => {
        if (client.calls.splice(0).join() !== expected.join()) throw Error("Unexpected project calls")
      }
      const expectFailure = async (run: () => Promise<unknown>, expected: string) => {
        const result = await run().catch(error => error.message)
        if (result !== expected) throw Error("Unexpected project feedback")
      }
      const dispatched = t("languageProjects.dispatched")
      const php = {
        ...controller, typeFlag: "php", moduleType: "language", label: { en: "PHP", zh: "PHP" },
        icon: "", asideIndex: 5, isService: true, asideSwitch: true,
      }
      const modules = new AppModules("macos", [php])
      const members = [elevated, ordinary].map(row => ({
        id: row.id, type: "language-project" as const, module: "php", projectPath: row.path, projectId: row.id,
      }))
      const group = { id: "manual", name: "Manual", items: members, continueOnFailure: false, createdAt: 0, updatedAt: 0 }
      const read = async () => ({ revision: "groups", groups: [group] })
      const model = new GroupModel({ read, save: read, remove: read, setDefault: read, reorder: read }, () => [php])
      const errors: string[] = []
      const power = createGroupPower(model, () => modules, error => errors.push(error))
      modules.applyVisibility({ "startup-group": false })
      const started = await power.toggle()
      if (reverse) {
        if (!started || errors.length) throw Error("Earlier ordinary row should start without a Terminal dispatch")
        expectCalls("projectStart:duplicate", "projectStart:ordinary")
      } else {
        if (started || errors.length !== 1 || !errors[0].includes(dispatched)) throw Error("Global group feedback missing")
        expectCalls("projectTerminal:php-0", "projectStart:ordinary")
      }
      if (!controller.service.running()) throw Error("Ordinary member did not own the switch")
      await controller.groupControl("stop", true)
      if (reverse) {
        expectCalls("projectStop:duplicate", "projectStop:ordinary")
        groupProof.set("PHP reverse order verified")
        return
      }
      expectCalls("projectStop:ordinary")
      const [sudo] = await controller.startupTargets()
      await expectFailure(() => sudo.run("start", false), "sudo requires Terminal")
      expectCalls("projectStart:php-0")
      await expectFailure(() => sudo.run("start", true), dispatched)
      expectCalls("projectTerminal:php-0")
      if (sudo.state() !== "stopped") throw Error("Terminal must not register a managed PID")
      await model.load()
      await model.run(group.id, "start")
      if (model.results().map(row => row.outcome).join() !== "failed,not-run" || model.results()[0].error !== dispatched)
        throw Error("Named group did not stop on the Terminal result")
      expectCalls("projectTerminal:php-0")
      group.continueOnFailure = true
      await model.run(group.id, "start")
      if (model.results().map(row => row.outcome).join() !== "failed,started")
        throw Error("Named group did not continue after the Terminal result")
      expectCalls("projectTerminal:php-0", "projectStart:ordinary")
      await model.run(group.id, "stop")
      expectCalls("projectStop:ordinary")
      client.rejectTerminal = true
      await expectFailure(() => controller.groupControl("start", true), "Terminal declined")
      expectCalls("projectTerminal:php-0", "projectStart:ordinary")
      await controller.groupControl("stop", true)
      expectCalls("projectStop:ordinary")
      notices.set([])
      controller.service.toggle()
      const until = Date.now() + 3000
      while (Date.now() < until && notice()?.detail !== "Terminal declined")
        await new Promise(resolve => setTimeout(resolve, 10))
      if (notice()?.detail !== "Terminal declined" || notices().some(item => item.key === "success"))
        throw Error("Module switch did not report the first failure")
      expectCalls("projectTerminal:php-0", "projectStart:ordinary")
      controller.service.toggle()
      expectCalls("projectStop:ordinary")
      groupProof.set("PHP group dispatch verified")
    } catch (error) {
      groupProof.set(String(error))
    }
  }
  return <View class="flex-1 bg-background">
    <If when={!shown()}>
      <Action id="en" label="English" onPress={() => void show(false)} />
      <Action id="zh" label="中文" onPress={() => void show(true)} />
      <Action id="verify-groups" label="Verify groups" onPress={() => void verifyGroups(false)} />
      <Action id="verify-reverse-order" label="Verify reverse order" onPress={() => void verifyGroups(true)} />
    </If>
    <If when={!!groupProof()}><Text>{groupProof()}</Text></If>
    <If when={client.terminalDispatched()}><Text testID="php-terminal-dispatched">Terminal dispatch recorded</Text></If>
    <If when={shown()}>
      <View class="flex-1 pr-[22px] pb-5 pt-5 gap-5" style={{ paddingLeft: locale() === "en" ? 294 : 59 }}>
        <ModulePage id="php-tabs" tabs={tabs} selected="projects" onChange={() => {}} />
      </View>
    </If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

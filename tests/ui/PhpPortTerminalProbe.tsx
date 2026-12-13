import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { TerminalSessions } from "../../src/components/Terminal/Sessions"
import { CatalogOperations } from "../../src/components/VersionManager/CatalogOperations"
import { PackageSources } from "../../src/components/VersionManager/PackageSources"
import { applyAppearance } from "../../src/theme"
import { locale } from "../../src/lang"
import { ExtensionLists } from "../../src/modules/PHP/ExtensionLists"
import { ExtensionsView } from "../../src/modules/PHP/ExtensionsView"
import { ExtensionSourceView } from "../../src/modules/PHP/ExtensionSourceView"

const bin = "/fixture/sbin/php-fpm84"
const port = "/fixture/bin/port"

function Probe() {
  const shown = signal(false)
  const calls = signal("")
  const installed = new Set(["redis.so", "xdebug.so"])
  const files = () => ({ path: "/fixture/extensions", files: [...installed], revision: "test" })
  const lists = new ExtensionLists(async () => ["core", "zlib"], async () => files(),
    async () => ({
      source: "port", managerPath: port, elevated: false, missingTap: "", outputDir: "/fixture/php/xdebug",
      rows: ["apcu", "imagick", "redis", "xdebug", "yaml"].map(name => ({
        name, soname: name + ".so", zend: name === "xdebug", libName: "php84-" + name,
      })),
    }))
  const state = lists.row(bin)
  const catalogs = new PackageSources("macos", true, {
    packageManagers: async () => ({brew: false, port: true}),
    packageCatalog: async () => ({rows: [], warnings: []}),
  })
  const operations = new CatalogOperations(new TerminalSessions(() => {}), catalogs, {
    module: "php", label: "PHP", installed: async () => true,
  })
  // Only the manager receipt and PTY stream are supplied here. port_tests.rs
  // exercises the actual PTY, provider and private ini with the same commands.
  const task = operations.updates
  let output = ""
  let write: ((text: string) => void) | undefined
  task.port = () => true
  task.bind = display => {
    write = text => display.write(text)
    write(output)
    return () => { write = undefined }
  }
  task.installRelated = (owner, manager, name) => {
    if (owner.relatedBin !== bin || manager !== port || owner.source !== "port") throw Error("wrong source")
    calls.set(calls() + " " + name)
    output = "--->  Installing " + name + "\r\n"
    task.relatedBin.set(bin)
    task.phase.set("running")
    task.visible.set(true)
  }
  task.cancel = () => {
    calls.set(calls() + " canceled")
    task.phase.set("failed")
    task.dismiss()
  }
  const finish = async () => {
    const line = "--->  Activating php84-apcu\r\n"
    output += line
    write?.(line)
    installed.add("apcu.so")
    await state.loadPackages(true)
    task.phase.set("cleaned")
  }
  const show = async (dark: boolean) => {
    applyAppearance(dark ? "dark" : "light", "blue", undefined, "vs-dark")
    locale.set(dark ? "zh-CN" : "en")
    await state.open()
    shown.set(true)
  }
  const Packages = () => <ExtensionSourceView bin={bin} state={state} operations={operations} />
  return <View class="flex-1 bg-background">
    <Action id="en" label="English" onPress={() => void show(false)} />
    <Action id="zh" label="中文" onPress={() => void show(true)} />
    <If when={!shown()}><Text>{"Calls" + calls()}</Text></If>
    <If when={shown()}>
      <ExtensionsView close={() => shown.set(false)} openIni={() => {}} folder={() => void finish()}
        source={state.source.value()} packages={Packages} packageBusy={state.packageBusy() || task.visible()}
        names={state.names.value() ?? []} busy={state.names.busy()} error="" refresh={() => {}}
        directory={files().path} directoryError="" />
    </If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

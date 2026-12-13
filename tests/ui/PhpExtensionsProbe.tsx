import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Configuration } from "../../src/components/Conf"
import { Action } from "../../src/components/UI"
import { DocumentController } from "../../src/core/Module/DocumentController"
import { applyAppearance } from "../../src/theme"
import { locale } from "../../src/lang"
import { ExtensionLists } from "../../src/modules/PHP/ExtensionLists"
import { ExtensionsView } from "../../src/modules/PHP/ExtensionsView"
import { PhpSettings } from "../../src/modules/PHP/PhpSettings"
import { VersionDrawer, type VersionPanel } from "../../src/modules/PHP/VersionDrawer"

// Match the static row and refresh responses of php-extension-adapters.mjs.
const root = "/private/tmp/flyenv-php"
const install = root + "/php-8.4.23"
const initial = "[PHP]\nlog_errors = On\nerror_log = " + root + "/php-error.log\ndisplay_errors = Off\nmemory_limit = 128M\n"

function Probe() {
  const active = signal(false)
  const nested = signal(false)
  const reads = signal(0)
  const opened = signal("")
  let available = false
  const lists = new ExtensionLists(async () => {
    reads.update(count => count + 1)
    if (reads() === 2) {
      await new Promise<void>(resolve => setTimeout(resolve, 1800))
      throw Error("PHP process failed")
    }
    return ["core", "curl", "date", "dom", "filter", "hash", "json", "libxml", "openssl",
      "pdo", "pdo_sqlite", "random", "spl", "standard", "zlib", "zend opcache"]
  }, async () => {
    if (!available) throw Error("php-config not found")
    return { path: root + "/libs/custom", files: [], revision: "fixture" }
  }, async () => ({ source: "static", rows: [], missingTap: "", managerPath: "", elevated: false, outputDir: "" }))
  const row = lists.row(install + "/sbin/php-fpm")
  const show = (dark: boolean, directory = false) => {
    available = directory
    applyAppearance(dark ? "dark" : "light", "blue", undefined, "vs-dark")
    locale.set(dark ? "zh-CN" : "en")
    active.set(true)
    void row.load()
  }
  const document = new DocumentController({
    read: async () => ({ path: install + "/php.ini", text: initial, revision: "0" }),
    save: async () => { throw Error("Unexpected save") },
    discard: async () => true,
    saved: () => {},
    fail: cause => { throw cause },
  })
  const tools = {
    reveal: async () => {},
    importFile: async () => null,
    exportFile: async () => true,
    defaults: async () => null,
    readMode: async () => false,
    setMode: async (selected: boolean) => selected,
  }
  const config: VersionPanel = {
    title: "php.ini - 8.4.23 - " + install,
    page: () => <Configuration drawer editorId="php-ini-editor" language="ini" tools={tools}
      document={document} common={setValid =>
        <PhpSettings document={document} setValid={setValid} ca="/service-proof/CA/cacert.pem" choose={async () => null} />} />,
  }
  return <View class="flex-1 bg-background">
    <If when={active()} else={
      <>
        <Action id="en" label="English" onPress={() => show(false)} />
        <Action id="zh" label="中文" onPress={() => show(true)} />
        <Action id="directory" label="Directory" onPress={() => show(false, true)} />
        <Text>{"Reads " + reads()}</Text>
        <Text>{"Opened " + opened()}</Text>
      </>
    }>
      <ExtensionsView close={() => active.set(false)} openIni={() => nested.set(true)}
        folder={() => opened.set(row.folder.value()?.path ?? "")}
        directory={row.folder.value()?.path ?? ""} directoryError={row.folder.error()}
        names={row.names.value() ?? []} busy={row.names.busy()} error={row.names.error()}
        refresh={() => void row.load(true)} />
    </If>
    <If when={nested()}>
      <VersionDrawer panel={config} close={() => nested.set(false)} />
    </If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

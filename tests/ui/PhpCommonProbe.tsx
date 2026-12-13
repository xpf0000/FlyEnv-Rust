import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Configuration } from "../../src/components/Conf"
import { Action } from "../../src/components/UI"
import { DocumentController } from "../../src/core/Module/DocumentController"
import { applyAppearance } from "../../src/theme"
import { locale } from "../../src/lang"
import { PhpSettings } from "../../src/modules/PHP/PhpSettings"
import { VersionDrawer, type VersionPanel } from "../../src/modules/PHP/VersionDrawer"

// Same two files, CA path and chooser responses as php-common-adapters.mjs.
const root = "/private/tmp/flyenv-php"
const identity = "8.4.23 - " + root + "/php-8.4.23"
const initial = "[PHP]\nlog_errors = On\nerror_log = " + root + "/php-error.log\ndisplay_errors = Off\nmemory_limit = 128M\n"
const pool = "[global]\npid = run/php-fpm.pid\nerror_log = log/php-fpm.log\n\n[www]\npm = dynamic\npm.max_children = 20\n"
const template = `[global]
pid = run/php-fpm.pid
error_log = log/php-fpm.log
log_level = notice

[www]
listen = /tmp/phpwebstudy-php-cgi-84.sock
listen.allowed_clients = 127.0.0.1
pm = dynamic
pm.max_children = 20
pm.start_servers = 2
pm.min_spare_servers = 2
pm.max_spare_servers = 10
request_slowlog_timeout = 30
slowlog = log/php-fpm-slow.log
`

function memoryFile(name: string, original: string) {
  const path = root + "/php-8.4.23/" + name
  const saved = signal(original)
  const writes = signal(0)
  const read = async () => ({ path, text: saved(), revision: String(writes()) })
  const document = new DocumentController({
    read,
    save: async (text, revision) => {
      if (revision !== String(writes())) throw Error("Wrong revision")
      saved.set(text)
      writes.update(count => count + 1)
      return read()
    },
    discard: async () => true,
    saved: () => {},
    fail: cause => { throw cause },
  })
  return { document, writes, saved }
}

function Probe() {
  const panel = signal<VersionPanel | null>(null)
  const ini = memoryFile("php.ini", initial)
  const fpm = memoryFile("php-fpm.conf", pool)
  const choices = signal<string[]>([])
  let common = false
  let finish: (() => void) | undefined
  const choose = async (current: string) => {
    choices.update(list => [...list, current])
    if (current.endsWith("php-error.log")) {
      return new Promise<string>(resolve => { finish = () => resolve(root + "/obsolete.log") })
    }
    return choices().length === 1 ? null : root + "/trust store.pem"
  }
  const tools = {
    reveal: async () => { finish?.() },
    importFile: async () => initial.replace("128M", "384M"),
    exportFile: async () => true,
    defaults: async () => null,
    readMode: async () => common,
    setMode: async (selected: boolean) => { common = selected; return common },
  }
  const config: VersionPanel = {
    title: "php.ini - " + identity,
    page: () => <Configuration drawer editorId="php-ini-editor" language="ini" tools={tools}
      document={ini.document} common={setValid =>
        <PhpSettings document={ini.document} setValid={setValid} ca="/service-proof/CA/cacert.pem" choose={choose} />} />,
  }
  const poolConfig: VersionPanel = {
    title: identity + " - php-fpm.conf",
    dismissOutside: true,
    page: () => <Configuration drawer editorId="php-fpm-editor" language="ini"
      tools={{ ...tools, defaults: async () => template }} document={fpm.document} />,
  }
  return <View class="flex-1 bg-background">
    <If when={!!panel()} else={
      <>
        <Action id="en" label="English" onPress={() => { applyAppearance("light", "blue", undefined, "vs-dark"); locale.set("en"); panel.set(config) }} />
        <Action id="zh" label="中文" onPress={() => { applyAppearance("dark", "blue", undefined, "vs-dark"); locale.set("zh-CN"); panel.set(config) }} />
        <Action id="fpm" label="FPM" onPress={() => panel.set(poolConfig)} />
        <Action id="finish" label="Complete file choice" onPress={() => finish?.()} />
        <Text>{"Writes " + ini.writes() + "/" + fpm.writes()}</Text>
        <Text>{"Paths " + choices().join("|")}</Text>
        <Text>{"Saved " + ini.saved()}</Text>
        <Text>{"Draft " + ini.document.draft()}</Text>
        <Text>{"Pool " + fpm.document.draft()}</Text>
      </>
    }>
      <VersionDrawer panel={panel()!} close={() => panel.set(null)} />
    </If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)

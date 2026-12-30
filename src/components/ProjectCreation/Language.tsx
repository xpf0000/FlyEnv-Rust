import { openUrl, signal, View } from "nsh"
import { FlyEnv } from "flyenv-native"
import { request, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { VersionPreferences } from "../../core/Module/VersionPreferences"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { confirm, panel } from "../UI"
import { nativeTerminalChannel, type TerminalChannel, type TerminalOpen, type TerminalOpened } from "../Terminal/Provider"
import { CreationTask } from "./Task"
import { CreateDialog, label, type Choice } from "./Dialog"
import { Gallery, GalleryState, type Catalog } from "./Gallery"

registerMessages("scaffold", {
  node: ["NodeJS Version", "NodeJS版本"],
  python: ["Python Version", "Python 版本"],
  golang: ["Go Version", "Go 版本"],
  missing: ["The selected runtime is unavailable. Select another version or use the environment.",
    "已选版本不可用，请重新选择版本或使用环境变量。"],
  install: ["Download and run the official {tool} installer before creating the project?",
    "是否在创建项目前下载并运行 {tool} 官方安装程序？"],
  failed: ["Command exited with code {code}", "命令退出，状态码 {code}"],
})

type Form = { framework: string; dir: string; version: string; bin: string }
type Start = Form & TerminalOpen & {confirmed: boolean}
type Operations = {
  createProject: {args: Start; result: TerminalOpened}
  openCreatedProject: {args: {dir: string}; result: boolean}
}
export interface LanguageProvider {
  installed(): Promise<Installation[]>
  choose(): Promise<string | null>
  open(args: Start): Promise<TerminalOpened>
  channel: TerminalChannel
  reveal(dir: string): Promise<boolean>
  visit(url: string): void
}

function native(module: string): LanguageProvider {
  const client = new ModuleClient<Installation, Operations>(module)
  return {
    async installed() {
      const preferences = await request<VersionPreferences>(module + "Preferences.get")
      const report = await client.scanReport(preferences.dirs, false)
      if (report.error) throw report.error
      return report.items
    },
    choose: () => FlyEnv.chooseCreationDirectory(module, true),
    open: args => client.specific("createProject", args),
    channel: nativeTerminalChannel,
    reveal: dir => client.specific("openCreatedProject", { dir }),
    visit: url => { void openUrl(url).catch(fail) },
  }
}

class LanguageTask extends CreationTask<Form> {
  readonly rows = signal<Installation[]>([])
  private scanning?: Promise<Installation[]>
  private selected = false
  private readonly verifying = signal(false)
  private readonly invalid = signal(false)
  protected validSelection() { return !this.verifying() && !this.invalid() }

  constructor(module: string, private readonly source: LanguageProvider, private readonly catalog: Catalog) {
    super(module, source, { framework: "", dir: "", bin: "", version: "*" })
  }
  protected cleared() { return this.draft() }
  protected canceled() { this.reset() }
  protected exitMessage(code: number) { return t("scaffold.failed", {code}) }
  select = (bin: string) => {
    this.selected = true
    this.invalid.set(false)
    this.error.set("")
    this.change({bin})
  }
  open = (name: string) => {
    if (this.phase() !== "form") { this.visible.set(true); return }
    if (!Object.hasOwn(this.catalog, name)) return
    this.change({ framework: name })
    this.visible.set(true)
    this.selected = false
    this.verifying.set(true)
    const revision = ++this.revision
    // Reuse in-flight and backend cached discovery, including empty results.
    this.scanning ??= this.source.installed().finally(() => { this.scanning = undefined })
    const apply = (rows: Installation[]) => {
      if (revision !== this.revision) return
      this.rows.set(rows)
      const bin = this.draft().bin
      this.invalid.set(!!bin && !rows.some(item => item.bin === bin))
      if (this.invalid()) this.error.set(t("scaffold.missing"))
      else if (!this.selected && !bin && rows[0]) this.change({bin: rows[0].bin})
      this.verifying.set(false)
    }
    void this.scanning.then(apply, error => {
      if (revision !== this.revision) return
      apply([])
      fail(error)
    })
  }
}

const names = {node: "NodeJS", python: "Python", golang: "Go"}
export function languageCreation(module: keyof typeof names, catalog: Catalog, provider = native(module)) {
  const gallery = new GalleryState(module, catalog)
  const state = new LanguageTask(module, provider, catalog)
  const name = names[module]
  const fields: Choice[] = [
    {
      key: "runtime", title: () => t("scaffold." + module), value: () => state.draft().bin, select: state.select,
      items: () => [{ value: "system", title: label("system") },
        ...state.rows().map(v => ({value: v.bin, title: v.version + "-" + v.bin}))],
    },
    {
      key: "version", title: () => label("version"), value: () => state.draft().version,
      select: version => state.change({version}), items: () => [{value: "*", title: "latest"}],
    },
  ]
  const Cards = (p: { dialog?: boolean }) =>
    <Gallery dialog={p.dialog} state={gallery} choose={state.open} visit={provider.visit} />
  const authorize = () => {
    const tool = catalog[state.draft().framework]?.confirmInstall
    return tool ? confirm(state.draft().framework, t("scaffold.install", {tool})) : true
  }
  const Dialogs = () => <If when={state.visible()}>
    <CreateDialog state={state} fields={fields} terminal={name} authorize={authorize} finish={() => provider.reveal(state.draft().dir)} />
  </If>
  return {
    module, name, Cards, Dialogs, busy: state.busy, dispose: state.dispose,
    tab: { id: "create", title: () => label("title"), page: () => <>
      <View class={panel + " p-8"}><Cards /></View>
      <Dialogs />
    </> },
  }
}

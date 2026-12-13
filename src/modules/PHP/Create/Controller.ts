import { signal } from "nsh"
import { FlyEnv } from "flyenv-native"
import { request, type Installation } from "../../../bridge"
import { ModuleClient } from "../../../bridge/ModuleClient"
import type { VersionPreferences } from "../../../core/Module/VersionPreferences"
import { fail } from "../../../core/Notification"
import { registerMessages, t } from "../../../lang"
import { nativeTerminalChannel, type TerminalChannel } from "../../../components/Terminal/Provider"
import { CreationTask } from "../../../components/ProjectCreation/Task"
import type { CreationRequest, Operations } from "../Wire"
import { frameworks } from "./Frameworks"

registerMessages("phpCreate", {
  php: ["PHP Version", "PHP版本"],
  composer: ["Composer Version", "Composer版本"],
  createHost: ["Create Host", "创建站点"],
  failed: ["Composer exited with code {code}", "Composer 退出，状态码 {code}"],
})

type Form = Pick<CreationRequest, "dir" | "framework" | "composer" | "php" | "version">
type Runtime = "php" | "composer"
type Host = { root: string; nginxRewrite: string }
const form = (framework = ""): Form => ({ framework, php: "", composer: "", dir: "", version: "" })
const client = new ModuleClient<Installation, Operations>("php")

export interface CreationProvider {
  choose(): Promise<string | null>
  installed(module: Runtime): Promise<Installation[]>
  open(args: CreationRequest): Promise<{ id: number; resumed: boolean; pid: number | null }>
  retry(args: CreationRequest): Promise<boolean>
  channel: TerminalChannel
}

const native: CreationProvider = {
  choose: () => FlyEnv.chooseCreationDirectory("php"),
  async installed(module) {
    const preferences = await request<VersionPreferences>(module + "Preferences.get")
    const report = await new ModuleClient(module).scanReport(preferences.dirs, false)
    if (report.error) throw report.error
    return report.items
  },
  open: args => client.specific("createProject", args),
  retry: args => client.specific("retryPublication", args),
  channel: nativeTerminalChannel,
}

export class Creation extends CreationTask<Form> {
  readonly php = signal<Installation[]>([])
  readonly composer = signal<Installation[]>([])
  constructor(private readonly source: CreationProvider = native) { super("php", source, form()) }
  protected cleared() { return form() }
  protected canceled() { this.dismiss() }
  protected exitMessage(code: number) { return t("phpCreate.failed", { code }) }
  open = (name: string) => {
    if (this.busy() || this.phase() !== "form") {
      this.visible.set(true)
      return
    }
    if (!Object.hasOwn(frameworks, name)) return
    const draft = this.draft()
    if (draft.framework !== name) {
      const valid = frameworks[name].list.some(v => v.version === draft.version)
      this.draft.set({ ...draft, framework: name, version: valid ? draft.version : "" })
    }
    this.visible.set(true)
    this.error.set("")
    const revision = ++this.revision
    for (const kind of ["php", "composer"] as const) {
      this[kind].set([])
      void this.source.installed(kind).then(items => {
        if (revision === this.revision) this[kind].set(items)
      }, error => { if (revision === this.revision) fail(error) })
    }
  }
  site(): Host {
    const { framework, dir } = this.draft()
    const item = frameworks[framework]
    return { root: dir + (item.rootSuffix ? "/" + item.rootSuffix : ""), nginxRewrite: item.rewrite ?? "" }
  }
}

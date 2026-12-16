import { cleanup, effect, Scroll, signal, Text, untracked, View, windowSize } from "nsh"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Check, ChoiceField, faint, Field, Glyph, outline, Tip } from "../../components/UI"
import type { DocumentController } from "../../core/Module/DocumentController"
import { notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { AiCliId } from "./Catalog"
import type { CommonEdit, Operations } from "./Wire"

registerMessages("aiConfig", {
  default_permission_mode: ["Permission Mode", "权限模式"],
  default_thinking: ["Thinking Mode", "深度思考模式"],
  default_plan_mode: ["Plan Mode", "计划模式"],
  telemetry: ["Telemetry", "遥测"],
  theme: ["Theme", "主题"],
  model: ["Model", "模型"],
  includeCoAuthoredBy: ["Include Co-Authored-By", "提交包含 Co-Authored-By"],
  cleanupPeriodDays: ["Chat Retention (days)", "聊天保留天数"],
  model_reasoning_effort: ["Reasoning Effort", "推理强度"],
  approval_policy: ["Approval Policy", "审批策略"],
  sandbox_mode: ["Sandbox Mode", "沙箱模式"],
  enableTerminalSandbox: ["Terminal Sandbox", "终端沙箱"],
  toolPermission: ["Tool Permission", "工具权限"],
  missing: ["No config file found, please reselect the version", "未找到配置文件, 请重新选择版本"],
})

type Setting = { name: string; initial: string; options?: string[] }
const bool = ["true", "false"]
const model = { name: "model", initial: "" }
const fields: Partial<Record<AiCliId, Setting[]>> = {
  kimi: [
    { name: "default_permission_mode", initial: "manual", options: ["manual", "auto", "yolo"] },
    { name: "default_thinking", initial: "false", options: bool },
    { name: "default_plan_mode", initial: "false", options: bool },
    { name: "telemetry", initial: "true", options: bool },
  ],
  claudeCode: [
    { name: "theme", initial: "auto", options: ["auto", "dark", "light"] },
    model,
    { name: "includeCoAuthoredBy", initial: "true", options: bool },
    { name: "cleanupPeriodDays", initial: "30" },
  ],
  codex: [
    model,
    { name: "model_reasoning_effort", initial: "medium", options: ["minimal", "low", "medium", "high", "xhigh"] },
    { name: "approval_policy", initial: "on-request", options: ["untrusted", "on-failure", "on-request", "never"] },
    { name: "sandbox_mode", initial: "workspace-write", options: ["read-only", "workspace-write", "danger-full-access"] },
  ],
  antigravity: [
    model,
    { name: "enableTerminalSandbox", initial: "false", options: bool },
    { name: "toolPermission", initial: "request-review", options: ["always-proceed", "request-review", "strict", "proceed-in-sandbox"] },
  ],
}

// The session owns the 500 ms watcher. A late result can only modify the original,
// still-current draft. The raw editor, custom import and external reload supersede it.
export function commonSettings(id: AiCliId, client: ModuleClient<Installation, Operations>,
  document: DocumentController, current: () => boolean) {
  const names = fields[id]
  if (!names) return
  const settings = names
  const phase = signal<"reading" | "ready" | "pending" | "invalid">("reading")
  const rows = signal<CommonEdit[]>([])
  const edits = new Map<string, CommonEdit>()
  let timer: ReturnType<typeof setTimeout> | undefined
  let generation = 0
  let session: object | undefined
  let source = ""
  const same = () => document.editSession() === session && document.draft() === source
  const pending = () => phase() === "pending" && same()
  function cancel() {
    ++generation
    clearTimeout(timer)
    timer = undefined
    edits.clear()
  }
  async function convert() {
    timer = undefined
    if (!current() || !same()) return
    const turn = ++generation
    const valid = () => current() && generation === turn && same()
    const updating = edits.size > 0
    try {
      const result = await client.specific("commonConfig", { text: source, edits: [...edits.values()] })
      if (!valid()) return
      if (updating) {
        edits.clear()
        source = result.text
        document.draft.set(source)
      } else {
        rows.set(settings.map(field => result.values.find(row => row.name === field.name)
          ?? { name: field.name, value: field.initial, enabled: false }))
      }
      phase.set("ready")
    } catch {
      if (valid()) {
        phase.set("invalid")
        if (updating) notify("operationFailed", undefined, true)
      }
    }
  }
  function sync() {
    if (same() && phase() !== "invalid") return
    cancel()
    phase.set("reading")
    session = document.editSession()
    source = document.draft()
    void convert()
  }
  const disabled = () => phase() === "reading" || phase() === "invalid" || document.loading()
  function update(row: CommonEdit) {
    if (disabled() || !same()) return
    ++generation
    rows.set(rows().map(old => old.name === row.name ? row : old))
    edits.set(row.name, row)
    phase.set("pending")
    clearTimeout(timer)
    timer = setTimeout(() => void convert(), 500)
  }
  function Common(p: { setValid: (valid: boolean) => void }) {
    const width = signal(0)
    const cardWidth = () => {
      const w = windowSize().width
      const columns = w >= 1536 ? 5 : w >= 1280 ? 4 : w >= 1024 ? 3 : 2
      return Math.max(1, Math.floor((width() - 16 * (columns - 1)) / columns))
    }
    effect(() => {
      document.editSession()
      document.draft()
      untracked(sync)
    })
    effect(() => p.setValid(phase() === "ready"))
    cleanup(() => {
      if (timer !== undefined) {
        clearTimeout(timer)
        void convert()
      }
    })
    return <Scroll class="flex-1">
      <View class="p-8">
        <If when={disabled()} else={
          <View class="flex-row flex-wrap gap-4" onLayout={({ bounds }) => width.set(bounds.size.width)}>
            <Each of={rows()} key={row => row.name}>{row => {
              const key = row().name
              const choices = settings.find(item => item.name === key)?.options?.map(value => ({ value, title: value }))
              const set = (value: string) => update({ ...row(), value })
              return <View class={outline + " min-w-0 shadow-md"} style={{ width: cardWidth() }}>
                <View class="flex-row items-center justify-between gap-2 px-3 h-[61px] border-b border-border">
                  <Check compact label={key} checked={row().enabled} disabled={disabled()}
                    onChange={enabled => update({ ...row(), enabled })} />
                  <View focusable accessibilityLabel={t("aiConfig." + key)} class="opacity-70"
                    tooltip={<Tip fileTool text={t("aiConfig." + key)} />}><Glyph name="Question" size={15} /></View>
                </View>
                <View class="p-5">
                  <If when={!!choices} else={<View class="h-8 flex-row">
                    <Field id={"common-" + key} label={key} placeholder="" value={row().value}
                      disabled={disabled() || !row().enabled} onChange={set} />
                  </View>}>
                    <ChoiceField dropdown fill id={"common-" + key} label={key} items={choices ?? []}
                      value={row().value} disabled={disabled() || !row().enabled} onChange={set} />
                  </If>
                </View>
              </View>
            }}</Each>
          </View>
        }><Text class={faint}>{t(phase() === "invalid" ? "commonReadOnly" : "loading")}</Text></If>
      </View>
    </Scroll>
  }
  return { Common, pending, dispose: cancel }
}

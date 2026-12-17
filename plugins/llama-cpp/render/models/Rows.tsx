// FlyEnv c39c72d models/Index.vue table column renderers and dimensions.
import { Image, Text, View, type JSX } from "nsh"
import { Button, Progress } from "nsh/base"
import { button, Tip } from "../../../../src/components/UI"
import { fail } from "../../../../src/core/Notification"
import { t } from "../../../../src/lang"
import { modelColor } from "../../../../src/core/ModelSize"
import okIcon from "../../../../assets/icons/ok.svg"
import closeIcon from "../../../../assets/icons/close.svg"
import deleteIcon from "../../../../assets/icons/element-plus/Delete.svg"
import downloadIcon from "../../../../assets/icons/element-plus/Download.svg"
import { describeModelFile, isGGUFShardPath, isStandaloneGGUFPath, modelFileKey } from "../../shared/modelFile"
import type { HubModel, HubModelFile, LocalModel } from "../../shared/types"
import { LlamaCppT as T } from "../lang"
import type { ModelState } from "./State"

export type Row = {
  key: string
  name: string
  model?: HubModel
  file?: HubModelFile
  local?: LocalModel
  parent?: string
  retry?: boolean
}
export type Widths = { type: number; size: number; progress: number; installed: number; operation: number }

export const line = "h-[59px] shrink-0 flex-row items-center border-b border-border/60"
const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const
const roles = {
  main: "mainModel", projector: "projector", "draft-or-mtp": "draftFile",
  shard: "shardFile", support: "supportingFile", unknown: "descriptionUnknown",
} as const

function bytes(amount: number): string {
  if (!Number.isFinite(amount) || amount <= 0) return "0 Bytes"
  const units = ["Bytes", "KB", "MB", "GB", "TB", "PB"]
  const unit = Math.min(units.length - 1, Math.max(0, Math.floor(Math.log2(amount) / 10)))
  return Number((amount / 1024 ** unit).toFixed(2)) + " " + units[unit]
}

function tone(kind?: string) {
  switch (kind) {
    case "success": return "text-success border-success/50"
    case "warning": return "text-warning border-warning/50"
    case "danger": return "text-destructive border-destructive/50"
    default: return "text-muted-foreground border-border"
  }
}

function Tag(p: { label: string; color?: string }) {
  return <Text class={"max-w-full rounded border px-[5px] text-xs leading-[18px] " + tone(p.color)}
    style={clip}>{p.label}</Text>
}

function RowAction(p: {
  id: string
  label: string
  glyph?: typeof okIcon
  danger?: boolean
  disabled?: boolean
  press: () => void
}) {
  return <Button testID={p.id} accessibilityLabel={p.label} tooltip={<Tip text={p.label} fileTool />}
    class={button + (p.glyph ? " size-6" : " h-6 px-1")} disabled={p.disabled} onPress={p.press}>
    <If when={p.glyph} else={
      <Text class="text-sm text-foreground hover:text-primary">{p.label}</Text>
    }>
      <Image src={p.glyph!} class={"size-3.5 " + (p.danger ? "tint-destructive" : "tint-primary")} />
    </If>
  </Button>
}

function MainName(p: { row: Row; state: ModelState }) {
  const label = () => [
    p.row.name, p.row.local?.repoId, (p.row.local ?? p.row.file ?? p.row.model)?.license,
  ].filter(Boolean).join(" · ")
  const subtitle = () => p.row.local?.repoId ?? p.row.model?.license
  const expanded = () => p.state.expanded().has(p.row.key)
  const body = () => <>
    <Text class={"text-sm " + (p.row.local ? "text-foreground group-hover:text-warning" : "text-foreground")}
      style={clip}>{p.row.name}</Text>
    <If when={subtitle()}><Text class="text-xs text-muted-foreground" style={clip}>{subtitle()}</Text></If>
  </>
  return <View class="flex-1 min-w-0 flex-row items-center pl-3">
    <If when={p.row.model} else={<View class={(p.row.local ? "w-4" : "w-6") + " shrink-0"} />}>
      <Button testID={"llama-model-expand-" + p.row.key} accessibilityState={{ expanded: expanded() }}
        accessibilityLabel={T(expanded() ? "hideVariants" : "viewVariants") + " " + p.row.name}
        class={button + " size-6 shrink-0"} onPress={() => p.state.toggle(p.row.key)}>
        <View class={"size-[6px] border-muted-foreground border-r rotate-45 " +
          (expanded() ? "border-b -translate-y-0.5" : "border-t")} />
      </Button>
    </If>
    <If when={p.row.local} else={
      <View class="min-w-0 flex-1 px-2 items-start" tooltip={<Tip text={label()} fileTool />}>
        {body()}
      </View>
    }>
      <Button testID={"llama-model-reveal-" + p.row.key} accessibilityLabel={p.row.name}
        class={button + " group min-w-0 flex-1 items-start px-2"}
        tooltip={<Tip text={label()} fileTool />} onPress={() => void p.state.reveal(p.row.local!)}>
        {body()}
      </Button>
    </If>
  </View>
}

export function ModelRow(p: {
  row: Row
  widths: Widths
  library: boolean
  state: ModelState
  configure?(model: LocalModel): void | Promise<void>
  associate?(model: LocalModel): void | Promise<void>
  remove(model: LocalModel): void | Promise<void>
}) {
  const file = () => p.row.local ?? p.row.file
  const role = () => file() ? describeModelFile(file()!).role : undefined
  const main = () => {
    const f = file()
    return !!f && !isGGUFShardPath(f.path) &&
      (p.row.local?.standalone ?? isStandaloneGGUFPath(f.path, f.repoId))
  }
  const installed = () => p.row.file ? p.state.downloaded().get(modelFileKey(p.row.file)) : undefined
  const active = () => {
    const value = p.state.operation()
    return value && value.status !== "partial" && p.row.file
      && modelFileKey(value.target) === modelFileKey(p.row.file) ? value : undefined
  }
  const progress = () => active()?.progress
  const percent = () => {
    const value = progress()
    return value?.total ? Math.min(100, Math.round(100 * value.bytes / value.total)) : 0
  }
  const call = (handler: ((model: LocalModel) => void | Promise<void>) | undefined, model: LocalModel) => {
    if (handler) void Promise.resolve().then(() => handler(model)).catch(fail)
  }
  const actions = (): JSX.Element => {
    const local = p.row.local
    if (local) return <>
      <If when={main() && p.configure}>
        <RowAction id={"llama-model-configure-" + p.row.key} label={T("configure")}
          press={() => call(p.configure, local)} />
      </If>
      <If when={role() === "projector" && p.associate}>
        <RowAction id={"llama-model-associate-" + p.row.key} label={T("associate")}
          press={() => call(p.associate, local)} />
      </If>
      <RowAction id={"llama-model-delete-" + p.row.key} label={T("delete")} glyph={deleteIcon} danger
        disabled={p.state.pending()} press={() => void p.remove(local)} />
    </>
    const remote = p.row.file
    if (!remote) return p.row.retry ? <RowAction id={"llama-model-files-retry-" + p.row.parent}
      label={t("retry")} press={() => void p.state.loadFiles(p.row.parent!)} /> : <View />
    return <If when={!!active()} else={
      <RowAction id={(installed() ? "llama-model-delete-" : "llama-model-download-") + p.row.key}
        label={T(installed() ? "delete" : "download")} glyph={installed() ? deleteIcon : downloadIcon}
        danger={!!installed()} disabled={p.state.pending()} press={() => {
          const model = installed()
          if (model) void p.remove(model)
          else void p.state.download(remote)
        }} />
    }>
      <RowAction id="llama-model-download-cancel" label={T("cancel")} glyph={closeIcon}
        disabled={active()?.status !== "running"} press={() => void p.state.cancel()} />
    </If>
  }

  return <View testID={"llama-model-row-" + p.row.key} class={line + " hover:bg-dropdown-focus"}>
    <MainName row={p.row} state={p.state} />
    <View class="shrink-0 items-center px-1" style={{ width: p.widths.type }}>
      <If when={role()}><Tag label={T(roles[role()!])} color={main() ? "success" : undefined} /></If>
    </View>
    <View class="shrink-0 items-start px-3" style={{ width: p.widths.size }}>
      <If when={file()} else={<Text class="text-sm text-foreground">—</Text>}>
        <Tag label={bytes(file()!.size)} color={main() ? modelColor(file()!.size / 1024 + " KB", p.state.hardware()) : undefined} />
      </If>
    </View>
    <If when={p.library}>
      <View class="shrink-0 px-3" style={{ width: p.widths.progress }}>
        <If when={!!active()}>
          <Progress testID="llama-model-download-progress" accessibilityLabel={T("downloadStatus")}
            class="w-full flex-row items-center gap-1.5" value={percent()}
            trackClass="h-1.5 flex-1 rounded-full bg-border"
            indicatorClass="h-full rounded-full bg-primary">
            <Text class="text-xs text-muted-foreground">{percent()}%</Text>
          </Progress>
        </If>
      </View>
      <View class="shrink-0 items-center" style={{ width: p.widths.installed }}>
        <If when={installed()}>
          <Image testID={"llama-model-installed-" + p.row.key} accessibilityLabel={t("isInstalled")}
            src={okIcon} class="size-4 tint-success" />
        </If>
      </View>
    </If>
    <View class="shrink-0 flex-row items-center justify-center gap-2" style={{ width: p.widths.operation }}>
      {actions()}
    </View>
  </View>
}

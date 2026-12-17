import { cleanup, reduceMotion, Scroll, signal, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { notify } from "../../../../src/core/Notification"
import { t } from "../../../../src/lang"
import { LlamaCppT as T } from "../lang"
import type { LegacyImportPlan, LegacyImportSummary, Settings } from "./Controller"
import { SettingButton, SettingError, SettingInput, actionsClass } from "./Form"

type Work = "pick" | "preview" | "apply" | "cancel"
const test = "llama-legacy-import"
const failureText = (cause: unknown) => cause instanceof Error ? cause.message : String(cause)

function SourcePath(p: {
  id: string; title: string; path: string; hint?: string; buttonLabel: string; disabled: boolean
  choose(): void; clear?(): void
}) {
  return <View class="gap-1.5">
    <Text class="text-sm font-medium text-foreground">{p.title}</Text>
    <View class="flex-row items-center gap-2">
      <View class="min-w-0 flex-1">
        <SettingInput id={p.id + "-path"} label={p.title} value={p.path} />
      </View>
      <SettingButton id={p.id} label={p.buttonLabel} disabled={p.disabled} press={p.choose} />
      <If when={!!p.clear && !!p.path}>
        <SettingButton id={p.id + "-clear"} label={t("clear")} disabled={p.disabled} press={() => p.clear?.()} />
      </If>
    </View>
    <If when={!!p.hint}><Text class="text-xs text-muted-foreground">{p.hint}</Text></If>
  </View>
}

function Counts(p: { summary: LegacyImportSummary }) {
  return <View class="flex-row flex-wrap gap-x-5 gap-y-1 rounded-md border border-border p-3" testID={test + "-counts"}>
    <Text class="text-sm text-foreground">{T("models")} · {p.summary.models}</Text>
    <Text class="text-sm text-foreground">{T("runtime")} · {p.summary.runtimes}</Text>
    <Text class="text-sm text-foreground">{T("legacyImportProfiles")} · {p.summary.profiles}</Text>
  </View>
}

export function LegacyImport(p: { state: Settings; close(): void }) {
  const snapshot = signal("")
  const dataDirectory = signal("")
  const modelsDirectory = signal("")
  const plan = signal<LegacyImportPlan | undefined>(undefined)
  const complete = signal<LegacyImportSummary | undefined>(undefined)
  const refreshErrors = signal<string[]>([])
  const work = signal<Work | undefined>(undefined)
  const error = signal("")
  const locked = () => !!work() || p.state.busy()
  const editingDisabled = () => locked() || !!plan()
  const summary = () => complete() ?? plan()
  let disposed = false

  const cancel = (token: string) => p.state.cancelLegacyImport(token).catch(cause => {
    if (!disposed) notify(undefined, failureText(cause), true)
  })
  cleanup(() => {
    disposed = true
    const token = plan()?.token
    if (token && work() !== "apply" && work() !== "cancel") void cancel(token)
  })

  async function run(next: Work, action: () => Promise<void>) {
    if (disposed || locked()) return
    work.set(next)
    error.set("")
    try { await action() }
    catch (cause) { if (!disposed) error.set(failureText(cause)) }
    finally { if (!disposed) work.set(undefined) }
  }

  const pickSnapshot = () => run("pick", async () => {
    const path = await FlyEnv.chooseConfigPath(snapshot())
    if (!disposed && path) snapshot.set(path)
  })
  const pickFolder = (source: typeof dataDirectory) => run("pick", async () => {
    const path = await FlyEnv.chooseConfigDirectory(source())
    if (!disposed && path) source.set(path)
  })
  const preview = () => run("preview", async () => {
    if (!snapshot() || !dataDirectory() || plan()) return
    const result = await p.state.planLegacyImport({
      snapshot: snapshot(), dataDirectory: dataDirectory(), modelsDirectory: modelsDirectory() || undefined,
    })
    if (disposed) void cancel(result.token)
    else plan.set(result)
  })
  const apply = () => run("apply", async () => {
    const token = plan()?.token
    if (!token) return
    try {
      const imported = await p.state.applyLegacyImport(token)
      if (!disposed) {
        refreshErrors.set(imported.refreshErrors)
        complete.set(imported.result)
      }
    } catch (cause) {
      await cancel(token)
      throw cause
    } finally {
      if (!disposed) plan.set(undefined)
    }
  })
  const close = () => run("cancel", async () => {
    const token = plan()?.token
    if (token) await cancel(token)
    if (!disposed) p.close()
  })

  return <Dialog testID={test + "-dialog"} accessibilityLabel={T("legacyImport")}
    animation={reduceMotion() ? "none" : "fade"} backdropClass="bg-overlay"
    closeOnEscape={!locked()} closeOnBackdropPress={false}
    onOpenChange={({ open }) => { if (!open) void close() }}
    class="m-auto rounded-lg border border-border bg-card p-4 shadow-lg"
    style={{ width: Math.min(580, windowSize().width - 36) }}>
    <View class="gap-4">
      <Text class="text-lg font-semibold text-foreground">{T("legacyImport")}</Text>
      <Scroll style={{ maxHeight: Math.max(160, windowSize().height - 160) }}>
        <View class="gap-4">
          <If when={!complete()} else={<Text class="text-sm font-medium text-success" testID={test + "-complete"}>
            {T("legacyImportComplete")}
          </Text>}>
            <SourcePath id={test + "-snapshot"} title={T("legacyImportSnapshot")} path={snapshot()}
              buttonLabel={T("chooseFile")} hint={T("legacyImportSnapshotHint")}
              disabled={editingDisabled()} choose={() => void pickSnapshot()} />
            <SourcePath id={test + "-data"} title={T("legacyImportData")} path={dataDirectory()}
              buttonLabel={T("legacyImportChooseData")} hint={T("legacyImportDataHint")}
              disabled={editingDisabled()} choose={() => void pickFolder(dataDirectory)} />
            <SourcePath id={test + "-models"} title={T("legacyImportModels")} path={modelsDirectory()}
              buttonLabel={T("legacyImportChooseModels")}
              hint={modelsDirectory() ? undefined : T("legacyImportDefaultModels")}
              disabled={editingDisabled()} choose={() => void pickFolder(modelsDirectory)} clear={() => modelsDirectory.set("")} />
          </If>
          <If when={!!summary()}>
            <If when={!!plan() && !complete()}>
              <Text class="text-sm font-medium text-foreground">{T("legacyImportCandidates")}</Text>
            </If>
            <Counts summary={summary()!} />
            <If when={(plan()?.runtimes ?? 0) > 0 && !complete()}>
              <SettingError warning text={T("legacyImportTrustedRuntimes")} />
            </If>
            <If when={!!summary()?.warnings.length}>
              <SettingError warning text={summary()?.warnings.join("\n") ?? ""} />
            </If>
          </If>
          <If when={refreshErrors().length > 0}>
            <SettingError warning text={[T("legacyImportRefreshFailed"), ...refreshErrors()].join("\n")} />
          </If>
          <If when={!!error()}>
            <View testID={test + "-error"}><SettingError text={error()} /></View>
          </If>
          <If when={work() === "preview" || work() === "apply"}>
            <Text class="text-sm text-muted-foreground" testID={test + "-progress"}>
              {T(work() === "preview" ? "legacyImportPreviewing" : "legacyImportImporting")}
            </Text>
          </If>
        </View>
      </Scroll>
      <View class={actionsClass + " justify-end"}>
        <If when={!!complete()} else={<>
          <SettingButton id={test + "-cancel"} label={T("cancel")} disabled={locked()} press={() => void close()} />
          <If when={!!plan()} else={
            <SettingButton id={test + "-preview"} label={T("legacyImportPreview")} kind="primary"
              disabled={locked() || !snapshot() || !dataDirectory()} press={() => void preview()} />
          }>
            <SettingButton id={test + "-confirm"} label={T("legacyImportConfirm")} kind="primary"
              disabled={locked()} press={() => void apply()} />
          </If>
        </>}>
          <SettingButton id={test + "-close"} label={t("close")} kind="primary" press={() => void close()} />
        </If>
      </View>
    </View>
  </Dialog>
}

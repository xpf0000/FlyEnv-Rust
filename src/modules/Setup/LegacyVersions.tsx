import { cleanup, Scroll, signal, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { BackendError, request, type LegacyVersionCommit, type LegacyVersionPreview, type LegacyVersionSources } from "../../bridge"
import { Action } from "../../components/UI/index"
import type { AppModules } from "../../core/AppModules"
import { invalidateVersionPreferences } from "../../core/Module/VersionPreferences"
import { locale, registerMessages, t } from "../../lang"

registerMessages("legacyVersions", {
  title: ["Import older version settings", "导入旧版软件版本设置"],
  hint: ["Restore scan folders, saved installations and version notes from your backup.", "从备份恢复扫描目录、已保存的安装选择和版本备注。"],
  preferences: ["Choose user.json…", "选择 user.json…"],
  notes: ["Choose version notes…", "选择版本备注…"],
  notesHint: ["Export notes using Version Notes.md in Migration Tools/llama.cpp in the macOS download.", "备注导出步骤见 macOS 下载包中 Migration Tools/llama.cpp 的 Version Notes.md。"],
  preview: ["Preview", "预览"],
  apply: ["Verify and import", "验证并导入"],
  trust: ["FlyEnv runs matching executables in its standard paths and approved scan folders to check their versions. Choose backups and folders you trust.", "FlyEnv 会运行标准路径和已确认扫描目录中匹配的程序来检查版本。请选择你信任的备份和目录。"],
  result: ["Import results", "导入结果"],
  updated: ["Updated", "已更新"],
  unchanged: ["Unchanged", "无变更"],
  busy: ["Checking installations and saving preferences…", "正在检查安装并保存设置…"],
  unsupported: ["Unavailable modules", "不可用的模块"],
  folders: ["Scan folders · {count}", "扫描目录 · {count}"],
  noteCount: ["Version notes · {count}", "版本备注 · {count}"],
  selection: ["Saved installation", "已保存的安装选择"],
  invalid: ["Skipped input entries · {count}", "已跳过的输入项 · {count}"],
  conflict: ["A backup or module changed. Preview again to retry.", "备份或模块已变更，请重新预览。"],
  empty: ["The backup has no version preferences.", "备份中没有软件版本设置。"],
  malformed: ["Choose a valid FlyEnv preference copy or version note export.", "请选择有效的 FlyEnv 偏好副本或备注导出文件。"],
  currentKept: ["The current version selection was kept.", "保留当前版本选择。"],
  missingSelection: ["The original selection did not match a verified installation.", "原选择无法匹配到已验证的安装。"],
  missingFolders: ["Some scan folders are missing or changed.", "部分扫描目录缺失或已变更。"],
  scanChanged: ["Scan folders changed during verification. Affected selections and notes were skipped.", "验证期间扫描目录已变更，已跳过相关的版本选择和备注。"],
  missingNotes: ["Version notes without verified installations were skipped.", "已跳过无法匹配到已验证安装的备注。"],
  conflictingNotes: ["Different notes for the same installation were skipped.", "同一安装对应多条不同备注时已跳过。"],
})

const label = (key: string, count?: number) => t("legacyVersions." + key, count === undefined ? undefined : { count })
const id = "legacy-versions"
const warningLabels: Record<string, string> = {
  "The current version selection was kept": "currentKept",
  "The original selection did not match a verified installation": "missingSelection",
  "The original installation is missing or changed after preview": "missingSelection",
  "Some scan directories are missing or changed after preview": "missingFolders",
  "Scan inputs changed; version choices and notes were skipped": "scanChanged",
  "Some version notes refer to installations that are missing or changed": "missingNotes",
  "Version notes without verified installations were skipped": "missingNotes",
  "Different notes for the same installation were skipped": "conflictingNotes",
}
const diagnostic = (message: string) => warningLabels[message] ? label(warningLabels[message]) : message
const issue = (error: unknown) => {
  const code = error instanceof BackendError ? error.code : ""
  if (code === "staleImport" || code === "importConflict") return label("conflict")
  if (code === "nothingToImport") return label("empty")
  if (code === "legacyVersions") return label("malformed")
  return error instanceof Error ? error.message : String(error)
}

export function LegacyVersions(p: { modules: AppModules }) {
  const open = signal(false)
  const work = signal<"choosing" | "preview" | "apply" | "closing" | undefined>(undefined)
  const plan = signal<LegacyVersionPreview | undefined>(undefined)
  const result = signal<LegacyVersionCommit | undefined>(undefined)
  const preferences = signal("")
  const notes = signal("")
  const error = signal("")
  let disposed = false
  const cancel = (token: string) => request<boolean>("settings.cancelLegacyVersions", { token })
  cleanup(() => {
    disposed = true
    const token = plan()?.token
    if (token && !work()) void cancel(token).catch(() => {})
  })
  async function run(state: NonNullable<ReturnType<typeof work>>, action: () => Promise<void>) {
    if (work() || disposed) return
    work.set(state)
    error.set("")
    try { await action() }
    catch (cause) { if (!disposed) error.set(issue(cause)) }
    finally { if (!disposed) work.set(undefined) }
  }
  const choose = (source: typeof preferences) => run("choosing", async () => {
    const path = await FlyEnv.chooseConfigPath(source())
    if (!disposed && path) source.set(path)
  })
  const preview = () => run("preview", async () => {
    const values = { preferences: preferences() || undefined, notes: notes() || undefined } satisfies LegacyVersionSources
    const prepared = await request<LegacyVersionPreview>("settings.previewLegacyVersions", values)
    if (disposed) await cancel(prepared.token)
    else plan.set(prepared)
  })
  const apply = () => run("apply", async () => {
    const token = plan()?.token
    if (!token) return
    plan.set(undefined)
    const applied = await request<LegacyVersionCommit>("settings.applyLegacyVersions", { token })
    for (const item of applied.modules) {
      if (!item.changed) continue
      invalidateVersionPreferences(item.module)
      const owner = p.modules.get(item.module)
      if (owner?.refreshVersionPreferences) owner.refreshVersionPreferences()
      else owner?.refreshInstalled?.()
    }
    if (!disposed) result.set(applied)
  })
  const close = () => run("closing", async () => {
    const token = plan()?.token
    if (token) await cancel(token)
    if (disposed) return
    plan.set(undefined)
    result.set(undefined)
    preferences.set("")
    notes.set("")
    open.set(false)
  })
  const moduleName = (type: string) => p.modules.get(type)?.label[locale() === "zh-CN" ? "zh" : "en"] ?? type
  const unavailable = () => (result() ?? plan())?.unavailable ?? []

  return <View>
    <Action id={id} label={label("title")} onPress={() => open.set(true)} />
    <If when={open()}>
      <Dialog testID={id + "-dialog"} accessibilityLabel={label("title")} backdropClass="bg-overlay"
        closeOnBackdropPress={false} closeOnEscape={!work()}
        onOpenChange={({ open }) => { if (!open) void close() }}
        class="m-auto rounded-lg border border-border bg-card p-4 shadow-lg"
        style={{ width: Math.min(620, windowSize().width - 36) }}>
        <View class="gap-4">
          <Text class="text-lg font-semibold text-foreground">{label(result() ? "result" : "title")}</Text>
          <Scroll style={{ maxHeight: Math.max(180, windowSize().height - 170) }}>
            <View class="gap-3">
              <If when={!plan() && !result() && work() !== "apply"}>
                <Text class="text-sm text-muted-foreground">{label("hint")}</Text>
                <View class="flex-row flex-wrap gap-2">
                  <Action id={id + "-choose-preferences"} label={label("preferences")} disabled={!!work()} onPress={() => void choose(preferences)} />
                  <Action id={id + "-choose-notes"} label={label("notes")} disabled={!!work()} onPress={() => void choose(notes)} />
                </View>
                <If when={!!preferences()}><Text testID={id + "-preferences"} class="text-sm text-foreground">{preferences()}</Text></If>
                <If when={!!notes()}><Text testID={id + "-notes"} class="text-sm text-foreground">{notes()}</Text></If>
                <Text class="text-sm text-muted-foreground">{label("notesHint")}</Text>
              </If>
              <If when={!!plan()}>
                <Text class="text-sm text-muted-foreground">{label("trust")}</Text>
                <View testID={id + "-preview"} class="gap-2">
                  <Each of={plan()?.modules ?? []} key={item => item.module}>
                    {item => <View class="gap-1 rounded border border-border p-3">
                      <Text class="font-medium text-foreground">{moduleName(item().module)}</Text>
                      <If when={!!item().directories.length}>
                        <Each of={item().directories}>{path =>
                          <Text class="text-sm text-foreground">{path()}</Text>}
                        </Each>
                      </If>
                      <If when={!!item().selection}>
                        <Text class="text-sm text-foreground">{label("selection")} · {item().selection?.version}</Text>
                        <Text class="text-xs text-muted-foreground">{item().selection?.bin}</Text>
                      </If>
                      <If when={item().notes > 0}><Text class="text-sm text-foreground">{label("noteCount", item().notes)}</Text></If>
                      <If when={item().invalidEntries > 0}>
                        <Text class="text-sm text-muted-foreground">{label("invalid", item().invalidEntries)}</Text>
                      </If>
                    </View>}
                  </Each>
                </View>
              </If>
              <If when={!!result()}>
                <View testID={id + "-result"} class="gap-2">
                  <Each of={result()?.modules ?? []} key={item => item.module}>
                    {item => <View class="gap-1 rounded border border-border p-3">
                      <Text class="font-medium text-foreground">{moduleName(item().module)} · {label(item().changed ? "updated" : "unchanged")}</Text>
                      <If when={!!item().error}><Text class="text-sm text-destructive">{diagnostic(item().error?.message ?? "")}</Text></If>
                      <If when={item().directories > 0}><Text class="text-sm text-foreground">{label("folders", item().directories)}</Text></If>
                      <If when={!!item().selected}><Text class="text-sm text-foreground">{item().selected}</Text></If>
                      <If when={item().notes > 0}><Text class="text-sm text-foreground">{label("noteCount", item().notes)}</Text></If>
                      <Each of={item().warnings}>{warning => <Text class="text-sm text-muted-foreground">
                        {diagnostic(warning())}
                      </Text>}</Each>
                    </View>}
                  </Each>
                </View>
              </If>
              <If when={unavailable().length > 0}>
                <Text class="text-sm text-muted-foreground">{label("unsupported")} · {unavailable().join(", ")}</Text>
              </If>
              <If when={work() === "apply"}><Text class="text-sm text-muted-foreground">{label("busy")}</Text></If>
              <If when={!!error()}><Text testID={id + "-error"} class="text-sm text-destructive">{error()}</Text></If>
            </View>
          </Scroll>
          <View class="flex-row justify-end gap-2">
            <Action id={id + "-cancel"} label={t(result() ? "close" : "cancel")} disabled={!!work()} onPress={() => void close()} />
            <If when={!result() && !plan()}>
              <Action id={id + "-prepare"} label={label("preview")} primary
                disabled={!!work() || (!preferences() && !notes())} onPress={() => void preview()} />
            </If>
            <If when={!!plan()?.modules.length}>
              <Action id={id + "-apply"} label={label("apply")} primary disabled={!!work()} onPress={() => void apply()} />
            </If>
          </View>
        </View>
      </Dialog>
    </If>
  </View>
}

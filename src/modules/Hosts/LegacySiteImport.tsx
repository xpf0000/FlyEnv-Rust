import { cleanup, Scroll, signal, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { BackendError } from "../../bridge"
import { Action } from "../../components/UI"
import { MessageLayer } from "../../components/UI/MessageLayer"
import { t } from "../../lang"
import { siteText as text } from "./lang"
import type { LegacySitesPreview } from "./Wire"

export interface LegacySiteActions {
  preview(path: string): Promise<LegacySitesPreview>
  cancel(token: string): Promise<boolean>
  apply(token: string): Promise<void>
}

export function LegacySiteImport(p: { actions: LegacySiteActions; initial?: LegacySitesPreview; close(): void }) {
  const source = signal("")
  const initial = p.initial
  const plan = signal<LegacySitesPreview | undefined>(initial)
  const busy = signal(false)
  const error = signal("")
  const imported = signal<number | undefined>(undefined)
  let active = true
  cleanup(() => {
    active = false
    const token = plan()?.token
    if (token) void p.actions.cancel(token).catch(() => {})
  })

  async function run(action: () => Promise<void>) {
    if (busy()) return
    busy.set(true)
    error.set("")
    try { await action() }
    catch (cause) {
      if (!active) return
      const code = cause instanceof BackendError ? cause.code : ""
      if (code === "conflict" || code === "importConflict" || code === "staleImport") error.set(text("backupChanged"))
      else if (code === "legacySites" || code === "legacySitesLimit") error.set(text(code))
      else error.set(String(cause instanceof Error ? cause.message : cause))
    } finally { if (active) busy.set(false) }
  }
  const choose = () => run(async () => {
    const path = await FlyEnv.chooseConfigPath(source())
    if (active && path) source.set(path)
  })
  const preview = () => run(async () => {
    const selection = await p.actions.preview(source())
    if (active) plan.set(selection)
    else await p.actions.cancel(selection.token)
  })
  const close = () => run(async () => {
    const token = plan()?.token
    // A Windows cancellation may have committed before its reply was lost.
    // There must be no confirmation action for that token after dispatch.
    if (initial) plan.set(undefined)
    if (token) await p.actions.cancel(token)
    if (active) {
      plan.set(undefined)
      p.close()
    }
  })
  const apply = () => run(async () => {
    const selection = plan()
    if (!selection) return
    plan.set(undefined)
    await p.actions.apply(selection.token)
    if (active) imported.set(selection.count)
  })
  const count = (label: string, amount: number) => t("sites." + label, { count: amount })

  return <Dialog testID="site-import-dialog" accessibilityLabel={text("importBackup")}
    backdropClass="bg-overlay" closeOnBackdropPress={false} closeOnEscape={!busy()}
    onOpenChange={event => { if (!event.open) void close() }}
    class="m-auto rounded-lg border border-border bg-card p-4 shadow-lg"
    style={{ width: Math.min(620, windowSize().width - 36) }}>
    <View class="gap-4">
      <Text class="text-lg font-semibold text-foreground">{text("importBackup")}</Text>
      <If when={!initial && !plan() && imported() === undefined}>
        <Text class="text-sm text-muted-foreground">{text("chooseBackupHint")}</Text>
        <View class="flex-row"><Action id="site-import-choose" label={text("chooseBackup")} disabled={busy()} onPress={() => void choose()} /></View>
        <If when={!!source()}><Text testID="site-import-source" class="text-sm text-foreground">{source()}</Text></If>
      </If>
      <If when={!!plan()}>
        <Text class="text-sm text-muted-foreground">{text("importBackupScope")}</Text>
        <Text testID="site-import-count" class="text-sm text-foreground">{count("importBackupCount", plan()?.count ?? 0)}</Text>
        <If when={!!plan()?.entries.length}>
          <Scroll style={{ maxHeight: Math.max(140, windowSize().height - 240) }}>
            <View testID="site-import-preview" class="gap-2">
              <Each of={plan()?.entries ?? []}>{entry => <View class="gap-1 rounded border border-border p-2">
                <Text class="text-sm font-medium text-foreground">{entry().name || entry().id || text("unnamedBackupSite")}</Text>
                <Text class="text-xs text-muted-foreground">{text("backupStatus." + entry().status)}</Text>
                <If when={entry().archivedVhost}>
                  <Text class="text-xs text-muted-foreground">{text("archivedVhost")}</Text>
                </If>
                <If when={entry().ambiguousVhost}>
                  <Text class="text-xs text-warning">{text("ambiguousVhost")}</Text>
                </If>
                <If when={entry().customRewrite}>
                  <Text class="text-xs text-muted-foreground">{text("customRewriteBackup")}</Text>
                </If>
              </View>}</Each>
            </View>
          </Scroll>
        </If>
      </If>
      <If when={imported() !== undefined}>
        <Text testID="site-import-result" class="text-sm text-foreground">{count("importBackupResult", imported() ?? 0)}</Text>
      </If>
      <If when={!!error()}><Text testID="site-import-error" class="text-sm text-destructive">{error()}</Text></If>
      <View class="flex-row justify-end gap-2">
        <Action id="site-import-cancel" label={t(imported() === undefined ? "cancel" : "close")}
          disabled={busy()} onPress={() => void close()} />
        <If when={!initial && !plan() && imported() === undefined}>
          <Action id="site-import-prepare" label={text("previewBackup")} primary disabled={busy() || !source()}
            onPress={() => void preview()} />
        </If>
        <If when={!!plan()?.count}>
          <Action id="site-import-confirm" label={text("confirmBackup")} primary disabled={busy()} onPress={() => void apply()} />
        </If>
      </View>
      <MessageLayer modal />
    </View>
  </Dialog>
}

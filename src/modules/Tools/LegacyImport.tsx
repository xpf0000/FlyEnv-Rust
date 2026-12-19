import { cleanup, reduceMotion, Scroll, signal, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { BackendError } from "../../bridge"
import { Action } from "../../components/UI"
import { registerMessages, t } from "../../lang"
import type { ToolClient } from "./Client"
import type { CustomTools, LegacyToolsPreview } from "./Wire"

registerMessages("legacyTools", {
  title: ["Import older tools", "导入旧版工具"],
  hint: ["Choose a copy of the older FlyEnv server/app.tools.json file.", "选择旧版 FlyEnv 的 server/app.tools.json 副本。"],
  choose: ["Choose app.tools.json…", "选择 app.tools.json…"],
  links: ["Custom links to add", "待添加的自定义链接"],
  favorites: ["Favorites to add", "待添加的收藏"],
  conflicts: ["Links with a different address already saved", "已有同 ID 且地址不同的链接"],
  apply: ["Import tools", "导入工具"],
  complete: ["Tools preferences imported", "工具偏好已导入"],
  noChanges: ["There are no new tools or favorites to import.", "副本中没有可新增的工具或收藏。"],
  invalid: ["Choose a valid original FlyEnv tools file.", "请选择有效的旧版 FlyEnv 工具文件。"],
  changed: ["The backup or current tools changed. Choose the backup again.", "副本或当前工具已变更，请重新选择副本。"],
})

const label = (key: string) => t("legacyTools." + key)
const prefix = "tools-import"

export function LegacyToolsImport(p: { client: ToolClient; disabled: boolean; builtInIds: string[]; onImported(snapshot: CustomTools): void }) {
  const open = signal(false)
  const busy = signal(false)
  const complete = signal(false)
  const path = signal("")
  const plan = signal<LegacyToolsPreview | undefined>(undefined)
  const error = signal("")
  let disposed = false
  cleanup(() => { disposed = true })

  async function run(action: () => Promise<void>) {
    if (disposed || busy()) return
    busy.set(true)
    error.set("")
    try {
      await action()
    } catch (cause) {
      if (disposed) return
      const code = cause instanceof BackendError ? cause.code : ""
      error.set(code === "legacyTools" ? label("invalid") : code === "importConflict" || code === "conflict"
        ? label("changed") : cause instanceof Error ? cause.message : String(cause))
    } finally {
      if (!disposed) busy.set(false)
    }
  }

  function choose() {
    return run(async () => {
      const picked = await FlyEnv.chooseConfigPath(path())
      if (!picked || disposed) return
      path.set(picked)
      plan.set(undefined)
      const preview = await p.client.specific("previewLegacyTools", { path: picked, builtInIds: p.builtInIds })
      if (!disposed) plan.set(preview)
    })
  }

  function apply() {
    return run(async () => {
      const current = plan()
      if (!current || (!current.links.length && !current.favorites)) return
      plan.set(undefined)
      const snapshot = await p.client.specific("applyLegacyTools", {
        path: path(), revision: current.revision, sourceRevision: current.sourceRevision, builtInIds: p.builtInIds,
      })
      p.onImported(snapshot)
      if (!disposed) complete.set(true)
    })
  }

  function close() {
    if (busy()) return
    open.set(false)
    complete.set(false)
    path.set("")
    plan.set(undefined)
    error.set("")
  }

  const hasChanges = () => !!(plan()?.links.length || plan()?.favorites)
  return <>
    <Action id={prefix} label={label("title")} disabled={p.disabled} onPress={() => open.set(true)} />
    <If when={open()}>
      <Dialog testID={prefix + "-dialog"} accessibilityLabel={label("title")}
        animation={reduceMotion() ? "none" : "fade"} backdropClass="bg-overlay"
        closeOnBackdropPress={false} closeOnEscape={!busy()}
        onOpenChange={({ open }) => { if (!open) close() }}
        class="m-auto rounded-lg border border-border bg-card p-4 shadow-lg"
        style={{ width: Math.min(580, windowSize().width - 36) }}>
        <View class="gap-4">
          <Text class="text-lg font-semibold text-foreground">{label("title")}</Text>
          <Scroll style={{ maxHeight: Math.max(160, windowSize().height - 170) }}>
            <View class="gap-3">
              <If when={complete()} else={<>
                <Text class="text-sm text-muted-foreground">{label("hint")}</Text>
                <If when={!!path()}><Text class="text-sm text-foreground">{path()}</Text></If>
                <View class="items-start">
                  <Action id={prefix + "-choose"} label={label("choose")} disabled={busy()} onPress={() => void choose()} />
                </View>
                <If when={!!plan()}>
                  <View testID={prefix + "-preview"} class="gap-1 rounded border border-border p-3">
                    <Text class="text-sm text-foreground">{label("links")} · {plan()?.links.length}</Text>
                    <Each of={plan()?.links ?? []} key={link => link.id}>
                      {link => <Text class="text-sm text-foreground">{link().label}</Text>}
                    </Each>
                    <Text class="text-sm text-foreground">{label("favorites")} · {plan()?.favorites}</Text>
                    <If when={!!plan()?.conflicts}>
                      <Text class="text-sm text-muted-foreground">{label("conflicts")} · {plan()?.conflicts}</Text>
                    </If>
                    <If when={!hasChanges()}>
                      <Text class="text-sm text-muted-foreground">{label("noChanges")}</Text>
                    </If>
                  </View>
                </If>
                <If when={!!error()}><Text testID={prefix + "-error"} class="text-sm text-destructive">{error()}</Text></If>
              </>}><Text testID={prefix + "-complete"} class="text-sm text-success">{label("complete")}</Text></If>
            </View>
          </Scroll>
          <View class="flex-row justify-end gap-2">
            <Action id={prefix + "-close"} label={t(complete() ? "close" : "cancel")} disabled={busy()} onPress={close} />
            <If when={hasChanges()}>
              <Action id={prefix + "-apply"} label={label("apply")} primary disabled={busy()} onPress={() => void apply()} />
            </If>
          </View>
        </View>
      </Dialog>
    </If>
  </>
}

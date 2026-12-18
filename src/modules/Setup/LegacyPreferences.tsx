import { cleanup, Scroll, signal, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { BackendError, request, type LegacyPreferenceApproval, type LegacyPreferencePreview, type LegacyPreferenceSource } from "../../bridge"
import { Action } from "../../components/UI/index"
import type { AppModules } from "../../core/AppModules"
import { locale, registerMessages, t } from "../../lang"
import { importLegacyPreferences } from "../../store/Preferences"

registerMessages("legacyPreferences", {
  title: ["Import preferences from older FlyEnv", "导入旧版 FlyEnv 偏好"],
  hint: ["Choose a copy of the older FlyEnv user.json. Preview the changes before applying them.", "选择旧版 FlyEnv 的 user.json 副本，查看待导入的偏好后再确认。"],
  choose: ["Choose user.json…", "选择 user.json…"],
  apply: ["Import preferences", "导入偏好"],
  restored: ["Preferences imported", "偏好已导入"],
  defaultValue: ["Default", "默认"],
  shown: ["Show", "显示"],
  hidden: ["Hide", "隐藏"],
  onboarding: ["The previous module setup is complete.", "旧版已完成模块引导。"],
  unsupportedLanguage: ["The original language is unavailable. The current language stays selected.", "当前版本没有旧版所用的语言，将沿用当前语言。"],
  invalidPreference: ["Some invalid settings were skipped.", "已跳过部分无效偏好。"],
  unsupportedModules: ["Some entries are for modules unavailable here.", "部分条目对应当前不可用的模块。"],
  existingVisibility: ["Your existing module visibility choices take precedence.", "保留当前已有的模块显隐选择。"],
  invalidFile: ["Choose a valid copy of FlyEnv user.json.", "请选择有效的 FlyEnv user.json 副本。"],
  duplicate: ["This backup was already imported.", "此副本已经导入。"],
  noChanges: ["There are no new supported settings to import.", "副本中没有可新增导入的偏好。"],
  conflict: ["The backup or current preferences changed. Preview the file again.", "备份或当前偏好已变更，请重新预览。"],
})

const strings = {
  locale: "language", theme: "theme", appFont: "setup.appFont", codeFont: "setup.codeFont",
  trayStyle: "setup.trayStyle", editorTheme: "setup.editorSettings", editorFontSize: "setup.fontSize",
  editorLineHeight: "setup.lineHeight",
}
const errors: Record<string, string> = {
  legacyPreferences: "invalidFile", alreadyImported: "duplicate", nothingToImport: "noChanges",
  importConflict: "conflict", staleImport: "conflict",
}
const label = (key: string) => t("legacyPreferences." + key)
const pathLabel = "legacy-preferences"

export function LegacyPreferences(p: { modules: AppModules; id: string; disabled?: boolean }) {
  const open = signal(false)
  const busy = signal(false)
  const complete = signal(false)
  const path = signal("")
  const plan = signal<LegacyPreferencePreview | undefined>(undefined)
  const error = signal("")
  let disposed = false

  const cancel = (token: string) =>
    request<boolean>("settings.cancelLegacyPreferences", { token } satisfies LegacyPreferenceApproval)
  cleanup(() => {
    disposed = true
    const token = plan()?.token
    if (token && !busy()) void cancel(token).catch(() => {})
  })

  async function run(action: () => Promise<void>) {
    if (disposed || busy()) return
    busy.set(true)
    error.set("")
    try {
      await action()
    } catch (cause) {
      if (disposed) return
      const key = cause instanceof BackendError ? errors[cause.code] : undefined
      error.set(key ? label(key) : cause instanceof Error ? cause.message : String(cause))
    } finally {
      if (!disposed) busy.set(false)
    }
  }

  function choose() {
    return run(async () => {
      const picked = await FlyEnv.chooseConfigPath(path())
      if (!picked || disposed) return
      path.set(picked)
      const next = await request<LegacyPreferencePreview>("settings.previewLegacyPreferences", {
        path: picked,
        modules: p.modules.all().filter(item => item.moduleType !== "settings").map(item => item.typeFlag),
      } satisfies LegacyPreferenceSource)
      if (disposed) await cancel(next.token)
      else plan.set(next)
    })
  }
  function close() {
    return run(async () => {
      const token = plan()?.token
      if (token) await cancel(token)
      if (disposed) return
      plan.set(undefined)
      path.set("")
      complete.set(false)
      open.set(false)
    })
  }
  function apply() {
    return run(async () => {
      const current = plan()
      if (!current) return
      plan.set(undefined)
      await importLegacyPreferences(current.token)
      if (!disposed) complete.set(true)
      await p.modules.visibility?.load(false)
    })
  }

  return <View>
    <Action id={p.id} label={label("title")} disabled={p.disabled} onPress={() => open.set(true)} />
    <If when={open()}>
      <Dialog testID={pathLabel + "-dialog"} accessibilityLabel={label("title")}
        backdropClass="bg-overlay" closeOnBackdropPress={false} closeOnEscape={!busy()}
        onOpenChange={({ open }) => { if (!open) void close() }}
        class="m-auto rounded-lg border border-border bg-card p-4 shadow-lg"
        style={{ width: Math.min(580, windowSize().width - 36) }}>
        <View class="gap-4">
          <Text class="text-lg font-semibold text-foreground">{label("title")}</Text>
          <Scroll style={{ maxHeight: Math.max(160, windowSize().height - 170) }}>
            <View class="gap-3">
              <If when={complete()} else={
                <>
                  <Text class="text-sm text-muted-foreground">{label("hint")}</Text>
                  <If when={!!path()}><Text testID={pathLabel + "-path"} class="text-sm text-foreground">{path()}</Text></If>
                  <If when={!plan()}>
                    <View class="items-start">
                      <Action id={pathLabel + "-choose"} label={label("choose")} disabled={busy()} onPress={() => void choose()} />
                    </View>
                  </If>
                </>
              }><Text testID={pathLabel + "-complete"} class="text-sm text-success">{label("restored")}</Text></If>
              <If when={!!plan()}>
                <View testID={pathLabel + "-preview"} class="gap-1 rounded border border-border p-3">
                  <Each of={plan()?.appearance ?? []} key={item => item.field}>
                    {item => <Text class="text-sm text-foreground">
                      {t(strings[item().field as keyof typeof strings] ?? item().field)} · {item().from || label("defaultValue")} → {item().to || label("defaultValue")}
                    </Text>}
                  </Each>
                  <Each of={plan()?.visibility ?? []} key={item => item.module}>
                    {item => <Text class="text-sm text-foreground">
                      {p.modules.get(item().module)?.label[locale() === "zh-CN" ? "zh" : "en"] ?? item().module} · {label(item().visible ? "shown" : "hidden")}
                    </Text>}
                  </Each>
                  <If when={!!plan()?.completesOnboarding}>
                    <Text class="text-sm text-foreground">{label("onboarding")}</Text>
                  </If>
                </View>
                <Each of={plan()?.warnings ?? []}>
                  {warning => <Text class="text-sm text-muted-foreground">{label(warning())}</Text>}
                </Each>
              </If>
              <If when={!!error()}>
                <Text testID={pathLabel + "-error"} class="text-sm text-destructive">{error()}</Text>
              </If>
            </View>
          </Scroll>
          <View class="flex-row justify-end gap-2">
            <Action id={pathLabel + "-cancel"} label={t(complete() ? "close" : "cancel")}
              disabled={busy()} onPress={() => void close()} />
            <If when={!!plan()}>
              <Action id={pathLabel + "-apply"} label={label("apply")} primary disabled={busy()}
                onPress={() => void apply()} />
            </If>
          </View>
        </View>
      </Dialog>
    </If>
  </View>
}

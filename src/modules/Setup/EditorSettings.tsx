import { cleanup, computed, Scroll, signal, Text, View } from "nsh"
import { Combobox, Editor, Input, type EditorRef } from "nsh/base"
import { request, type FontFamilies, type EditorTheme } from "../../bridge"
import { editorLook, font, Segments, Tip } from "../../components/UI"
import { visibleIni } from "../../components/Log/VisibleIni"
import { LogOverview } from "../../components/Log/Overview"
import { fail } from "../../core/Notification"
import { t } from "../../lang/index"
import { editorFamily, editorSize } from "../../store/Editor"
import { editorConfig, saveSettings, settings } from "../../store/Preferences"

const example = `ServerRoot "/usr/local/Cellar/apache@2.4.46/2.4.46"
# Change this to Listen on specific IP addresses as shown below to
# prevent Apache from glomming onto all bound IP addresses.
#
#Listen 12.34.56.78:80
#Listen 8080`
const defaults = {
  appFont: '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif',
  codeFont: 'Menlo, Monaco, "Courier New", monospace',
}
const themes: EditorTheme[] = ["vs-dark", "vs-light", "hc-black", "hc-light", "auto"]
const title = "text-[15px] font-semibold text-foreground"
const card = "rounded-lg bg-border/65 dark:bg-muted px-5"
const label = "w-[130px] text-sm text-foreground"

function FontPicker(p: { field: keyof typeof defaults; items: { value: string; title: string }[] }) {
  const selected = () => settings()[p.field] || ""
  const name = () => t("setup." + p.field)
  return (
    <View class="flex-1 min-w-0">
      <View class="h-[42px] px-2.5 flex-row items-center gap-1">
        <Text class={title}>{name()}</Text>
        <View class="size-3.5 rounded-full border border-foreground items-center justify-center" tooltip={<Tip text={t("setup." + p.field + "Tips")} />}>
          <Text class="text-xs text-foreground">?</Text>
        </View>
      </View>
      <View class={card + " py-[30px]"}>
        <Combobox testID={"settings-" + p.field} inputTestID={"settings-" + p.field + "-filter"}
          accessibilityLabel={name()} items={p.items} value={selected() ? [selected()] : []}
          placeholder={p.field === "appFont" ? '-apple-system, BlinkMacSystemFont, "Segoe UI", …' : defaults.codeFont} cleanable clearButtonAccessibilityLabel={t("clear")}
          class="h-8 flex-row items-center gap-2 rounded border border-input bg-onboarding-card px-3"
          empty={<Text class="p-3 text-sm text-muted-foreground">{t("noResults")}</Text>}
          inputClass="flex-1 min-w-0 text-sm text-foreground" listClass="max-h-[320px]"
          popupClass="rounded-md border border-border bg-popover p-1"
          itemClass="rounded px-3 py-2 focus:bg-accent selected:bg-selected"
          triggerButton={<Text class="text-muted-foreground">⌄</Text>}
          renderItem={item => (
            <View class="flex-row items-center gap-4">
              <Text class={font + " flex-1 min-w-0"} style={{ fontFamily: item.value || defaults[p.field], numberOfLines: 1 }}>{item.title}</Text>
              <Text class={font + " w-20 text-center opacity-80"} style={{ fontFamily: item.value || defaults[p.field], numberOfLines: 1 }}>AaBbCc</Text>
              <Text class={font + " w-20 text-right opacity-80"} style={{ fontFamily: item.value || defaults[p.field], numberOfLines: 1 }}>{t("setup.fontName")}</Text>
            </View>
          )}
          onChange={({ value }) => void saveSettings({ [p.field]: value[0] ?? "" }).catch(fail)}
        />
      </View>
    </View>
  )
}

function NumberField(p: { field: "fontSize" | "lineHeight" }) {
  const draft = signal<string | null>(null)
  let revision = 0
  let mounted = true
  cleanup(() => { mounted = false })
  const update = (value: string) => {
    draft.set(value)
    const current = ++revision
    if (!/^[+-]?(?:\d+|\d*\.\d+)(?:e[+-]?\d+)?$/i.test(value) || !Number.isFinite(Number(value))) return
    void saveSettings({ editorConfig: { [p.field]: Number(value) } }).catch(error => {
      if (mounted && revision === current) draft.set(null)
      fail(error)
    })
  }
  return (
    <View class="flex-row items-center">
      <Text class={label}>{t("setup." + p.field)}</Text>
      <Input testID={"settings-" + p.field} accessibilityLabel={t("setup." + p.field)}
        value={draft() ?? String(editorConfig()[p.field])} onChange={({ value }) => update(value)}
        onBlur={() => draft.set(null)} onSubmit={() => draft.set(null)}
        class="flex-1 h-[30px] px-3 rounded border border-input bg-onboarding-card text-sm text-foreground focus:border-primary" />
    </View>
  )
}

export default function EditorSettings() {
  let mounted = true
  cleanup(() => { mounted = false })
  const families = signal<string[]>([])
  const items = computed(() => [{ value: "", title: "Default" },
    ...families().map(value => ({ value, title: value }))])
  void request<FontFamilies>("settings.fontFamilies").then(result => {
    if (mounted) families.set(result.families)
  }).catch(error => { if (mounted) fail(error) })
  const text = signal(example)
  const editorWidth = signal(0)
  const scroll = signal({ top: 0, viewport: 0, total: 0 })
  let left = 0
  let editor!: EditorRef
  const { lines, visible, colors, update: readVisible } = visibleIni(text, () => editor)
  return (
    <Scroll testID="settings-ui" class="flex-1 min-h-0">
      <View class="pt-[36px]">
        <View class="flex-row gap-[30px]">
          <FontPicker field="appFont" items={items()} />
          <FontPicker field="codeFont" items={items()} />
        </View>
        <View class="mt-5 h-[51px] justify-center px-2.5">
          <Text class={title}>{t("setup.editorSettings")}</Text>
        </View>
        <View class={card + " pt-5 pb-[49px] gap-5"}>
          <View class="flex-row items-center">
            <Text class={label}>{t("theme")}</Text>
            <Segments joined id="settings-editor-theme" value={editorConfig().theme}
              items={themes.map(value => ({ value, title: value === "auto" ? t("setup.auto") : value }))}
              onChange={value => void saveSettings({ editorConfig: { theme: value as EditorTheme } }).catch(fail)} />
          </View>
          <NumberField field="fontSize" />
          <NumberField field="lineHeight" />
        </View>
        <View class="mt-5 h-[240px] flex-row overflow-hidden" onLayout={({ bounds }) => {
          editorWidth.set(bounds.size.width)
          void readVisible()
        }}>
          <Editor testID="settings-editor-preview" accessibilityLabel={t("setup.editorSettings")}
            {...editorLook} fontFamily={editorFamily()} fontSize={editorSize().fontSize}
            lineHeight={editorSize().lineHeight} value={text()} onChange={({ value }) => text.set(value)}
            language="ini" scrollBeyondLastLine={false} lineNumbers ref={editor}
            highlighting={false} decorations={colors()} onScroll={({ offset, size, contentSize }) => {
              left = offset.x
              scroll.set({ top: offset.y, viewport: size.height, total: contentSize.height })
              void readVisible()
            }} />
          <LogOverview editorWidth={editorWidth()} fontSize={editorSize().fontSize}
            lines={lines()} first={visible().start.line} scroll={scroll()}
            scrollTo={top => editor?.setScrollOffset({ x: left, y: top })}
            jump={line => editor?.revealPosition({ line, column: 0 }, true)} />
        </View>
      </View>
    </Scroll>
  )
}

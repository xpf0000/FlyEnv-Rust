import { cleanup, computed, signal, Text, View, type JSX } from "nsh"
import { Combobox, Editor } from "nsh/base"
import { editorLook } from "../../components/UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { editorFamily, editorSize } from "../../store/Editor"
import presets from "../../../contracts/site-rewrites.json"
import { siteText as text } from "./lang"
import type { RemoveSite, RewriteFile, RewriteFiles, RewriteWatch } from "./Wire"

export interface RewriteSource {
  watch(request: RewriteWatch): Promise<RewriteFiles>
  read(path: string): Promise<string>
}

const defaults = Object.entries(presets).map(([title, content]) => ({title, content, value: "builtin/" + title}))

export function SiteRewrite(p: {
  source?: RewriteSource
  site?: RemoveSite
  value: string
  disabled: boolean
  change(value: string): void
  observed(stamp: string): void
  folder?: () => JSX.Element
}) {
  // Selection identity is a file, not its body. Several presets have
  // identical text, and an existing draft starts with no selection.
  const selected = signal<string[]>([])
  const expanded = signal(false)
  const files = signal<(RewriteFile & {title:string})[]>([])
  const options = computed(() => {
    const grouped = files().length > 0
    const custom = files().map(item => ({value:"custom/" + item.path, title:item.title, group:text("rewriteCustom")}))
    return [...custom, ...defaults.map(({value,title}) => ({
      value, title, group: grouped ? text("rewriteDefault") : null,
    }))]
  })
  let serial = 0
  let initial = true
  let mounted = true
  let stamp: string | undefined
  let catalog: string | undefined
  // A newly created exchange file starts at the last committed rule. It must
  // not replace a selection, typing or Clear, even on a later polling cycle.
  let synced = p.value
  let timer: ReturnType<typeof setTimeout> | undefined
  let reading = false
  let readError = false
  cleanup(() => {
    mounted = false
    serial++
    if (timer !== undefined) clearTimeout(timer)
  })

  function change(value: string) {
    if (!mounted || p.disabled || p.value === value) return
    serial++
    reading = false
    p.change(value)
  }

  async function choose(key: string) {
    if (!key || p.disabled) return
    const id = ++serial
    const previous = p.value
    const builtin = defaults.find(option => option.value === key)
    selected.set([key])
    reading = true
    try {
      const body = builtin ? builtin.content : await p.source?.read(key.slice("custom/".length))
      if (mounted && !p.disabled && serial === id && previous === p.value && body !== undefined) change(body)
    } catch (error) {
      if (mounted && serial === id) fail(error)
    } finally {
      if (serial === id) reading = false
    }
  }

  function update(items: RewriteFile[]) {
    const previous = files()
    if (items.length !== previous.length || items.some((item,index) =>
        item.path !== previous[index].path || item.stamp !== previous[index].stamp)) {
      const byPath = new Map(previous.map(item => [item.path, item]))
      files.set(items.map(item => {
        const old = byPath.get(item.path)
        if (old?.stamp === item.stamp) return old
        // Host/Edit/rewrite.ts uses the initial name up to the first dot.
        // Directory change notifications use the basename including extension.
        const title = initial ? item.path.split(".")[0] : item.path.split("/").pop()!
        return {...item, title}
      }))
    }
    initial = false
  }

  // The drawer owns a single outstanding read. Watch only while mounted.
  // Rust rechecks the original ID and revision before reading an editor file.
  async function refresh() {
    if (!p.source || !mounted) return
    const pending = serial
    const previous = p.value
    try {
      const next = await p.source.watch({site:p.site, known:stamp, catalog})
      if (!mounted) return
      readError = false
      if (next.templates) update(next.templates)
      catalog = next.catalog
      if (p.disabled || reading || pending !== serial || previous !== p.value) return
      stamp = next.stamp
      if (p.value !== synced) return
      if (next.content !== null) {
        synced = next.content
        change(next.content)
      }
      p.observed(next.stamp)
    } catch (error) {
      if (mounted && !readError) fail(error)
      readError = true
    } finally {
      if (mounted) timer = setTimeout(refresh, 1000)
    }
  }
  void refresh()

  return <View class="rounded-lg bg-form-panel p-5">
    <View class="flex-row items-center gap-3">
      <View class="min-w-0 flex-1">
        <Combobox testID="site-template" inputTestID="site-template-filter"
          accessibilityLabel={text("formCommonTemplates")} placeholder={expanded() ? text("formCommonTemplates") : undefined}
          value={selected()} items={options()} disabled={p.disabled} cleanable={false}
          class="h-8 flex-row items-center justify-between gap-2 rounded border border-form-border bg-site-control px-3 disabled:opacity-50"
          inputClass="min-w-0 flex-1 text-sm text-foreground placeholder:text-disabled"
          popupClass="rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md"
          listClass="max-h-[274px]" offset={12}
          itemClass="h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
          groupClass="h-[30px] justify-center px-5 text-xs text-muted-foreground"
          empty={<Text class="p-3 text-sm text-muted-foreground">{t("noResults")}</Text>}
          triggerButton={<View class={"size-[7px] rotate-45 border-disabled " +
            (expanded() ? "mt-1 border-t border-l" : "mb-1 border-b border-r")} />}
          onOpenChange={event => expanded.set(event.open)}
          onChange={event => void choose(event.value[0])} />
        <If when={!expanded() && !selected().length}>
          <View class="pointer-events-none absolute inset-0 justify-center px-[13px]">
            <Text testID="site-template-placeholder" class="text-sm text-disabled">{text("formCommonTemplates")}</Text>
          </View>
        </If>
      </View>
      {p.folder?.()}
    </View>
    <View class="h-[200px] mt-5 rounded-lg border border-form-line overflow-hidden bg-transparent py-2">
      <Editor testID="site-rewrite" value={p.value} readOnly={p.disabled}
        onChange={({value}) => change(value)} language="ini" lineNumbers={false} softWrap={false}
        folding={false} activeLine={false} indentGuides={false}
        class="flex-1 min-h-0 bg-transparent text-foreground"
        classes={{...editorLook.classes,content:"bg-transparent",gutter:"bg-transparent",line:"text-foreground"}}
        fontFamily={editorFamily()} fontSize={editorSize().fontSize} lineHeight={editorSize().lineHeight} />
    </View>
  </View>
}

import { cleanup, computed, effect, reduceMotion, Scroll, signal, Text, View, windowSize } from "nsh"
import { Accordion, AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger, Button } from "nsh/base"
import { fail } from "../../core/Notification"
import { Check, ChoiceField, Glyph, faint, font, Field, outline, Tip } from "../UI/index"
import { t } from "../../lang/index"
import type { DocumentController } from "../../core/Module/DocumentController"
interface Entry { value: string; complex: boolean }

interface FieldsProps<K extends string> {
  document: DocumentController
  setValid(valid: boolean): void
  names: readonly K[]
  groups?: readonly { title: string; names: readonly K[] }[]
  defaults: Record<K, string>
  inspect(text: string): { entries: ReadonlyMap<K, Entry>; insertion?: number }
  edit(text: string, name: K, value: string | null): string
  hint(name: K): string
  choices?: Partial<Record<K, {value: string; title: string}[]>>
  drawer?: boolean
  userFile?: boolean
  blankPlaceholder?: boolean
  file?: { names: ReadonlySet<K>; choose(current: string): Promise<string | null> }
  masked?: K
}

const disabledValues = new WeakMap<object, Partial<Record<string, string>>>()

export function CommonFields<K extends string>(p: FieldsProps<K>) {
  const parsed = computed(() => p.inspect(p.document.draft()))
  const editable = () => (parsed().insertion ?? 0) >= 0
  const width = signal(0)
  const columns = () => {
    const w = windowSize().width
    return w >= 1536 ? 5 : w >= 1280 ? 4 : w >= 1024 ? 3 : 2
  }
  const cardWidth = () => Math.floor((width() - 16 * (columns() - 1)) / columns())
  // Incomplete text is local to this form. Only complete edits enter the shared draft.
  const pending = signal<{ session: object; values: Partial<Record<K, string>> }>({
    session: p.document.editSession(),
    values: {},
  })
  const incomplete = (): Partial<Record<K, string>> => (pending().session === p.document.editSession() ? pending().values : {})
  effect(() => p.setValid(Object.keys(incomplete()).length === 0))
  const setPending = (name: K, text?: string) => {
    const values = { ...incomplete() }
    if (text === undefined) delete values[name]
    else values[name] = text
    pending.set({ session: p.document.editSession(), values })
  }
  const value = (name: K) =>
    incomplete()[name] ??
    parsed().entries.get(name)?.value ??
    disabledValues.get(p.document.editSession())?.[name] ??
    p.defaults[name]
  const readOnly = (name: K) =>
    p.document.loading() || !editable() || !!parsed().entries.get(name)?.complex
  const toggle = (name: K, enabled: boolean) => {
    const session = p.document.editSession()
    if (readOnly(name)) return
    setPending(name)
    if (!enabled)
      disabledValues.set(session, { ...disabledValues.get(session), [name]: value(name) })
    p.document.draft.set(p.edit(p.document.draft(), name, enabled ? value(name) : null))
  }
  const change = (name: K, v: string) => {
    if (readOnly(name) || !parsed().entries.has(name)) return
    const before = p.document.draft()
    const next = p.edit(before, name, v)
    setPending(name, next === before && v !== parsed().entries.get(name)?.value ? v : undefined)
    p.document.draft.set(next)
  }
  let alive = true
  cleanup(() => { alive = false })
  const choosing = signal(false)
  const browse = async (name: K) => {
    if (!p.file?.names.has(name) || choosing() || readOnly(name)) return
    const session = p.document.editSession(), before = value(name)
    choosing.set(true)
    try {
      const path = await p.file.choose(before)
      if (path && alive && session === p.document.editSession() && value(name) === before) change(name, path)
    } catch (cause) {
      if (alive) fail(cause)
    } finally {
      if (alive) choosing.set(false)
    }
  }
  const expanded = signal(p.groups?.map(group => group.title) ?? [])
  const grid = (names: readonly K[]) => (
    <View
      class={"flex-row flex-wrap gap-4" + (p.groups ? " pb-[25px]" : "")}
      onLayout={({ bounds }) => width.set(bounds.size.width)}
    >
      <Each of={names} key={(name) => name}>
        {(name) => (
          <View class={outline + (p.drawer || p.userFile ? " min-w-0 shadow-md" : " min-w-0")} style={{ width: Math.max(1, cardWidth()) }}>
            <View class={"flex-row items-center justify-between gap-1 border-b border-border " +
              (p.userFile ? "px-3 h-[61px]" : p.drawer ? "px-5 h-[69px]" : "px-3 min-h-[60px]")}>
              <Check drawer={p.drawer} compact={p.userFile}
                label={name()}
                checked={parsed().entries.has(name())}
                disabled={readOnly(name())}
                onChange={(on) => toggle(name(), on)}
              />
              <View focusable accessibilityLabel={p.hint(name())}
                tooltip={<Tip fileTool text={p.hint(name())} />} class="opacity-70">
                <Glyph name="Question" size={15} />
              </View>
            </View>
            <View class="p-5">
              <If
                when={!!p.choices?.[name()]}
                else={
                  <View class="flex-row h-8">
                    <Field
                      id={"common-" + name()}
                      masked={p.masked === name()}
                      label={name()}
                      placeholder={p.blankPlaceholder ? "" : name()}
                      value={value(name())}
                      disabled={readOnly(name()) || !parsed().entries.has(name())}
                      onChange={(v) => change(name(), v)}
                    />
                    <If when={!!p.file?.names.has(name())}>
                      <Button testID={"common-browse-" + name()} accessibilityLabel={t("open") + " " + name()}
                        disabled={choosing() || readOnly(name()) || !parsed().entries.has(name())}
                        onPress={() => void browse(name())}
                        class="h-8 w-[46px] items-center justify-center rounded-r border border-input bg-form-nav disabled:opacity-50">
                        <Glyph name="folder" size={14} />
                      </Button>
                    </If>
                  </View>
                }
              >
                <ChoiceField drawer={p.drawer} dropdown={p.userFile}
                  id={"common-" + name()}
                  label={name()}
                  fill
                  items={p.choices?.[name()] ?? []}
                  disabled={readOnly(name()) || !parsed().entries.has(name())}
                  value={value(name())}
                  onChange={(v) => change(name(), v)}
                />
              </If>
              <If
                when={
                  !!parsed().entries.get(name())?.complex || incomplete()[name()] !== undefined
                }
              >
                <Text class={faint}>
                  {t(
                    incomplete()[name()] === undefined
                      ? "commonReadOnly"
                      : "commonInvalid",
                  )}
                </Text>
              </If>
            </View>
          </View>
        )}
      </Each>
    </View>
  )
  return (
    <Scroll class="flex-1">
      <View class={p.drawer ? "p-2" : "p-6 gap-3"}>
        <If when={!editable()}>
          <Text class={faint}>{t("commonReadOnly")}</Text>
        </If>
        <If when={!!p.groups} else={grid(p.names)}>
          <Accordion multiple value={expanded()} onChange={({ value }) => expanded.set(value)}>
            <Each of={p.groups ?? []} key={group => group.title}>{group =>
              <AccordionItem value={group().title} class="border-t border-border">
                <AccordionHeader>
                  <AccordionTrigger testID={"common-group-" + group().title}
                    class="h-12 flex-row items-center justify-between focus-visible:ring-2 focus-visible:ring-ring">
                    <Text class={font}>{group().title}</Text>
                    <View class={"mr-1.5 size-[7px] rotate-45 border-disabled border-r " +
                      (expanded().includes(group().title) ? "border-b" : "border-t")} />
                  </AccordionTrigger>
                </AccordionHeader>
                <AccordionPanel reveal={!reduceMotion()} keepMounted accessibilityLabel={group().title}>
                  {grid(group().names)}
                </AccordionPanel>
              </AccordionItem>
            }</Each>
          </Accordion>
        </If>
      </View>
    </Scroll>
  )
}

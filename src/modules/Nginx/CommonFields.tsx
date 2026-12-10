import { computed, effect, Scroll, signal, Text, View, windowSize } from "nsh"
import { Check, ChoiceField, faint, Field, outline, Tip } from "../../components/UI/index"
import { t } from "../../lang/index"
import type { DocumentController } from "../../core/Module/DocumentController"
import { defaults, editDirective, inspect, names, type Directive } from "./CommonDirectives"

const disabledValues = new WeakMap<object, Partial<Record<Directive, string>>>()

export function CommonFields(p: { document: DocumentController; setValid(valid: boolean): void }) {
  const parsed = computed(() => inspect(p.document.draft()))
  const width = signal(0)
  const columns = () => {
    const w = windowSize().width
    return w >= 1536 ? 5 : w >= 1280 ? 4 : w >= 1024 ? 3 : 2
  }
  const cardWidth = () => Math.floor((width() - 16 * (columns() - 1)) / columns())
  // Incomplete text is local to this form. Only complete edits enter the shared draft.
  const pending = signal<{ session: object; values: Partial<Record<Directive, string>> }>({
    session: p.document.editSession(),
    values: {},
  })
  const incomplete = () => (pending().session === p.document.editSession() ? pending().values : {})
  effect(() => p.setValid(Object.keys(incomplete()).length === 0))
  const setPending = (name: Directive, text?: string) => {
    const values = { ...incomplete() }
    if (text === undefined) delete values[name]
    else values[name] = text
    pending.set({ session: p.document.editSession(), values })
  }
  const value = (name: Directive) =>
    incomplete()[name] ??
    parsed().entries.get(name)?.value ??
    disabledValues.get(p.document.editSession())?.[name] ??
    defaults[name]
  const readOnly = (name: Directive) =>
    p.document.loading() || parsed().insertion < 0 || !!parsed().entries.get(name)?.complex
  const toggle = (name: Directive, enabled: boolean) => {
    const session = p.document.editSession()
    if (readOnly(name)) return
    setPending(name)
    if (!enabled)
      disabledValues.set(session, { ...disabledValues.get(session), [name]: value(name) })
    p.document.draft.set(editDirective(p.document.draft(), name, enabled ? value(name) : null))
  }
  const change = (name: Directive, v: string) => {
    if (readOnly(name) || !parsed().entries.has(name)) return
    const before = p.document.draft()
    const next = editDirective(before, name, v)
    setPending(name, next === before && v !== parsed().entries.get(name)?.value ? v : undefined)
    p.document.draft.set(next)
  }
  return (
    <Scroll class="flex-1">
      <View class="p-4 gap-3">
        <If when={parsed().insertion < 0}>
          <Text class={faint}>{t("nginx.commonReadOnly")}</Text>
        </If>
        <View
          class="flex-row flex-wrap gap-4"
          onLayout={({ bounds }) => width.set(bounds.size.width)}
        >
          <Each of={names} key={(name) => name}>
            {(name) => (
              <View class={outline + " min-w-0"} style={{ width: Math.max(1, cardWidth()) }}>
                <View class="flex-row items-center justify-between gap-1 px-3 py-2 border-b border-border">
                  <Check
                    label={name()}
                    checked={parsed().entries.has(name())}
                    disabled={readOnly(name())}
                    onChange={(on) => toggle(name(), on)}
                  />
                  <Text
                    focusable
                    accessibilityLabel={t("nginx.tip_" + name())}
                    tooltip={<Tip text={t("nginx.tip_" + name())} />}
                    class={faint}
                  >
                    ⓘ
                  </Text>
                </View>
                <View class="p-3">
                  <If
                    when={name() === "gzip"}
                    else={
                      <Field
                        id={"common-" + name()}
                        placeholder={name()}
                        value={value(name())}
                        disabled={readOnly(name()) || !parsed().entries.has(name())}
                        onChange={(v) => change(name(), v)}
                      />
                    }
                  >
                    <ChoiceField
                      id="common-gzip"
                      label="gzip"
                      fill
                      items={[
                        { value: "off", title: "off" },
                        { value: "on", title: "on" },
                      ]}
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
                          ? "nginx.commonReadOnly"
                          : "nginx.commonInvalid",
                      )}
                    </Text>
                  </If>
                </View>
              </View>
            )}
          </Each>
        </View>
      </View>
    </Scroll>
  )
}

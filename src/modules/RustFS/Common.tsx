import { FlyEnv } from "flyenv-native"
import { cleanup, computed, Scroll, signal, Text, View, windowSize } from "nsh"
import { Accordion, AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger, Button, Input } from "nsh/base"
import { Check, ChoiceField, font, Glyph, outline, Tip } from "../../components/UI"
import type { DocumentController } from "../../core/Module/DocumentController"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { editField, fields, groups, inspectFields } from "./ConfigFields"

const disabledValues = new WeakMap<object, Map<string, string>>()

export function Common(p: { document: DocumentController }) {
  const openGroups = signal<string[]>([...groups])
  const width = signal(0)
  const columns = () => {
    const w = windowSize().width
    return w >= 1536 ? 5 : w >= 1280 ? 4 : w >= 1024 ? 3 : 2
  }
  const cardWidth = () => Math.max(1, Math.floor((width() - 16 * (columns() - 1)) / columns()))
  const entries = computed(() => inspectFields(p.document.draft()))
  const disabledValue = (key: string) => disabledValues.get(p.document.editSession())?.get(key)
  const unavailable = () => p.document.loading() || p.document.saving()
  const choosing = signal("")
  let alive = true
  cleanup(() => { alive = false })

  const change = (key: string, value: string) => {
    if (!unavailable() && entries().has(key)) p.document.draft.set(editField(p.document.draft(), key, value))
  }
  const toggle = (key: string, enabled: boolean, value: string) => {
    if (unavailable()) return
    if (!enabled) {
      const session = p.document.editSession()
      const saved = disabledValues.get(session) ?? new Map<string, string>()
      saved.set(key, value)
      disabledValues.set(session, saved)
    }
    p.document.draft.set(editField(p.document.draft(), key, enabled ? value : null))
  }
  const browse = async (key: string, kind: "file" | "directory") => {
    const before = entries().get(key)
    if (before === undefined || unavailable() || choosing()) return
    const session = p.document.editSession()
    choosing.set(key)
    try {
      const path = await (kind === "directory" ? FlyEnv.chooseConfigDirectory(before) : FlyEnv.chooseConfigPath(before))
      if (path && alive && session === p.document.editSession() && entries().get(key) === before) change(key, path)
    } catch (error) {
      if (alive) fail(error)
    } finally {
      if (alive) choosing.set("")
    }
  }

  return <View class="flex-1 min-h-0 p-6">
    <Scroll testID="rustfs-common-fields" class="flex-1 min-h-0">
      <Accordion multiple value={openGroups()} onChange={({ value }) => openGroups.set(value)}
        onLayout={({ bounds }) => width.set(bounds.size.width)}>
        <Each of={groups} key={group => group}>{group =>
          <AccordionItem value={group()} class="border-t border-border">
            <AccordionHeader>
              <AccordionTrigger testID={"rustfs-group-" + group()} class="h-12 flex-row items-center justify-between focus-visible:ring-2 focus-visible:ring-ring">
                <Text class={font}>{group()}</Text>
                <View class={"mr-1.5 size-[7px] rotate-45 border-disabled " +
                  (openGroups().includes(group()) ? "mt-1 border-b border-r" : "mt-1 border-t border-r")} />
              </AccordionTrigger>
            </AccordionHeader>
            <AccordionPanel reveal keepMounted accessibilityLabel={group()}>
              <View class="flex-row flex-wrap gap-4 pb-[25px]">
                <Each of={fields.filter(field => field.group === group())} key={field => field.key}>{field => {
                  const key = field().key
                  const value = () => entries().get(key) ?? disabledValue(key) ?? field().value
                  const enabled = () => entries().has(key)
                  const disabled = () => unavailable() || !enabled()
                  const tip = () => t("rustfs." + key)
                  return <View class={outline + " min-w-0 h-[135px] shadow-md"} style={{ width: cardWidth() }}>
                    <View class={"h-[61px] flex-row items-center justify-between border-b border-border " +
                      (key.length >= 22 && cardWidth() < 270 ? "px-2 gap-1" : "px-3 gap-2")}>
                      <Check compact label={key} checked={enabled()} disabled={unavailable()}
                        onChange={on => toggle(key, on, value())} />
                      <View focusable accessibilityLabel={tip()} class="shrink-0 opacity-70" tooltip={<Tip text={tip()} fileTool />}>
                        <Glyph name="Question" size={15} />
                      </View>
                    </View>
                    <View class="p-5">
                      <If when={!!field().options} else={
                        <View class="flex-row h-8">
                          <Input testID={"rustfs-common-" + key} accessibilityLabel={key} value={value()}
                            disabled={disabled()} autoCorrect={false} autoCapitalize="none"
                            class="h-8 min-w-0 flex-1 rounded-md border border-input bg-card px-2 text-sm text-foreground focus:border-primary disabled:bg-muted disabled:text-muted-foreground dark:disabled:bg-[#323434]"
                            onChange={({ value: next }) => change(key, next)} />
                          <If when={!!field().browse}>
                            <Button testID={"rustfs-browse-" + key} accessibilityLabel={t("open") + " " + key}
                              class="h-8 w-[46px] items-center justify-center rounded-r border border-input bg-form-nav disabled:opacity-50"
                              disabled={disabled() || !!choosing()} onPress={() => void browse(key, field().browse!)}>
                              <Glyph name="folder" size={14} />
                            </Button>
                          </If>
                        </View>
                      }>
                        <ChoiceField dropdown fill id={"rustfs-common-" + key} label={key} value={value()}
                          items={field().options?.map(value => ({ value, title: value })) ?? []}
                          disabled={disabled()} onChange={next => change(key, next)} />
                      </If>
                    </View>
                  </View>
                }}</Each>
              </View>
            </AccordionPanel>
          </AccordionItem>
        }</Each>
      </Accordion>
    </Scroll>
  </View>
}

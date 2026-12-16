import { cleanup, Clipboard, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX } from "nsh"
import {
  Accordion,
  AccordionHeader,
  AccordionItem,
  AccordionPanel,
  AccordionTrigger,
  Dialog,
} from "nsh/base"
import { Empty } from "../Empty"
import { Action, Check, IconButton, outline } from "../../../components/UI"
import { notify } from "../../../core/Notification"
import { locale, t } from "../../../lang"
import { label } from "../lang"
import { categories, recipes, type ModuleName } from "./Catalog"
import { BaseFields, ServiceFields } from "./Fields"
import {
  createForms,
  generate,
  validate,
  type Base,
  type Form,
  type Forms,
  type BuilderApi,
} from "./Model"

function Panel(p: { id: string; value: string; title: string; children: JSX.Element }) {
  return (
    <AccordionItem value={p.value} class="border-b border-border">
      <AccordionHeader>
        <AccordionTrigger
          testID={p.id}
          accessibilityLabel={p.title}
          class="group h-12 flex-row items-center justify-between pr-[11px] hover:bg-muted active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring"
        >
          <Text class="text-[13px] font-medium text-foreground">{p.title}</Text>
          <View
            class={
              "size-[7px] border-t border-r border-foreground rotate-45 group-aria-expanded:rotate-[135deg]" +
              (reduceMotion() ? "" : " transition-transform")
            }
          />
        </AccordionTrigger>
      </AccordionHeader>
      <AccordionPanel reveal={!reduceMotion()} accessibilityLabel={p.title}>
        {p.children}
      </AccordionPanel>
    </AccordionItem>
  )
}

function Modal(p: {
  title: string
  id: string
  close: () => void
  busy?: boolean
  children: JSX.Element
}) {
  return (
    <Dialog
      testID={p.id}
      accessibilityLabel={p.title}
      backdropClass="bg-black/50"
      animation={reduceMotion() ? "none" : "fade"}
      class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg"
      style={{ width: 750, height: windowSize().height * 0.75, marginTop: windowSize().height * 0.15 }}
      closeOnBackdropPress={p.id === "compose-preview"}
      closeOnEscape={!p.busy}
      onOpenChange={(e) => {
        if (!e.open) p.close()
      }}
    >
      <View class="h-[41.5px] flex-row justify-between">
        <Text class="text-lg text-foreground">{p.title}</Text>
        <IconButton
          name="close"
          id={p.id + "-close"}
          size={13}
          label={label("common.action.close")}
          disabled={p.busy}
          onPress={p.close}
        />
      </View>
      {p.children}
    </Dialog>
  )
}

function Preview(p: { yaml: string; close: () => void }) {
  const copied = signal("")
  async function copy() {
    try {
      const result = await Clipboard.writeText(p.yaml)
      copied.set(result === "failed" ? t("clipboardError") : label("base.copySuccess"))
    } catch {
      copied.set(t("clipboardError"))
    }
  }
  return (
    <Modal id="compose-preview" title="Docker Compose" close={p.close}>
      <Scroll class="flex-1 min-h-0 rounded bg-dropdown-focus">
        <Scroll horizontal>
          <Text testID="compose-yaml" class="p-4 font-mono text-sm text-dialog-foreground">
            {p.yaml}
          </Text>
        </Scroll>
      </Scroll>
      <View class="mt-4 flex-row items-center justify-end gap-3">
        <Text accessibilityLiveRegion="polite" class="text-sm text-dialog-foreground">
          {copied()}
        </Text>
        <Action id="compose-preview-dismiss" label={label("common.action.close")} onPress={p.close} />
        <Action
          primary
          id="compose-preview-copy"
          label={label("common.action.copy")}
          onPress={() => void copy()}
        />
      </View>
    </Modal>
  )
}

// The original singleton retains drafts when the dialog reopens. Keep these
// in the owning Podman session only, without persisting environment values.
const drafts = new WeakMap<BuilderApi, { base: Base; forms: Forms }>()

export function ComposeBuilder(p: { api: BuilderApi; close: () => void }) {
  const api = p.api
  const draft = drafts.get(api)
  const base = signal<Base>(draft?.base ?? { name: "", dir: "", flag: "", comment: "", mirror: "" })
  const forms = signal<Forms>(draft?.forms ?? createForms())
  const selected = signal<ModuleName[]>([])
  const expanded = signal<string[]>([])
  const groups = signal<string[]>([])
  const busy = signal(false)
  const error = signal("")
  const yaml = signal<string | null>(null)
  let active = true
  cleanup(() => {
    active = false
    drafts.set(api, { base: base(), forms: forms() })
  })
  function close() {
    if (!busy() && active) p.close()
  }
  function toggle(name: ModuleName, checked: boolean) {
    if (busy()) return
    const next = checked ? [...selected(), name] : selected().filter((v) => v !== name)
    selected.set(next)
    expanded.set([...next])
    error.set("")
  }
  function updateBase(patch: Partial<Base>) {
    if (busy()) return
    base.update((b) => ({ ...b, ...patch }))
    error.set("")
  }
  function update(name: ModuleName, patch: Partial<Form>) {
    if (busy()) return
    forms.update((all) => ({ ...all, [name]: { ...all[name], ...patch } }))
    error.set("")
  }
  async function choose(name?: ModuleName) {
    if (busy()) return
    try {
      const path = await api.choose(name ? "directory" : "compose")
      if (!active || !path) return
      if (name) update(name, { wwwRoot: path, docRoot: "/" })
      else updateBase({ dir: path })
    } catch (e) {
      if (active) error.set(e instanceof Error ? e.message : String(e))
    }
  }
  async function submit(preview?: ModuleName) {
    if (busy()) return
    error.set(preview ? "" : validate(base(), selected(), forms(), label))
    if (error()) return
    busy.set(true)
    try {
      const result = generate(base(), selected(), forms(), api.zone(), locale() === "zh-CN", preview)
      if (preview) {
        const content = await api.preview(result.json)
        if (active) yaml.set(content)
      } else if ((await api.save(result)) !== false && active) {
        notify("podman.base.success")
        p.close()
      }
    } catch (e) {
      if (active) error.set(e instanceof Error ? e.message : String(e))
    } finally {
      if (active) busy.set(false)
    }
  }
  const sections = Object.entries(categories).map(([key, values]) => ({ key, values: [...values] }))
  return (
    <Modal title={label("podman.Build") + " Compose"} id="compose-builder" close={close} busy={busy()}>
      <View class="flex-row flex-1 min-h-0 gap-2 overflow-hidden">
        <View class={outline + " w-[240px] shrink-0"}>
          <Scroll testID="compose-categories" class="flex-1 min-h-0 px-3">
            <Accordion multiple value={groups()} onChange={(e) => groups.set(e.value)}>
              <Each of={sections} key={(item) => item.key}>
                {(item) => (
                  <Panel
                    id={"compose-group-" + item().key}
                    value={item().key}
                    title={label("aside." + item().key)}
                  >
                    <View class="pb-[25px]">
                      <Each of={item().values} key={(name) => name}>
                        {(name) => (
                          <View class="h-8 flex-row items-center">
                            <Check
                              compact
                              label={name()}
                              checked={selected().includes(name())}
                              disabled={busy()}
                              onChange={(checked) => toggle(name(), checked)}
                            />
                          </View>
                        )}
                      </Each>
                    </View>
                  </Panel>
                )}
              </Each>
            </Accordion>
          </Scroll>
        </View>
        <If
          when={selected().length > 0}
          else={
            <View class="flex-1 pt-8">
              <Empty text={label("podman.ModuleEmpty")} />
            </View>
          }
        >
          <View class={outline + " flex-1 min-w-0"}>
            <Scroll testID="compose-forms" class="flex-1 min-h-0 px-3">
              <BaseFields
                base={base()}
                mirrors={api.mirrors()}
                update={updateBase}
                choose={() => void choose()}
              />
              <Accordion
                multiple
                class="border-t border-border"
                value={expanded()}
                onChange={(e) => expanded.set(e.value)}
              >
                <Each of={selected()} key={(name) => name}>
                  {(name) => (
                    <Panel id={"compose-form-" + recipes[name()].service} title={name()} value={name()}>
                      <ServiceFields
                        api={api}
                        name={name()}
                        form={forms()[name()]}
                        update={(patch) => update(name(), patch)}
                        choose={() => void choose(name())}
                        preview={() => void submit(name())}
                        busy={busy()}
                      />
                    </Panel>
                  )}
                </Each>
              </Accordion>
            </Scroll>
          </View>
        </If>
      </View>
      <View class="mt-4 flex-row items-center gap-3">
        <Text
          testID="compose-error"
          accessibilityLiveRegion="polite"
          class="flex-1 text-sm text-error-label"
        >
          {error()}
        </Text>
        <Action
          id="compose-builder-cancel"
          disabled={busy()}
          label={label("base.cancel")}
          onPress={close}
        />
        <Action
          id="compose-builder-confirm"
          disabled={busy()}
          primary
          label={label("base.confirm")}
          onPress={() => void submit()}
        />
      </View>
      <If when={yaml() !== null}>
        <Preview yaml={yaml() ?? ""} close={() => yaml.set(null)} />
      </If>
    </Modal>
  )
}

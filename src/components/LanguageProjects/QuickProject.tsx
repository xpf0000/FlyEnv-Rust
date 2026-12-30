import { cleanup, computed, effect, keymap, Overlay, signal, Text, View, windowSize, type ViewRef } from "nsh"
import { Input, Select } from "nsh/base"
import type { Installation } from "../../bridge"
import { t } from "../../lang"
import { font } from "../UI"
import { projectPort } from "./ProjectPorts"
import { runtimeSelection } from "./RuntimeSelection"
import type { LanguageProject } from "./Wire"

const label = (key: string) => t("languageProjects." + key)
const input =
  "h-8 rounded border border-input bg-card px-[10px] text-sm text-foreground focus:border-primary"
export function QuickProject(p: {
  savedPort?: string
  capturePortEscape?: boolean
  project: LanguageProject
  linksWidth: number
  installations: () => Installation[]
  runtimeLabel: string
  disabled: boolean
  cancel: () => void
  change: () => void
  invalid: (escape: () => void) => void
  save: (next: LanguageProject) => void
}) {
  let rowView!: ViewRef, trigger!: ViewRef
  const anchor = signal(0)
  const original = p.project
  const draft = signal(original)
  const port = signal(p.savedPort ?? String(original.projectPort))
  const portEdited = signal(false)
  const invalidPort = signal(false)
  const preview = computed(() => projectPort(port()))
  const options = computed(() => [
    { value: "default", title: label("system") },
    ...p
      .installations()
      .filter((row) => row.version && row.bin)
      .map((row) => ({ value: row.bin, title: row.version + "-" + row.bin })),
  ])
  // The native select defaults to the trigger width. Leave room for full
  // paths and use the left side only if the list fits better there.
  const popupWidth = computed(() => Math.min(windowSize().width - 32, options().reduce((width, option) =>
    Math.max(width, 47 + option.title.replace(/[^\x00-\x7f]/g, "xx").length * 7.5), 134)))
  const left = () => anchor() + popupWidth() > windowSize().width - 8 && anchor() >= popupWidth() + 20
  let closed = false,
    warned = false
  const selecting = signal(false),
    composing = signal(false)
  const cancel = () => {
    if (closed || composing() || selecting() || p.disabled) return
    closed = true
    p.cancel()
  }
  effect(() => {
    if (!selecting() && !composing() && !p.disabled)
      return keymap.bind(
        "escape",
        cancel,
        { when: "always" },
      )
  })
  let blur: ReturnType<typeof setTimeout> | undefined
  cleanup(() => {
    clearTimeout(blur)
    closed = true
  })
  const update = (patch: Partial<LanguageProject>) => {
    p.change()
    draft.update((row) => ({ ...row, ...patch }))
  }
  const submit = () => {
    if (closed || p.disabled || selecting() || composing()) return
    const next = draft()
    const number = original.isService && portEdited() ? preview() : original.projectPort
    if (
      (!portEdited() || number === original.projectPort) &&
      next.binBin === original.binBin &&
      next.binVersion === original.binVersion &&
      next.binPath === original.binPath &&
      next.comment === original.comment
    ) {
      p.cancel()
      return
    }
    const all = [number, ...next.additionalProjectPorts]
    if (
      original.isService &&
      (!number ||
        all.some((n) => !Number.isInteger(n) || !n || n < 1 || n > 65535) ||
        new Set(all).size !== all.length)
    ) {
      invalidPort.set(true)
      if (!warned) p.invalid(cancel)
      warned = true
      return
    }
    p.save({ ...next, projectPort: number ?? original.projectPort })
  }
  return (
    <View
      ref={rowView}
      class="flex-1 flex-row items-center"
      onFocusIn={() => clearTimeout(blur)}
      onFocusOut={() => {
        // Native selects may take focus before they report that their popup opened.
        clearTimeout(blur)
        blur = setTimeout(submit, 100)
      }}
    >
      <View class="px-3" style={{ width: p.linksWidth }}>
        <If when={original.isService}>
          <Text class={font}>{preview() ? "http://127.0.0.1:" + preview() : "-"}</Text>
        </If>
      </View>
      <View class="w-[100px] px-[13px]">
        <If when={original.isService}>
          <Input
            testID={"project-quick-port-" + original.id}
            keyboardType="numeric"
            captureKeys={p.capturePortEscape && !composing() ? ["Escape"] : undefined}
            onKeyDown={({ key }) => { if (p.capturePortEscape && key === "Escape") cancel() }}
            autoFocus
            accessibilityLabel={label("columnPort")}
            disabled={p.disabled}
            class={invalidPort() ? input + " border-form-error" : input}
            value={port()}
            onChange={({ value }) => {
              warned = false
              invalidPort.set(false)
              portEdited.set(true)
              port.set(value)
              update({})
            }}
            submitBehavior="submit"
            onCompositionChange={({ composing: value }) => composing.set(value)}
            onSubmit={submit}
          />
        </If>
      </View>
      <View class="w-[160px] px-[13px]">
        <Select
          testID={"project-quick-version-" + original.id}
          accessibilityLabel={p.runtimeLabel}
          value={runtimeSelection(draft(), p.installations())}
          items={options()}
          disabled={p.disabled}
          onOpenChange={({ open }) => {
            clearTimeout(blur)
            selecting.set(open)
            if (open) void trigger.measure().then(frame => {
              if (frame && !closed && selecting()) anchor.set(frame.pagePosition.x)
            })
          }}
          cover={false}
          placement={left() ? "left" : "bottom"}
          align={left() ? "center" : "start"}
          offset={12}
          popupClass="rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md"
          popupStyle={{ width: popupWidth() }}
          renderItem={item => <Text testID={"project-choice-" + encodeURIComponent(item.value)}
                  style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{item.title}</Text>}
          itemClass="h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
          trigger={
            <View ref={trigger} class="h-8 flex-row items-center gap-2 rounded border border-input bg-card px-[10px]">
              <Text class={font + " min-w-0 flex-1"} style={{ numberOfLines: 1 }}>
                {draft().binBin ? draft().binVersion + "-" + draft().binBin : label("system")}
              </Text>
              <Text class="text-sm text-muted-foreground">⌄</Text>
            </View>
          }
          onChange={({ value }) => {
            const row = p.installations().find((row) => row.bin === value)
            if (row || value === "default")
              update({
                binBin: row?.bin ?? "",
                binVersion: row?.version ?? "",
                binPath: row?.installDir ?? "",
              })
          }}
        />
      </View>
      <View class="min-w-0 flex-1 px-[13px]">
        <Input
          testID={"project-quick-comment-" + original.id}
          autoCorrect={false}
          autoCapitalize="none"
          autoFocus={!original.isService}
          accessibilityLabel={label("comment")}
          disabled={p.disabled}
          value={draft().comment}
          class={input}
          onChange={({ value }) => update({ comment: value })}
          submitBehavior="submit"
          onCompositionChange={({ composing: value }) => composing.set(value)}
          onSubmit={submit}
        />
      </View>
      <View class="w-[110px]" />
      <Overlay anchor={rowView} onPressOutside={submit} />
    </View>
  )
}

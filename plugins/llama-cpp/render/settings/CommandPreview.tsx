// FlyEnv c39c72d plugins/llamacpp/render/settings/CommandPreview.vue.
import { cleanup, Clipboard, effect, Scroll, signal, Text, View } from "nsh"
import { Accordion } from "nsh/base"
import { Segments } from "../../../../src/components/UI"
import { fail } from "../../../../src/core/Notification"
import { LlamaCppT as T } from "../lang"
import type { LaunchState, Observation, Report, Settings } from "./Controller"
import { Section, SettingButton, actionsClass } from "./Form"

export function CommandPreview(p: { state: Settings; bin: string }) {
  const state = p.state
  const report = signal<Report | undefined>(undefined)
  const live = signal<LaunchState | undefined>(undefined)
  const observation = signal<Observation | undefined>(undefined)
  const error = signal("")
  const checking = signal(false)
  const expanded = signal<string[]>([])
  const argumentList = signal<string[]>([])
  const show = signal("next")
  let revision = 0
  let probeRevision = 0
  let timer: ReturnType<typeof setTimeout> | undefined

  const refreshLive = async () => {
    const token = ++probeRevision
    try {
      const value = await state.launchState()
      if (token !== probeRevision) return
      live.set(value)
      observation.set(undefined)
      if (value.current && value.status.state === "running") {
        const answer = await state.observe(value.status.generation)
        if (token === probeRevision) observation.set(answer)
      }
    } catch (cause) {
      if (token === probeRevision) error.set(cause instanceof Error ? cause.message : String(cause))
    }
  }
  const check = async () => {
    if (timer !== undefined) clearTimeout(timer)
    const current = ++revision
    checking.set(true)
    report.set(undefined)
    error.set("")
    try {
      if (state.chatError()) throw new Error(state.chatError())
      const next = await state.preview(p.bin)
      if (current !== revision) return
      report.set(next)
      if (next.issues.length) expanded.set(["command"])
    } catch (cause) {
      if (current !== revision) return
      error.set(cause instanceof Error ? cause.message : String(cause))
      expanded.set(["command"])
    } finally {
      if (current === revision) checking.set(false)
    }
  }
  effect(() => {
    const inputs = [p.bin, state.profile.value(), state.snapshot()?.service, state.chatError()]
    if (inputs[0]) {
      revision++
      report.set(undefined)
      checking.set(false)
      if (timer !== undefined) clearTimeout(timer)
      timer = setTimeout(() => void check(), 300)
    }
  })
  effect(() => {
    // Running status is independent of whether a draft preview succeeded.
    state.owner.running()
    void refreshLive()
  })
  cleanup(() => {
    revision++
    probeRevision++
    if (timer !== undefined) clearTimeout(timer)
  })

  const invocation = () => show() === "active" ? live()?.current : report()?.prepared
  const copy = async () => {
    const text = invocation()?.display
    if (!text) return
    try {
      if (await Clipboard.writeText(text) === "failed") throw new Error(T("settingsError"))
    } catch (cause) { fail(cause) }
  }
  const restore = async () => {
    await state.restore(p.bin, live()?.lastSuccess?.display)
    await refreshLive()
  }
  return <View class="mt-5">
    <View class={actionsClass}>
      <SettingButton id="llama-settings-preview-check" label={T("check")}
        disabled={checking() || state.busy()} press={() => void check()} />
      <If when={state.dirty()}><Text class="rounded bg-brew-warning/10 px-2 py-1 text-xs text-brew-warning">{T("draftLabel")}</Text></If>
      <If when={(live()?.status.state === "stopped" || live()?.status.state === "error") && live()?.lastSuccess?.bin === p.bin}>
        <SettingButton id="llama-settings-restore-last" label={T("restoreLast")}
          disabled={state.busy()} press={() => void restore()} />
      </If>
    </View>
    <Accordion class="mt-3 border-t border-border" value={expanded()} onChange={event => expanded.set(event.value)}>
      <Section id="command" title={T("preview")} opened={expanded().includes("command")}>
        <Segments joined="small" onCard id="llama-settings-preview-mode" value={show()} onChange={show.set}
          items={[
            { value: "next", title: T("nextConfiguration") },
            { value: "active", title: T("activeConfiguration") },
          ]} />
        <If when={show() === "next"}>
          <If when={!!error()}><Text class="mt-3 text-sm text-destructive">{error()}</Text></If>
          <Each of={report()?.issues ?? []}>{issue =>
            <Text class="mt-2 text-sm text-foreground">{issue().message}</Text>}
          </Each>
        </If>
        <If when={show() === "active"}>
          <If when={!!live()?.current} else={<Text class="mt-3 text-sm text-foreground">{T("launchRecordUnavailable")}</Text>}>
            <Text class="mt-3 text-sm text-foreground">{T("modalities") + " · " +
              (observation()?.modalities?.join(", ") || T("unverified"))}</Text>
            <If when={!!observation()?.reason}><Text class="text-xs text-foreground">{observation()?.reason}</Text></If>
            <If when={!!observation()?.templateCaps}>
              <Text class="select-text font-mono text-xs text-foreground">
                {JSON.stringify(observation()?.templateCaps, null, 2)}
              </Text>
            </If>
          </If>
        </If>
        <If when={!!invocation()}>
          <Text class="mt-3 text-xs text-foreground">{"cwd: " + invocation()?.cwd + " · POSIX shell"}</Text>
          <Scroll class="mt-3 max-h-[180px]">
            <Text class="select-text font-mono text-xs text-foreground">{invocation()?.display}</Text>
          </Scroll>
          <View class="mt-2">
            <SettingButton id="llama-settings-copy-command" label={T("copyCommand")} press={() => void copy()} />
          </View>
          <If when={!!Object.keys(invocation()?.environmentSources ?? {}).length}>
            <Text class="mt-3 select-text font-mono text-xs text-foreground">
              {T("inheritedEnvironment") + " " + JSON.stringify(invocation()?.environmentSources, null, 2)}
            </Text>
          </If>
          <Accordion class="mt-3 border-t border-border" value={argumentList()} onChange={event => argumentList.set(event.value)}>
            <Section id="arguments" title={T("arguments")} opened={argumentList().includes("arguments")}>
              <Scroll class="max-h-[200px]">
                <Text class="select-text font-mono text-xs text-foreground">{JSON.stringify(invocation()?.args, null, 2)}</Text>
              </Scroll>
            </Section>
          </Accordion>
        </If>
      </Section>
    </Accordion>
  </View>
}

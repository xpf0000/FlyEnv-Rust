import { cleanup, Scroll, signal, Text, View, type InputRef } from "nsh"
import { Button, Input } from "nsh/base"
import { Action, button, font, Glyph, Tip } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import icon from "../../../assets/icons/tools/capturer.svg"
import { captureRequest, chooseCaptureDirectory, recordShortcut } from "./CapturerClient"
import { toolText as tr } from "./lang"

const rules = ["index", "timestamp", "datetime", "uuid"]
const inputClass = "h-8 min-w-0 flex-1 px-[11px] text-sm text-foreground"
const label = font + " mb-2 h-[22px]"

export function createCapturerTool(api = { captureRequest, chooseCaptureDirectory, recordShortcut }) {
  function Page() {
    const key = signal<string[]>([])
    const name = signal("")
    const dir = signal("")
    const ready = signal(false)
    const locked = signal(false)
    const busy = signal(false)
    const recording = signal(false)
    let field!: InputRef
    let selection = { start: 0, end: 0 }
    function insertRule(rule: string) {
      // Returning focus to the native input collapses its previous selection.
      const { start, end } = selection
      field.focus()
      field.setSelection(start, end)
      field.insertText("{" + rule + "}")
    }
    let alive = true
    let generation = 0

    let finishing = Promise.resolve()
    function stop() {
      if (!recording()) return
      const ticket = ++generation
      recording.set(false)
      finishing = api.recordShortcut(false).then(last => {
        if (alive && generation === ticket && last.length) key.set(last)
      }).catch(error => { if (alive) fail(error) })
    }
    async function start() {
      if (recording() || busy()) return
      const ticket = ++generation
      recording.set(true)
      try {
        while (alive && generation === ticket) {
          const next = await api.recordShortcut(true)
          if (generation === ticket && next.length && next.join("+") !== key().join("+")) key.set(next)
        }
      } catch (error) {
        if (alive && generation === ticket) {
          stop()
          fail(error)
        }
      }
    }
    cleanup(() => { alive = false; stop() })

    async function run(action: "load" | "save" | "capture" | "hide" | "choose") {
      if (busy()) return
      stop()
      busy.set(true)
      try {
        if (action === "save") await finishing
        if (!alive) return
        if (action === "choose") {
          const path = await api.chooseCaptureDirectory()
          if (alive && path) dir.set(path)
          return
        }
        const response = await api.captureRequest(action === "load" ? "read" : action, action === "save"
          ? { key: key(), dir: dir(), name: name() } : undefined)
        if (!alive) return
        locked.set(response.locked)
        if (action === "load") {
          key.set(response.key)
          dir.set(response.dir)
          name.set(response.name)
          ready.set(true)
        }
        if (action === "save") notify("success")
      } catch (error) {
        if (alive) fail(error)
      } finally {
        if (alive) busy.set(false)
      }
    }
    void run("load")

    function Capture(p: { action: "hide" | "capture" }) {
      const text = () => tr(p.action === "hide" ? "capturerHide" : "capturerDo")
      return <Button testID={"capturer-" + p.action} accessibilityLabel={text()} disabled={busy()}
        tooltip={locked() ? <Tip text={tr("capturerLocked")} fileTool /> : undefined}
        class={button + " h-8 flex-row gap-1 px-4 " + (locked() ? "bg-warning" : "bg-primary hover:bg-primary-hover")}
        onPress={() => { void run(p.action) }}>
        <If when={locked()}><Glyph name="lock" size={14} onPrimary /></If>
        <Text class="text-sm text-primary-foreground">{text()}</Text>
      </Button>
    }

    return <Scroll testID="capturer-scroll" class="min-h-0 flex-1">
      <If when={ready()} else={
        <If when={busy()} else={<Action label={t("retry")} onPress={() => void run("load")} />}>
          <Text class={font}>{t("loading")}</Text>
        </If>
      }>
        <View class="p-3 pb-0">
          <View class="mb-2 h-[22px] flex-row items-center gap-2">
            <Text class={font}>{tr("capturerShortcut")}</Text>
            <Button testID="capturer-clear" class={button + " size-5"} accessibilityLabel={tr("capturerClear")}
              onPress={() => { stop(); generation++; key.set([]) }}>
              <Glyph name="Delete" size={14} />
            </Button>
          </View>
          <View testID="capturer-shortcut" focusable accessibilityLabel={tr("capturerShortcut")}
            onMouseEnter={() => void start()} onMouseLeave={stop} onFocus={() => void start()} onBlur={stop}
            class={"mb-[38px] min-h-[214px] items-center justify-center rounded border bg-card p-5 " +
              (recording() ? "border-primary" : "border-border")}>
            <View class="mb-2 flex-row items-center justify-center gap-2">
              <If when={locked()}>
                <View tooltip={<Tip text={tr("capturerLocked")} fileTool />}><Glyph name="lock" size={30} /></View>
              </If>
              <Text testID="capturer-key" class={"min-w-0 shrink text-center text-3xl " + (recording() ? "text-primary" : "text-foreground")}>
                {key().length ? key().join(" + ") : tr("capturerNone")}
              </Text>
            </View>
            <Text class="text-center text-sm text-foreground/70">{tr("capturerHint")}</Text>
          </View>
          <Text class={label}>{tr("capturerDir")}</Text>
          <View class="mb-[18px] h-8 flex-row items-center rounded border border-input bg-card focus-within:border-primary">
            <Input testID="capturer-dir" accessibilityLabel={tr("capturerDir")} class={inputClass}
              value={dir()} onChange={({ value }) => dir.set(value)} />
            <Button testID="capturer-choose" accessibilityLabel={tr("capturerDir")} class={button + " h-[30px] w-[46px] border-l border-input bg-muted"}
              disabled={busy()} onPress={() => void run("choose")}><Glyph name="FolderOpened" size={14} /></Button>
          </View>
          <Text class={label}>{tr("capturerName")}</Text>
          <View class="mb-2 flex-row flex-wrap gap-2">
            <Each of={rules} key={rule => rule}>
              {rule => <Button testID={"capturer-" + rule()} accessibilityLabel={tr("capturerRule" + rule())}
                class={button + " h-8 flex-row gap-1 rounded border border-border bg-card px-[15px]"}
                onPress={() => insertRule(rule())}>
                <Glyph name="Plus" size={14} />
                <Text class={font}>{tr("capturerRule" + rule())}</Text>
              </Button>}
            </Each>
          </View>
          <View class="mb-[18px] h-8 flex-row items-center rounded border border-input bg-card pr-[11px] focus-within:border-primary">
            <Input ref={field} onSelectionChange={range => { selection = range }} testID="capturer-name" accessibilityLabel={tr("capturerName")} class={inputClass}
              value={name()} onChange={({ value }) => name.set(value)} />
            <Text class="text-sm text-muted-foreground">.png</Text>
          </View>
          <View class="flex-row flex-wrap gap-3">
            <Button testID="capturer-save" accessibilityLabel={t("save")} disabled={busy()}
              class={button + " h-8 bg-primary px-4 hover:bg-primary-hover"} onPress={() => void run("save")}>
              <Text class="text-sm text-primary-foreground">{t("save")}</Text>
            </Button>
            <Capture action="capture" />
            <Capture action="hide" />
          </View>
        </View>
      </If>
    </Scroll>
  }
  return { id: "Capturer", category: "images" as const, icon, label: () => tr("capturer"), page: () => <Page /> }
}

import { cleanup, Image, keymap, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Dialog, Editor, type EditorRef, Sheet } from "nsh/base"
import envIcon from "../../../assets/icons/tools/env.svg"
import editIcon from "../../../assets/icons/tools/edit.svg"
import { Action, button, editorLook, Field, Glyph, IconButton } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import { editorFamily, editorSize } from "../../store/Editor"
import type { ToolClient } from "./Client"
import { toolText as tr } from "./lang"
import type { SystemEnvDocument } from "./Wire"

type OpenFile = { path: string; document: SystemEnvDocument }

function problem(error: unknown) {
  return String(error).includes("systemEnvMissing") ? tr("toolFileNotExist")
    : error instanceof Error ? error.message : String(error)
}

function EnvDrawer(p: { file: OpenFile; client: ToolClient; close(): void }) {
  const { path, document } = p.file
  const draft = signal(document.text)
  const asking = signal(false)
  const saving = signal(false)
  const feedback = signal("")
  const failed = signal(false)
  const find = signal(false)
  const query = signal("")
  const replacement = signal("")
  let editor: EditorRef | undefined
  let snapshot = document
  let alive = true
  cleanup(() => { alive = false })

  const disabled = () => document.readOnly || saving() || asking()
  const requestSave = () => { if (!disabled()) asking.set(true) }
  const save = async () => {
    if (!asking() || saving() || document.readOnly) return
    asking.set(false)
    saving.set(true)
    feedback.set("")
    const text = draft()
    try {
      snapshot = await p.client.specific("systemEnvSave", {
        path, text, revision: snapshot.revision, identity: snapshot.identity,
      })
      if (alive) {
        failed.set(false)
        if (text === draft()) feedback.set(t("success"))
      } else notify("success")
    } catch (error) {
      if (alive) {
        failed.set(true)
        feedback.set(problem(error))
      } else fail(problem(error))
    } finally {
      if (alive) saving.set(false)
    }
  }
  keymap.bind("escape", () => {
    if (asking()) asking.set(false)
    else if (find()) find.set(false)
    else p.close()
  }, { when: "always", overFocused: true })
  keymap.bind("mod+s", requestSave)
  keymap.bind("mod+f", () => find.set(true))
  keymap.bind("mod+alt+f", () => find.set(true))
  return <Sheet open side="right" accessibilityLabel={path}
    popupStyle={{ width: Math.round(windowSize().width * 0.75) }}
    popupClass="bg-form-surface" backdropClass="bg-black/50"
    closeOnEscape={!asking()} closeOnBackdropPress={!asking()}
    onOpenChange={({ open }) => { if (!open && !asking()) p.close() }}>
    <View class="min-h-0 flex-1">
      <View testID="env-nav" class="h-[55px] shrink-0 flex-row items-center justify-between bg-form-nav pl-3 pr-5">
        <Button testID="env-close" accessibilityLabel={t("close")} onPress={p.close}
          class="min-w-0 shrink flex-row items-center gap-3 py-1.5">
          <View class="size-6 items-center justify-center"><Glyph name="close" size={18} /></View>
          <Text class="min-w-0 shrink text-sm text-foreground">{path}</Text>
        </Button>
        <Button testID="env-save" accessibilityLabel={tr("envOK")} disabled={disabled()} onPress={requestSave}
          class={button + " h-8 shrink-0 bg-primary px-4 disabled:opacity-50"}>
          <Text class="text-sm text-primary-foreground">{saving() ? tr("envSaving") : tr("envOK")}</Text>
        </Button>
      </View>
      <If when={document.readOnly}>
        <Text testID="env-readonly" class="px-4 py-2 text-sm text-foreground">{tr("linuxSystemFileReadOnly")}</Text>
      </If>
      <If when={!!feedback()}>
        <Text testID="env-feedback" class={"px-4 py-2 text-sm " + (failed() ? "text-destructive" : "text-success")}>{feedback()}</Text>
      </If>
      <If when={find()}>
        <View class="flex-row flex-wrap items-center gap-1 p-2">
          <Field id="env-query" autoFocus placeholder={t("search")} value={query()} onChange={q => query.set(q)}
            onSubmit={() => editor?.run("findNext")} />
          <Action label="↑" onPress={() => editor?.run("findPrevious")} />
          <Action label="↓" onPress={() => editor?.run("findNext")} />
          <If when={!document.readOnly}>
            <Field id="env-replacement" placeholder={t("replace")} value={replacement()} onChange={v => replacement.set(v)} />
            <Action label={t("replace")} onPress={() => editor?.replace(replacement())} />
            <Action id="env-replace-all" label={t("replaceAll")} onPress={() => void editor?.replaceAll(replacement())} />
          </If>
          <IconButton id="env-find-close" name="close" label={t("close")} onPress={() => find.set(false)} />
        </View>
      </If>
      <Editor {...editorLook} testID="env-editor" accessibilityLabel={path} ref={v => { editor = v }}
        language="ini" softWrap={false} lineNumbers activeLine tabSize={4}
        fontFamily={editorFamily()} fontSize={editorSize().fontSize} lineHeight={editorSize().lineHeight}
        readOnly={document.readOnly} value={draft()} search={{ query: find() ? query() : "" }}
        onFindWithSelection={({ query: q }) => { query.set(q); find.set(true) }}
        onChange={({ value }) => { draft.set(value); feedback.set("") }} />
      <If when={asking()}>
        <Dialog testID="env-confirm" role="dialog" accessibilityLabel={tr("envWarning")}
          closeOnBackdropPress={false} onOpenChange={({ open }) => { if (!open) asking.set(false) }}
          class="m-auto w-[420px] gap-3 rounded bg-form-surface p-3 shadow-lg" backdropClass="bg-black/50">
          <View class="flex-row items-center justify-between">
            <Text class="text-lg text-foreground">{tr("envWarning")}</Text>
            <IconButton name="close" label={t("close")} onPress={() => asking.set(false)} />
          </View>
          <View class="flex-row items-center gap-3">
            <Text class="text-xl text-brew-warning">⚠</Text>
            <Text class="text-sm text-foreground">{tr("toolSaveConfirm")}</Text>
          </View>
          <View class="flex-row justify-end gap-3">
            <Action id="env-cancel" label={t("cancel")} onPress={() => asking.set(false)} />
            <Action id="env-accept" primary label={tr("envOK")} onPress={() => void save()} />
          </View>
        </Dialog>
      </If>
    </View>
  </Sheet>
}

export function createSystemEnvTool(client: ToolClient) {
  function Page() {
    const paths = signal<string[]>([])
    const file = signal<OpenFile | null>(null)
    let generation = 0
    let alive = true
    cleanup(() => { alive = false; generation++ })
    void client.specific("systemEnvFiles", {}).then(result => {
      if (alive) paths.set(result.items)
    }, error => { if (alive) fail(error) })
    const edit = async (path: string) => {
      const current = ++generation
      try {
        const document = await client.specific("systemEnvRead", { path })
        if (current === generation) file.set({ path, document })
      } catch (error) {
        if (current === generation) fail(problem(error))
      }
    }
    return <View class="min-h-0 flex-1">
      <Scroll testID="env-scroll" class="min-h-0 flex-1">
        <View class="items-center gap-3">
          <Each of={paths()} key={path => path}>
            {path => <View class="w-[85%] flex-row items-center justify-between rounded-[6px] bg-form-panel px-[15px] py-[19px]">
              <Button testID={"env-reveal-" + path()} accessibilityLabel={path()} class="min-w-0 shrink group"
                onPress={() => void client.specific("systemEnvReveal", { path: path() }).catch(error => fail(problem(error)))}>
                <View selectable><Text class="text-sm text-foreground group-hover:text-brew-warning">{path()}</Text></View>
              </Button>
              <Button testID={"env-edit-" + path()} accessibilityLabel={tr("envEdit") + " " + path()}
                class={button + " size-6 shrink-0"} onPress={() => void edit(path())}>
                <Image src={editIcon} class="size-[18px] tint-foreground" />
              </Button>
            </View>}
          </Each>
        </View>
      </Scroll>
      <If when={!!file()}><EnvDrawer client={client} file={file()!} close={() => file.set(null)} /></If>
    </View>
  }
  return { id: "SystemEnv", icon: envIcon, category: "development", label: () => tr("toolSystemEnv"), page: () => <Page /> }
}

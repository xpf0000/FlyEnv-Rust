import { keymap, platform, signal, Text, View, type JSX } from "nsh"
import { Editor, type EditorRef } from "nsh/base"
import { t } from "../../lang/index"
import {
  Action,
  Empty,
  editorLook,
  faint,
  Field,
  footer,
  Header,
  IconButton,
  panel,
  Segments,
} from "../UI/index"
import type { DocumentController } from "../../core/Module/DocumentController"

export function Configuration(p: {
  document: DocumentController
  editorId: string
  language?: string
  common?: (setValid: (valid: boolean) => void) => JSX.Element
  check?: { disabled(): boolean; run(): void }
}) {
  const { file: config, dirty, draft, loading, saving } = p.document
  const loadFile = () => p.document.load()
  const commonValid = signal(true)
  const canSave = () => mode() === "code" || commonValid()
  const saveFile = () => canSave() && p.document.save()
  let editor!: EditorRef
  const find = signal(false),
    query = signal(""),
    replacement = signal(""),
    matches = signal(0),
    mode = signal("code")
  if (!config()) void loadFile()
  const showFind = () => {
    mode.set("code")
    find.set(true)
  }
  keymap.bind("mod+s", () => void saveFile())
  keymap.bind("mod+f", showFind)
  keymap.bind(platform.os === "macos" ? "mod+alt+f" : "mod+h", showFind)
  return (
    <View class={panel}>
      <Header
        right={
          <IconButton
            name="icon_refresh"
            id="config-reload"
            label={t("reload")}
            disabled={loading() || saving()}
            onPress={() => void loadFile()}
          />
        }
      >
        <Segments
          items={(p.common ? ["code", "common"] : ["code"]).map((value) => ({
            value,
            title: t(value),
          }))}
          value={mode()}
          onChange={(v) => mode.set(v)}
        />
        <If when={dirty()}>
          <Text class="text-xs text-warning">{t("modified")}</Text>
        </If>
      </Header>
      <If
        when={!!config()}
        else={
          <Empty
            label={t(loading() ? "loading" : "unavailable")}
            action={<Action label={t("retry")} onPress={() => void loadFile()} />}
          />
        }
      >
        <If when={mode() === "code"} else={p.common?.((valid) => commonValid.set(valid))}>
          <If when={find()}>
            <View class="flex-row flex-wrap items-center gap-1 p-2">
              <Field
                id="config-find"
                autoFocus
                placeholder={t("search")}
                value={query()}
                onChange={(v) => query.set(v)}
                onSubmit={() => editor?.run("findNext")}
              />
              <Action label="↑" onPress={() => editor?.run("findPrevious")} />
              <Action label="↓" onPress={() => editor?.run("findNext")} />
              <Text class={faint}>{t("matches", { count: matches() })}</Text>
              <Field
                placeholder={t("replace")}
                value={replacement()}
                onChange={(v) => replacement.set(v)}
              />
              <Action
                label={t("replace")}
                disabled={!matches()}
                onPress={() => editor?.replace(replacement())}
              />
              <Action
                label={t("replaceAll")}
                disabled={!matches()}
                onPress={() => void editor?.replaceAll(replacement())}
              />
              <IconButton name="close" label={t("close")} onPress={() => find.set(false)} />
            </View>
          </If>
          <Editor
            testID={p.editorId}
            ref={editor}
            {...editorLook}
            value={draft()}
            onChange={({ value }) => draft.set(value)}
            readOnly={loading()}
            language={p.language}
            tabSize={4}
            lineNumbers
            activeLine
            search={{ query: find() ? query() : "" }}
            onSearchChange={({ result }) => matches.set(result.count)}
            onFindWithSelection={({ query: q }) => {
              showFind()
              query.set(q)
            }}
            accessibilityLabel={t("config")}
          />
        </If>
      </If>
      <View class={footer}>
        <Action
          id="config-save"
          primary
          label={t("save")}
          disabled={!dirty() || saving() || loading() || !canSave()}
          onPress={() => void saveFile()}
        />
        <If when={!!p.check}>
          <Action
            id="config-check"
            label={t("check")}
            disabled={p.check?.disabled() || dirty()}
            onPress={() => p.check?.run()}
          />
        </If>
        <Action label={t("search")} onPress={showFind} />
        <Text class={"select-text " + faint + " flex-1 min-w-0"} style={{ numberOfLines: 2 }}>
          {dirty() ? t(p.check ? "unsavedCheck" : "modified") : config()?.path}
        </Text>
      </View>
    </View>
  )
}

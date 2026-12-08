import { computed, cleanup, Clipboard, keymap, platform, Scroll, signal, Text, View } from "nsh"
import { Editor, type EditorRef } from "nsh/base"
import { nginx, type ConfigFile, type LogChunk } from "./bridge"
import { t } from "./i18n"
import { fail, notify, selected, serviceAction, serviceBusy } from "./store"
import {
  Action,
  Check,
  confirm,
  Empty,
  editorLook,
  faint,
  Field,
  font,
  footer,
  Header,
  IconButton,
  panel,
  Segments,
} from "./ui"

const config = signal<ConfigFile | null>(null)
const draft = signal("")
const loading = signal(false)
const saving = signal(false)
export const dirty = () => !!config() && draft() !== config()!.text
function normalized(file: ConfigFile): ConfigFile {
  return { ...file, text: file.text.replace(/\r\n?/g, "\n") }
}
async function loadFile() {
  if (loading() || saving()) return
  if (dirty() && !(await confirm(t("reload"), t("discard")))) return
  loading.set(true)
  try {
    const file = normalized(await nginx<ConfigFile>("configRead"))
    config.set(file)
    draft.set(file.text)
  } catch (err) {
    fail(err)
  } finally {
    loading.set(false)
  }
}
async function saveFile() {
  const original = config()
  if (!original || !dirty() || saving() || loading()) return
  saving.set(true)
  const text = draft()
  try {
    const next = normalized(
      await nginx<ConfigFile>("configSave", { text, revision: original.revision }),
    )
    config.set(next)
    if (draft() === text) draft.set(next.text)
    notify("saved", next.path)
  } catch (err) {
    fail(err)
  } finally {
    saving.set(false)
  }
}
// Values are edited only for single-line directives directly inside the http block.
// Nested server/location directives and comments stay byte-for-byte unchanged.
const directiveDefaults: Record<string, string> = {
  keepalive_timeout: "60",
  gzip: "off",
  gzip_min_length: "1k",
  gzip_comp_level: "2",
  client_max_body_size: "50m",
  server_names_hash_bucket_size: "128",
  server_names_hash_max_size: "512",
  client_header_buffer_size: "32k",
  client_body_buffer_size: "32k",
}
const directives = Object.keys(directiveDefaults)
function httpLines(text: string) {
  const lines = text.split("\n"),
    matches: Record<string, { index: number; value: string }> = {}
  let depth = 0,
    http = -1,
    insideHttp = false,
    quote = "",
    escaped = false
  lines.forEach((line, index) => {
    const before = depth
    let code = ""
    for (const ch of line) {
      if (escaped) {
        escaped = false
        code += " "
        continue
      }
      if (ch === "\\") {
        escaped = true
        code += " "
        continue
      }
      if (quote) {
        if (ch === quote) quote = ""
        code += " "
        continue
      }
      if (ch === "'" || ch === '"') {
        quote = ch
        code += " "
        continue
      }
      if (ch === "#") break
      code += ch
      if (ch === "{") depth++
      if (ch === "}") depth--
    }
    if (before === 0 && /^\s*http\s*\{\s*$/.test(code)) {
      http = index
      insideHttp = true
    }
    if (depth === 0) insideHttp = false
    if (insideHttp && before === 1 && depth === 1) {
      const match = code.match(/^\s*(\w+)\s+([^;{}]+?)\s*;\s*$/)
      if (match && directives.includes(match[1]) && !matches[match[1]])
        matches[match[1]] = { index, value: match[2].trim() }
    }
  })
  return { lines, matches, http }
}
function CommonFields() {
  const parsed = computed(() => httpLines(draft()))
  const pending = signal<Record<string, string>>({})
  const enabled = (key: string) => !!parsed().matches[key]
  const value = (key: string) =>
    pending()[key] ?? parsed().matches[key]?.value ?? directiveDefaults[key]
  const update = (key: string, remove = false) => {
    const { matches, http } = parsed()
    const lines = [...parsed().lines],
      hit = matches[key]
    if (http < 0) return
    const val = value(key).trim()
    if (!remove && (!val || /[;{}#\r\n]/.test(val))) return
    if (hit) {
      const previous = lines[hit.index]
      if (remove) {
        const trailingComment = previous.slice(previous.indexOf(";") + 1).trimStart()
        if (trailingComment.startsWith("#"))
          lines[hit.index] = (previous.match(/^\s*/)?.[0] || "") + trailingComment
        else lines.splice(hit.index, 1)
      } else
        lines[hit.index] = previous.replace(/^(\s*\w+\s+)[^;]+(;.*)$/, (all, a, b) => a + val + b)
    } else if (!remove) lines.splice(http + 1, 0, "    " + key + " " + val + ";")
    draft.set(lines.join("\n"))
    pending.update((values) => {
      const next = { ...values }
      delete next[key]
      return next
    })
  }
  return (
    <Scroll class="flex-1">
      <View class="p-4 gap-3">
        <Text class={faint}>{t(parsed().http < 0 ? "noHttp" : "commonHint")}</Text>
        <Each of={directives}>
          {(name) => (
            <View class="min-h-11 flex-row items-center gap-2">
              <View class="w-64">
                <Check
                  label={name()}
                  checked={enabled(name())}
                  onChange={(on) => update(name(), !on)}
                />
              </View>
              <Field
                placeholder={name()}
                value={value(name())}
                onChange={(v) => pending.update((prev) => ({ ...prev, [name()]: v }))}
                onSubmit={() => update(name())}
              />
              <Action
                label={t("confirm")}
                disabled={parsed().http < 0 || !value(name()).trim()}
                onPress={() => update(name())}
              />
            </View>
          )}
        </Each>
      </View>
    </Scroll>
  )
}
export function Configuration() {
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
          items={["code", "common"].map((value) => ({ value, title: t(value) }))}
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
        <If when={mode() === "code"} else={<CommonFields />}>
          <If when={find()}>
            <View class="flex-row flex-wrap items-center gap-1 p-2">
              <Field
                id="config-find"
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
            testID="nginx-config-editor"
            ref={editor}
            {...editorLook}
            value={draft()}
            onChange={({ value }) => draft.set(value)}
            readOnly={loading()}
            language="nginx"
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
          disabled={!dirty() || saving() || loading()}
          onPress={() => void saveFile()}
        />
        <Action
          id="config-check"
          label={t("check")}
          disabled={!selected() || serviceBusy() || dirty()}
          onPress={() => void serviceAction("check")}
        />
        <Action label={t("search")} onPress={showFind} />
        <Text class={"select-text " + faint + " flex-1 min-w-0"} style={{ numberOfLines: 2 }}>
          {dirty() ? t("unsavedCheck") : config()?.path}
        </Text>
      </View>
    </View>
  )
}
export function Logs(p: { kind: "access" | "error" }) {
  let editor!: EditorRef,
    cursor: Record<string, unknown> | undefined,
    alive = true,
    inFlight = false,
    lastError = ""
  const text = signal(""),
    path = signal(""),
    exists = signal(false),
    query = signal(""),
    follow = signal(true),
    loaded = signal(false),
    clearing = signal(false)
  let generation = 0
  const refresh = async (reset = false) => {
    if (reset) {
      cursor = undefined
      generation++
    }
    if (inFlight || !alive || clearing()) return
    const gen = generation
    inFlight = true
    try {
      const result = await nginx<LogChunk>("logs", { kind: p.kind, cursor })
      if (!alive || gen !== generation) return
      cursor = result.cursor
      path.set(result.path)
      exists.set(result.exists)
      loaded.set(true)
      if (!result.reset && !reset && !result.text) return
      const next = (result.reset || reset ? result.text : text() + result.text).slice(-192 * 1024)
      if (next !== text()) {
        text.set(next)
        if (follow() && next) {
          const lines = next.split("\n")
          setTimeout(() => {
            if (alive && follow())
              editor?.revealPosition(
                { line: lines.length - 1, column: lines[lines.length - 1].length },
                false,
              )
          }, 0)
        }
      }
      lastError = ""
    } catch (err) {
      if (alive && String(err) !== lastError) {
        fail(err)
        lastError = String(err)
      }
    } finally {
      inFlight = false
    }
  }
  const clear = async () => {
    if (clearing() || !(await confirm(t("clear"), t("clearLog", { path: path() })))) return
    clearing.set(true)
    generation++
    try {
      await nginx("logClear", { kind: p.kind })
      cursor = undefined
      text.set("")
    } catch (err) {
      fail(err)
    } finally {
      clearing.set(false)
      void refresh(true)
    }
  }
  const copy = async () => {
    try {
      const result = await Clipboard.writeText(text())
      if (result === "failed") notify("clipboardError", undefined, true)
      else notify("copied")
    } catch (err) {
      fail(err)
    }
  }
  void refresh(true)
  const clock = setInterval(() => void refresh(), 850)
  cleanup(() => {
    alive = false
    clearInterval(clock)
  })
  return (
    <View class={panel}>
      <View class="min-h-0 flex-1 p-2">
        <If
          when={!!text()}
          else={<Empty label={t(!loaded() ? "loading" : exists() ? "emptyLog" : "missingLog")} />}
        >
          <Editor
            ref={editor}
            testID={"nginx-" + p.kind + "-log"}
            value={text()}
            readOnly
            lineNumbers
            softWrap
            search={{ query: query() }}
            accessibilityLabel={t(p.kind === "access" ? "accessPath" : "errorPath")}
            {...editorLook}
          />
        </If>
      </View>
      <View class={footer}>
        <IconButton name="icon_refresh" label={t("refresh")} onPress={() => void refresh(true)} />
        <Action label={t("copy")} disabled={!text()} onPress={() => void copy()} />
        <Action
          label={t("clear")}
          disabled={!exists() || !text() || clearing()}
          onPress={() => void clear()}
        />
        <Field
          placeholder={t("search")}
          value={query()}
          onChange={(v) => query.set(v)}
          onSubmit={() => editor?.run("findNext")}
        />
        <Action label="↓" disabled={!query()} onPress={() => editor?.run("findNext")} />
        <Check
          label={t("follow")}
          checked={follow()}
          onChange={(v) => {
            follow.set(v)
            if (v && text()) {
              const lines = text().split("\n")
              editor?.revealPosition(
                { line: lines.length - 1, column: lines[lines.length - 1].length },
                false,
              )
            }
          }}
        />
      </View>
      <Text
        class="select-text px-3 pb-2 text-xs text-muted-foreground"
        style={{ numberOfLines: 2 }}
      >
        {path()}
      </Text>
    </View>
  )
}

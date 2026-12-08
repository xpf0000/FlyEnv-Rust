import { computed, Scroll, signal, Text, View } from "nsh"
import { Action, Check, faint, Field } from "../../components/UI/index"
import { t } from "../../lang/index"
import type { DocumentController } from "../../core/Module/DocumentController"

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
export function CommonFields(p: { document: DocumentController }) {
  const parsed = computed(() => httpLines(p.document.draft()))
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
    p.document.draft.set(lines.join("\n"))
    pending.update((values) => {
      const next = { ...values }
      delete next[key]
      return next
    })
  }
  return (
    <Scroll class="flex-1">
      <View class="p-4 gap-3">
        <Text class={faint}>{t(parsed().http < 0 ? "nginx.noHttp" : "nginx.commonHint")}</Text>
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

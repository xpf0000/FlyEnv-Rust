import { Scroll, signal, Text, View, windowSize } from "nsh"
import { Input } from "nsh/base"
import icon from "../../../assets/icons/tools/escape-html.svg"
import { Action, font } from "../../components/UI"
import { copyValue } from "./Client"
import { toolText as tr } from "./lang"

const entities = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  '"': "&quot;",
  "'": "&#39;",
} as const
const characters = {
  "&amp;": "&",
  "&lt;": "<",
  "&gt;": ">",
  "&quot;": '"',
  "&#39;": "'",
} as const

export const escapeHtml = (text: string) =>
  text.replace(/[&<>"']/g, character => entities[character as keyof typeof entities])

export const unescapeHtml = (text: string) =>
  text.replace(/&(?:amp|lt|gt|quot|#39);/g, entity => characters[entity as keyof typeof characters])

const textarea = "h-[73px] w-full rounded border border-input bg-background px-[11px] py-[5px] text-sm leading-[21px] text-foreground focus:border-primary"
const encodePane = {
  id: "escape-html-encode",
  title: "Encode/Escape HTML Entities",
  inputLabel: "String:",
  inputPlaceholder: "The string to escape",
  resultLabel: "Your string escaped :",
  resultPlaceholder: "Your string escaped",
}
const decodePane = {
  id: "escape-html-decode",
  title: "Decode/Unescape HTML Entities",
  inputLabel: "Escaped String:",
  inputPlaceholder: "The string to unescape",
  resultLabel: "Your string unescaped :",
  resultPlaceholder: "Your string unescaped",
}

function Pane(p: {
  labels: typeof encodePane
  input: string
  result: string
  onChange: (value: string) => void
}) {
  const { id, title, inputLabel, inputPlaceholder, resultLabel, resultPlaceholder } = p.labels
  return <View testID={id + "-card"} class="min-w-0 flex-1 shrink-0 overflow-hidden rounded border border-border bg-card">
    <View class="h-[57px] justify-center border-b border-border px-5">
      <Text class={font}>{title}</Text>
    </View>
    <View class="gap-[18px] p-5">
      <View class="gap-2">
        <Text class={font + " leading-6"}>{inputLabel}</Text>
        <Input testID={id + "-input"} accessibilityLabel={inputLabel} placeholder={inputPlaceholder}
          class={textarea} value={p.input} multiline autoCorrect={false} autoCapitalize="none"
          onChange={({ value }) => p.onChange(value)} />
      </View>
      <View class="gap-2">
        <Text class={font + " leading-6"}>{resultLabel}</Text>
        <Input testID={id + "-result"} accessibilityLabel={resultLabel} placeholder={resultPlaceholder}
          class={textarea} value={p.result} multiline readonly />
      </View>
      <View class="items-center">
        <Action id={id + "-copy"} label="Copy" onPress={() => copyValue(p.result, "success")} />
      </View>
    </View>
  </View>
}

export function createEscapeHtmlTool() {
  const encodeInput = signal("<title>FlyEnv</title>")
  const decodeInput = signal("&lt;title&gt;FlyEnv&lt;/title&gt;")
  return {
    id: "escape-html", category: "converter", icon, label: () => tr("escapeHtmlTitle"),
    page: () => <Scroll testID="escape-html-scroll" class="min-h-0 flex-1">
      <View class={"gap-3 " + (windowSize().width >= 1280 ? "flex-row" : "flex-col")}>
        <Pane labels={encodePane} input={encodeInput()} result={escapeHtml(encodeInput())}
          onChange={value => encodeInput.set(value)} />
        <Pane labels={decodePane} input={decodeInput()} result={unescapeHtml(decodeInput())}
          onChange={value => decodeInput.set(value)} />
      </View>
    </Scroll>,
  }
}

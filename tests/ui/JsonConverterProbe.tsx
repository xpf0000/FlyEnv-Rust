import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Button } from "nsh/base"
import { createJsonConverterTool } from "../../src/modules/Tools/JsonConverter"
import type { JsonInput, JsonSplitInput } from "../../src/modules/Tools/Wire"

let releaseSlow: (() => void) | undefined
const saved = signal("")
const splitDescription = signal("Default 720")
let savedSplitWidth: number | null = null
const imported = signal<string | null>(null)
const client = {
  async specific(name: string, args: JsonInput | JsonSplitInput) {
    if (name === "jsonSplit") {
      if ("width" in args && args.width !== undefined) savedSplitWidth = args.width
      const width = savedSplitWidth ?? 720
      const hasSavedWidth = savedSplitWidth !== null
      splitDescription.set(hasSavedWidth ? `Saved ${width}` : `Default ${width}`)
      return { width, hasSavedWidth }
    }
    if (name !== "convertJson" || !("text" in args)) throw new Error("unexpected tools operation")
    if (args.text === '{"slow":true}') await new Promise<void>(resolve => { releaseSlow = resolve })
    const sortValue = (value: unknown): unknown => {
      if (Array.isArray(value)) return value.map(sortValue)
      if (value === null || typeof value !== "object") return value
      const record = value as Record<string, unknown>
      const keys = Object.keys(record)
      if (args.sort === "asc") keys.sort()
      if (args.sort === "desc") keys.sort().reverse()
      return Object.fromEntries(keys.map(key => [key, sortValue(record[key])]))
    }
    const sorted = sortValue(JSON.parse(args.text))
    return { text: args.target === "json-minify" ? JSON.stringify(sorted) : JSON.stringify(sorted, null, 4), detected: "JSON", language: "json" }
  },
} as never
const tool = createJsonConverterTool(client, {
  async importFile() { return imported() },
  async exportFile(name, text) { saved.set(name + "\n" + text); return true },
})
mount(() => <Window id="main"><View class="flex-1 p-3">
  <Button testID="fixture-empty-import" onPress={() => imported.set("")}><Text>Empty import</Text></Button>
  <Button testID="fixture-finish-slow" onPress={() => releaseSlow?.()}><Text>Finish slow</Text></Button>
  <Text testID="fixture-saved">{saved()}</Text><Text testID="fixture-split">{splitDescription()}</Text>{tool.page()}
</View></Window>)

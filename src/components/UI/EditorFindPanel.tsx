import { Text, View, type JSX } from "nsh"
import { t } from "../../lang"
import { Action, IconButton } from "./Buttons"
import { Field } from "./Fields"
import { faint } from "./styles"

export function EditorFindPanel(p: {
  kind: "config" | "log"
  width: number
  query: string
  matches: number
  change(value: string): void
  previous(): void
  next(): void
  close(): void
  children?: JSX.Element
}) {
  return (
    <View testID={p.kind + "-find-panel"}
      class="absolute top-0 right-0 flex-col gap-1 p-2 rounded-md border border-border bg-card shadow-md"
      style={{ width: Math.min(420, p.width) }}>
      <View class="flex-row flex-wrap items-center gap-1">
        <Field id={p.kind === "config" ? "config-find" : "log-search"} autoFocus
          placeholder={t("search")} value={p.query} onChange={p.change} onSubmit={p.next} />
        <Action id={p.kind + "-find-previous"} label="↑" onPress={p.previous} />
        <Action id={p.kind + "-find-next"} label="↓" onPress={p.next} />
        <Text class={faint}>{t("matches", { count: p.matches })}</Text>
        <IconButton id={p.kind === "config" ? "config-find-close" : "log-tools-close"}
          name="close" label={t("close")} onPress={p.close} />
      </View>
      <If when={p.kind === "config"}>
        <View class="flex-row flex-wrap items-center gap-1">{p.children}</View>
      </If>
    </View>
  )
}

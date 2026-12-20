import { Canvas, PanResponder, Scroll, signal, Text, View, type JSX } from "nsh"
import { Checkbox, Input } from "nsh/base"
import icon from "../../../../assets/icons/tools/regex-tester.svg"
import { font, Tip } from "../../../components/UI"
import { toolText as tr } from "../lang"
import { createStore, type Match } from "./Store"

const options = [
  ["g", "Global Search", "Global search"],
  ["i", "Case-Insensitive Search", "Case-insensitive search"],
  ["m", "Multiline", "Allows ^ and $ to match next to newline characters."],
  ["s", "Single Line", "Allows . to match newline characters."],
  ["u", "Unicode", "Unicode; treat a pattern as a sequence of Unicode code points."],
  ["v", "Unicode Sets", "An upgrade to the u mode with more Unicode features."],
]

function Card(p: { title: string; children: JSX.Element }) {
  return <View class="w-full shrink-0 rounded border border-border bg-card">
    <View class="h-[58px] justify-center border-b border-border px-5"><Text class={font}>{p.title}</Text></View>
    <View class="p-5">{p.children}</View>
  </View>
}

function Area(p: { id: string; title: string; rows: number; value: string; edit: (s: string) => void; error?: string }) {
  const height = signal(p.rows * 21 + 10)
  let start = 0
  const resize = PanResponder.create({
    onMoveShouldSetPanResponder: (_, { dy }) => Math.abs(dy) > 1,
    onPanResponderGrant: () => { start = height() },
    onPanResponderMove: (_, { dy }) => height.set(Math.max(31, start + dy)),
  })
  return <View class="mb-[18px] shrink-0">
    <Text class="mb-2 text-sm leading-[22px] text-foreground">{p.title}:</Text>
    <View class="relative">
      <Input multiline testID={p.id} accessibilityLabel={p.title} value={p.value} autoCapitalize="none"
        autoCorrect={false} placeholder={"Put the " + p.title.toLowerCase()} onChange={({ value }) => p.edit(value)}
        style={{ height: height() }} class={"w-full rounded border bg-card px-[11px] py-[5px] text-sm leading-[21px] text-foreground " +
          (p.error ? "border-error-label" : "border-input focus:border-primary")} />
      <View testID={p.id + "-resize"} class="absolute bottom-px right-px size-3 cursor-row-resize items-center justify-center" {...resize.panHandlers}>
        <View class="h-[4px] w-2 -rotate-45 border-b border-t border-muted-foreground" />
      </View>
    </View>
    <If when={!!p.error}><Text testID="regex-error" class="text-xs text-error-label">{p.error}</Text></If>
  </View>
}

const cell = "min-w-0 flex-1 px-3 text-sm leading-[23px] "
const describe = (items: Match["captures"]) => items.map(i => `"${i.name}" = ${i.value} [${i.start} - ${i.end}]`).join("\n")
function Results(p: { rows: Match[] }) {
  return <If when={p.rows.length > 0} else={<View class="h-10 flex-row items-center gap-2 rounded bg-brew-warning/10 px-4">
    <Text class="text-base text-warning">⚠</Text><Text class="text-sm text-warning">No match</Text>
  </View>}>
    <View class="h-[49px] flex-row items-center border-b border-border">
      <Each of={["Index", "Value", "Captures", "Groups"]} key={name => name}>
        {name => <Text class={cell + "font-semibold text-muted-foreground"}>{name()}</Text>}
      </Each>
    </View>
    <Each of={p.rows} key={row => row.index}>
      {row => <View testID={"regex-row-" + row().index} class="flex-row items-center border-b border-border py-3 hover:bg-accent">
        <Text class={cell + "text-foreground"}>{String(row().index)}</Text>
        <Text class={cell + "text-foreground"}>{row().value}</Text>
        <Text class={cell + "text-foreground"}>{describe(row().captures)}</Text>
        <Text class={cell + "text-foreground"}>{describe(row().groups)}</Text>
      </View>}
    </Each>
  </If>
}

export function createRegexTester() {
  let store: ReturnType<typeof createStore> | undefined
  function Page() {
    const s = store ??= createStore()
    return <View class="min-h-0 flex-1 px-3 pt-3">
      <Scroll testID="regex-scroll" class="min-h-0 flex-1">
        <View class="w-full gap-3">
          <Card title="Regex">
            <Area id="regex-pattern" title="Regex to test" rows={3} value={s.pattern()} edit={s.edit} error={s.error()} />
            <View class="mb-[18px] flex-row flex-wrap gap-x-[30px]">
              <Each of={options} key={item => item[0]}>{item => {
                const [key, title, tip] = item()
                const checked = () => s.flags().includes(key)
                return <View tooltip={<Tip text={tip} />}>
                  <Checkbox testID={"regex-" + key} checked={checked()} accessibilityHint={tip}
                    class="h-8 flex-row items-center gap-2 focus-visible:outline" onChange={() => s.toggle(key)}
                    indicatorClass="size-3.5 items-center justify-center rounded-sm border border-input checked:border-primary checked:bg-primary"
                    indicator={<Text class="text-xs text-primary-foreground">{checked() ? "✓" : ""}</Text>}>
                    <Text class={"text-sm " + (checked() ? "text-primary" : "text-foreground")}>{title} [{key}]</Text>
                  </Checkbox>
                </View>
              }}</Each>
            </View>
            <Area id="regex-text" title="Text to match" rows={5} value={s.text()} edit={s.input} />
          </Card>
          <Card title="Matches"><Results rows={s.rows()} /></Card>
          <Card title="Sample matching text"><Text testID="regex-sample" class="font-mono text-sm text-foreground">{s.sample()}</Text></Card>
          <Card title="Regex Diagram">
            <If when={!!s.graph()}>
              <Scroll horizontal testID="regex-diagram" style={{ height: s.graph()?.height }}>
                <Canvas style={{ width: s.graph()?.width, height: s.graph()?.height }} draw={ctx => s.graph()?.draw(ctx)} />
              </Scroll>
            </If>
          </Card>
        </View>
      </Scroll>
    </View>
  }
  return { id: "regex-tester", icon, category: "development", label: () => tr("regexTesterTitle"), page: () => <Page /> }
}

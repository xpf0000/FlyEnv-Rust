import { PanResponder, Scroll, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Input, Select } from "nsh/base"
import icon from "../../../assets/icons/tools/jwt.svg"
import { button, font } from "../../components/UI"
import type { ToolClient } from "./Client"
import { algorithms, createJwtStore } from "./JwtStore"
import type { JwtAlgorithm } from "./Wire"
import { toolText as tr } from "./lang"

const items = algorithms.map(value => ({ value, title: value }))
const label = "mb-2 text-sm leading-[22px] text-foreground"
type Fields = ReturnType<typeof createJwtStore>["encode"]

function Controls(p: {
  side: string
  fields: Fields
  select: (value: JwtAlgorithm) => void
  change: () => void
}) {
  const update = (value: string) => {
    p.fields.secret.set(value)
    p.change()
  }
  return <View class="mb-[18px] flex-row gap-3">
    <View class="min-w-0 flex-1">
      <Text class={label}>Algorithm:</Text>
      <Select testID={p.side + "-algorithm"} accessibilityLabel={p.side + " algorithm"}
        value={p.fields.algorithm()} items={items} onChange={({ value }) => {
          const option = algorithms.find(item => item === value)
          if (option) p.select(option)
        }}
        class="focus-visible:outline" popupClass="rounded border border-input bg-dialog py-1 shadow-md"
        itemClass="h-[34px] justify-center px-3 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
        trigger={<View class="h-8 flex-row items-center justify-between rounded border border-input bg-card px-3">
          <Text class={font}>{p.fields.algorithm()}</Text>
          <View class="mb-1 size-[7px] rotate-45 border-b border-r border-muted-foreground" />
        </View>} />
    </View>
    <View class="min-w-0 flex-1">
      <Text class={label}>Secret:</Text>
      <View class="group h-8 flex-row items-center overflow-hidden rounded border border-input bg-card focus-within:border-primary">
        <Input testID={p.side + "-secret"} accessibilityLabel={p.side + " secret"} value={p.fields.secret()}
          autoCapitalize="none" autoCorrect={false} onChange={({ value }) => update(value)}
          class="h-full min-w-0 flex-1 bg-transparent px-[11px] text-sm text-foreground" />
        <If when={!!p.fields.secret()}>
          <Button testID={p.side + "-clear"} accessibilityLabel={tr("clearSecret")}
            class="absolute right-1 size-6 items-center justify-center bg-card opacity-0 group-hover:opacity-100 group-focus-within:opacity-100"
            onPress={() => update("")}><Text class="text-sm text-muted-foreground">×</Text></Button>
        </If>
      </View>
    </View>
  </View>
}

function Area(p: {
  id: string
  title: string
  rows: number
  value: string
  placeholder?: string
  edit?: (text: string) => void
}) {
  const height = signal(p.rows * 21 + 10)
  let start = 0
  const resize = PanResponder.create({
    onMoveShouldSetPanResponder: (_, { dy }) => Math.abs(dy) > 1,
    onPanResponderGrant: () => { start = height() },
    onPanResponderMove: (_, { dy }) => height.set(Math.max(31, start + dy)),
  })
  return <View class="relative mb-[18px] shrink-0">
    <Text class={label}>{p.title}</Text>
    <Input testID={p.id} accessibilityLabel={p.title} multiline readonly={!p.edit} value={p.value}
      autoCorrect={false} autoCapitalize="none" placeholder={p.placeholder}
      class="w-full rounded border border-input bg-card px-[11px] py-[5px] text-sm leading-[21px] text-foreground focus:border-primary"
      style={{ height: height() }} onChange={({ value }) => p.edit?.(value)} />
    <View testID={p.id + "-resize"} class="absolute bottom-px right-px size-3 cursor-row-resize items-center justify-center" {...resize.panHandlers}>
      <View class="h-[4px] w-2 -rotate-45 border-b border-t border-muted-foreground" />
    </View>
  </View>
}

function Alert(p: { id: string; error?: string; verified?: boolean }) {
  const visible = signal(true)
  const color = () => p.error ? "text-error-label" : p.verified ? "text-success-label" : "text-warning"
  return <If when={visible()}>
    <View testID={p.id} class={"relative mb-4 flex-row items-center gap-2 rounded py-2 pl-4 pr-8 " +
      (p.error ? "bg-error-alert" : p.verified ? "bg-success-alert" : "bg-brew-warning/10")}>
      <Text class={"text-base " + color()}>{p.error ? "⊗" : p.verified ? "✓" : "⚠"}</Text>
      <Text class={"min-w-0 flex-1 text-sm leading-6 " + color()}>{p.error || (p.verified ? "Signature verified" : "Signature invalid")}</Text>
      <Button testID={p.id + "-close"} class="absolute right-1 top-1 size-6 items-center justify-center" onPress={() => visible.set(false)}>
        <Text class="text-sm text-muted-foreground">×</Text>
      </Button>
    </View>
  </If>
}

function Card(p: { title: string; children: JSX.Element }) {
  return <View testID={"jwt-" + p.title} class={"min-w-0 shrink-0 rounded border border-border bg-card " +
    (windowSize().width >= 1280 ? "flex-1" : "w-full")}>
    <View class="h-[58px] justify-center border-b border-border px-5">
      <Text class={font}>{p.title}</Text>
    </View>
    <View class="p-5">{p.children}</View>
  </View>
}

export function createJwtTool(client: ToolClient) {
  let store: ReturnType<typeof createJwtStore> | undefined
  function Page() {
    const { encode, decode, verified, create, verify, transfer } = store ??= createJwtStore(client)
    return <Scroll testID="jwt-scroll" class="min-h-0 flex-1">
      <View class={"w-full min-w-0 gap-3 " + (windowSize().width >= 1280 ? "flex-row" : "flex-col")}>
        <Card title="Encode">
          <Controls side="encode" fields={encode} select={create} change={() => create()} />
          <Area id="jwt-header" title="Header:" rows={5} placeholder="JWT header JSON" value={encode.header()}
            edit={value => { encode.header.set(value); create() }} />
          <Area id="jwt-payload" title="Payload:" rows={8} placeholder="JWT payload JSON" value={encode.payload()}
            edit={value => { encode.payload.set(value); create() }} />
          <If when={!!encode.error()}><Alert id="encode-error" error={encode.error()} /></If>
          <Area id="jwt-output" title="JWT:" rows={5} value={encode.token()} />
          <Button testID="jwt-transfer" class={button + " h-8 self-center rounded border border-input bg-card px-4"}
            onPress={() => void transfer()}><Text class={font}>Decode This Token</Text></Button>
        </Card>
        <Card title="Decode">
          <Controls side="decode" fields={decode} select={value => { decode.algorithm.set(value); void verify() }} change={() => void verify()} />
          <Area id="jwt-input" title="JWT:" rows={6} placeholder="Paste JWT here" value={decode.token()}
            edit={value => { decode.token.set(value); void verify() }} />
          <If when={!!decode.error()} else={<Alert id="decode-status" verified={verified()} />}>
            <Alert id="decode-error" error={decode.error()} />
          </If>
          <Area id="jwt-read-header" title="Header:" rows={5} value={decode.header()} />
          <Area id="jwt-read-payload" title="Payload:" rows={8} value={decode.payload()} />
        </Card>
      </View>
    </Scroll>
  }
  return { id: "jwt-encoder-decoder", category: "crypto", icon, label: () => tr("jwtTitle"), page: () => <Page /> }
}

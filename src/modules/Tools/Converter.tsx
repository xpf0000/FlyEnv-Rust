import { Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Editor, Input } from "nsh/base"
import base64Icon from "../../../assets/icons/tools/base64.svg"
import urlIcon from "../../../assets/icons/tools/url.svg"
import { Action, button, Empty, font, outline, row, Toggle } from "../../components/UI"
import { t } from "../../lang"
import { settings } from "../../store/Preferences"
import { copyValue, queryTool, type ToolClient } from "./Client"
import { toolText as tr } from "./lang"
import type { Direction, Parameter, UrlParts } from "./Wire"

export function createBase64Tool(client: ToolClient) {
  return createTextConverter(client, false)
}

export function createUriTool(client: ToolClient) {
  return createTextConverter(client, true)
}

function createTextConverter(client: ToolClient, uri: boolean) {
  const prefix = uri ? "uri" : "base64"
  const encode = { text: signal(uri ? "Hello world :)" : ""), safe: signal(false), result: signal(""), error: signal(false) }
  const decode = { text: signal(uri ? "Hello%20world%20%3A)" : ""), safe: signal(false), result: signal(""), error: signal(false) }
  const Pane = (p: { direction: Direction; state: typeof encode }) => {
    const state = p.state
    const dir = p.direction
    queryTool(() => {
      const text = state.text(), urlSafe = state.safe()
      state.result.set("")
      state.error.set(false)
      return () => uri ? client.specific("convertUriComponent", { direction: dir, text })
        : client.specific("convertBase64", { direction: dir, text, urlSafe })
    }, result => {
      state.result.set(result?.text ?? "")
      state.error.set(!result)
    })
    const directionLabel = dir === "encode" ? "Encode" : "Decode"
    const inputLabel = () => tr(uri ? "uriInput" + directionLabel : "input" + directionLabel)
    const resultLabel = () => tr(uri ? "uriResult" + directionLabel : "result" + directionLabel)
    return <View class={outline + " min-w-0 flex-1 gap-3 p-4"}>
      <Text class="text-base font-semibold text-foreground">{tr(uri ? "uri" + directionLabel : dir)}</Text>
      <If when={!uri}>
        <View class={row}>
          <Text class={font}>{tr(dir + "UrlSafe")}</Text>
          <Toggle id={"base64-" + dir + "-url-safe"} checked={state.safe()} label={tr(dir + "UrlSafe")}
            onChange={() => state.safe.set(!state.safe())} preference />
        </View>
      </If>
      <Text class={font}>{inputLabel()}</Text>
      <View class="h-[128px] overflow-hidden rounded border border-input">
        <Editor fontFamily={settings().appFont || "system-ui"} testID={prefix + "-" + dir + "-input"} accessibilityLabel={inputLabel()} value={state.text()}
          class="flex-1" onChange={({ value }) => state.text.set(value)} softWrap />
      </View>
      <Text class={font}>{resultLabel()}</Text>
      <View class="h-[128px] overflow-hidden rounded border border-input">
        <Editor fontFamily={settings().appFont || "system-ui"} testID={prefix + "-" + dir + "-result"} accessibilityLabel={resultLabel()}
          value={state.result()} class="flex-1" readOnly softWrap />
      </View>
      <If when={state.error()}><Text class="text-sm text-destructive">{tr(uri ? "invalidUri" : "invalidBase64")}</Text></If>
      <Action id={prefix + "-" + dir + "-copy"} label={t("copy")} disabled={!state.result()} onPress={() => copyValue(state.result())} />
    </View>
  }
  return {
    id: uri ? "url-encode" : "base64-string-converter", icon: uri ? urlIcon : base64Icon,
    category: "converter", label: () => tr(prefix),
    page: () => <Scroll class="flex-1">
      <View class={"gap-3 " + (windowSize().width >= 1250 ? "flex-row" : "flex-col")}>
        <Pane direction="encode" state={encode} />
        <Pane direction="decode" state={decode} />
      </View>
    </Scroll>,
  }
}

export function QueryParameter(p: { parameter: Parameter }) {
  const key = () => encodeURIComponent(p.parameter.name)
  return <View class={windowSize().width < 960 ? "gap-1" : row}>
    <Each of={["name", "value"] as const} key={field => field}>
      {field => <View class={row + " min-w-0 flex-1"}>
        <Input testID={field() === "name" ? "url-query-name-" + key() : "url-param-" + p.parameter.name}
          readonly class={queryFieldStyle} accessibilityLabel={tr(field() === "name" ? "queryName" : "queryValue")}
          value={p.parameter[field()]} />
        <Button testID={"url-copy-query-" + field() + "-" + key()}
          accessibilityLabel={tr(field() === "name" ? "copyQueryName" : "copyQueryValue") + " · " + p.parameter.name}
          class={button + " shrink-0 h-8 px-3 border border-border bg-card"}
          onPress={() => copyValue(p.parameter[field()])}>
          <Text class="text-xs text-foreground">{t("copy")}</Text>
        </Button>
      </View>}
    </Each>
  </View>
}

const queryFieldStyle = "min-w-0 flex-1 h-8 rounded border border-input bg-background px-2 text-sm text-foreground"

const fields = ["protocol", "username", "password", "hostname", "port", "pathname", "search"] as const

export function createUrlTool(client: ToolClient) {
  const url = signal("https://me:pwd@www.macphpstudy.com:3000/sponsor.html?key1=value&key2=value2#thanks")
  const result = signal<UrlParts | undefined>(undefined)
  const error = signal(false)
  function Page() {
    queryTool(() => {
      const value = url()
      error.set(false)
      return () => client.specific("parseUrl", { url: value })
    }, (value) => { result.set(value); error.set(!value) })
    return <Scroll class="flex-1">
      <View class={outline + " gap-3 p-4"}>
        <Text class={font}>{tr("urlField")}</Text>
        <Input testID="url-parse-input" accessibilityLabel={tr("urlField")} class={queryFieldStyle}
          value={url()} onChange={({ value }) => url.set(value)} />
        <If when={error()}><Empty label={tr("invalidUrl")} /></If>
        <If when={!!result()}>
          <Each of={fields} key={key => key}>
            {field => <View class={row}>
              <Text class={font + " w-24 shrink-0"}>{tr(field() === "search" ? "searchValue" : field())}</Text>
              <Input testID={"url-" + field()} class={queryFieldStyle} value={result()?.[field()] ?? ""} readonly />
              <Action label={t("copy")} onPress={() => copyValue(result()?.[field()] ?? "")} />
            </View>}
          </Each>
          <Each of={result()?.params ?? []} key={field => field.name}>
            {item => <QueryParameter parameter={item()} />}
          </Each>
        </If>
      </View>
    </Scroll>
  }
  return { id: "url-parse", icon: urlIcon, category: "web", label: () => tr("url"), page: () => <Page /> }
}

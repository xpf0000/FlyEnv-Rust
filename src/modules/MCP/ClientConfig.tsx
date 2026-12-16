import { Clipboard, effect, Scroll, signal, Text, untracked, View } from "nsh"
import { Button } from "nsh/base"
import { header, secondary } from "../../components/AiGateway/Controls"
import { button, font, panel, Segments } from "../../components/UI"
import { notify } from "../../core/Notification"
import { label } from "./lang"
import { buildHttpClientConfigSnippet, buildStdioClientConfigSnippet, getMcpServerUrl, type MCPHttpClientFlag } from "./Snippets"
import type { State } from "./State"

const clients: { title: string; value: MCPHttpClientFlag }[] = [
  { title: "Claude Code", value: "claudeCode" },
  { title: "Antigravity CLI", value: "antigravity" },
  { title: "Codex", value: "codex" },
  { title: "GitHub Copilot CLI", value: "copilotCli" },
  { title: "OpenCode", value: "openCode" },
  { title: "Kimi", value: "kimi" },
]
const hint = "text-sm text-gray-500 leading-5 mb-3"

export function ClientConfig(p: { state: State }) {
  const s = p.state
  const active = signal("http")
  const client = signal<MCPHttpClientFlag>("claudeCode")
  const http = () => active() === "http"
  effect(() => { untracked(() => { void s.bridge() }) })
  function snippet() {
    const config = s.config()
    if (!config || (!http() && !s.bridgePath())) return ""
    const url = getMcpServerUrl(config)
    return http()
      ? buildHttpClientConfigSnippet(client(), url, config.token)
      : buildStdioClientConfigSnippet(s.bridgePath(), url, config.token)
  }
  async function copy() {
    const text = snippet()
    if (!text) return
    try {
      if (await Clipboard.writeText(text) === "written") { notify("mcp.copied"); return }
    } catch { /* Never include the clipboard contents in a failure notice. */ }
    notify("mcp.fail", undefined, true)
  }
  return <View class={panel + " shadow-md"}>
    <View class={header}>
      <Text class={font + " leading-[24.5px]"}>{label("clientConfig")}</Text>
      <Segments joined="small" onCard id="mcp-transport" value={active()} onChange={active.set}
        items={[{ title: "HTTP", value: "http" }, { title: "stdio", value: "stdio" }]} />
    </View>
    <Scroll class="min-h-0 flex-1">
      <View class="p-5">
        <Text class={hint}>{label(http() ? "configHint" : "stdioConfigHint")}</Text>
        <If when={http()}>
          <View class="mb-3">
            <Segments joined="small" onCard id="mcp-client" value={client()} items={clients}
              onChange={value => client.set(value as MCPHttpClientFlag)} />
          </View>
        </If>
        <View class="relative bg-gray-900 rounded-md p-4">
          <Scroll horizontal>
            <Text class="font-mono text-gray-100 text-xs leading-[19.5px]">{snippet()}</Text>
          </Scroll>
          <Button testID="mcp-copy" class={button + " absolute top-2 right-2 h-6 px-[11px] rounded border border-form-border bg-card"}
            onPress={copy} disabled={!snippet()}>
            <Text class="text-xs text-dialog-foreground">{label("copyConfig")}</Text>
          </Button>
        </View>
        <If when={http()} else={<Text class="text-xs text-orange-500 leading-4 mt-3">{label("stdioConfigTip")}</Text>}>
          <View class="my-6 border-t border-border" />
          <Text class={hint}>{label("addToClientTip")}</Text>
          <View class="flex-row gap-3 flex-wrap">
            <Each of={clients} key={item => item.value}>{item =>
              <Button testID={"mcp-add-" + item().value} class={secondary}
                disabled={!s.config() || s.adding().includes(item().value)} onPress={() => void s.oneClick(item().value)}>
                <Text class="text-sm text-dialog-foreground">{label("addToClient", { client: item().title })}</Text>
              </Button>
            }</Each>
          </View>
        </If>
      </View>
    </Scroll>
  </View>
}

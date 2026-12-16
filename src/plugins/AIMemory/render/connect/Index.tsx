// FlyEnv c39c72d MemoryConnect.vue and connect.css
import { Image, Scroll, signal, Text, View } from "nsh"
import { Button, Radio, RadioGroup } from "nsh/base"
import { MemoryT as T } from "../lang"
import { MemoryManager as memory } from "../manager"
import { MemoryConnectManager as connect } from "./connect-manager"
import { body, client, clients, current, complete, operation, small } from "./clients"
import type { ConnectTransport } from "./connect-controller"
import { Advanced } from "./Advanced"
import { Automatic, Manual } from "./Preview"
import Shield from "./Shield.svg"

function Option(p: { index: number; narrow: boolean }) {
  const item = () => clients[p.index]
  const generic = () => item().id === "generic"
  const label = () => generic() ? T("connectOtherClient") : item().name
  const selected = () => client.value === item().id
  function select() {
    if (connect.busy || selected()) return
    client.value = item().id
    if (generic()) void connect.loadSnippets()
  }
  return <Radio testID={"memory-client-" + item().id} disabled={connect.busy} checked={selected()}
    accessibilityLabel={label()} onChange={select}
    class={"flex-row items-center border rounded-lg focus-visible:outline " +
      (generic() ? "min-h-16 " : "flex-1 min-w-0 min-h-20 ") + (p.narrow ? "p-2.5 gap-2 " : "py-3 px-2 gap-1.5 ") +
      (selected() ? "border-memory-action/55 bg-memory-action/5" : "border-memory-soft/5 bg-memory-option hover:border-memory-action/40")}>
    <Image src={item().logo} style={{objectFit:"contain"}} class={"shrink-0 tint-memory-text " + (p.narrow ? "size-6" : "size-7")} />
    <View class={"flex-1 min-w-0 gap-y-1 " + (generic() ? "flex-row items-center flex-wrap gap-x-3" : "")}>
      <Text class="text-sm font-medium leading-[19.6px] text-memory-text">{label()}</Text>
      <Text class={small + "text-memory-subtle"}>{T(generic() ? "connectGenericHint" : "connectAutomaticHint")}</Text>
    </View>
    <View class={"size-[13px] shrink-0 items-center justify-center rounded-full border " +
      (selected() ? "border-memory-gold" : "border-memory-subtle/60")}>
      <If when={selected()}><View class="size-1.5 rounded-full bg-memory-gold" /></If>
    </View>
  </Radio>
}

function Action() {
  const label = () => connect.busy ? T("connectRunning") :
    complete() && connect.serviceReady ? current().name + " · " + T("connectConfigured") :
    operation()?.status === "partial" || operation()?.status === "failed" ? T("connectRetry") :
    T("connectOneClick") + " " + current().name
  const tone = () => complete() ? "text-memory-healthy" : "text-memory-on-gold"
  return <View class="mt-5">
    <Button testID="memory-connect-run" accessibilityLabel={label()} disabled={connect.busy || (complete() && connect.serviceReady)}
      class={"flex-row items-center justify-center min-h-11 py-2 px-3.5 gap-2.5 rounded-[7px] border focus-visible:outline " +
        (complete() ? "bg-memory-healthy/15 border-memory-healthy/25" : "bg-memory-action border-memory-gold hover:bg-memory-gold") +
        (connect.busy ? " opacity-50" : "")}
      onPress={() => { if (client.value !== "generic") void connect.connect(client.value) }}>
      <Text class={"text-xl leading-8 " + tone()}>{complete() ? "✓" : "↗"}</Text>
      <Text class={body + "flex-1 font-semibold " + tone()}>{label()}</Text>
      <If when={!complete()}><Text class={body + tone()}>→</Text></If>
    </Button>
    <Text class={small + "text-memory-subtle mt-2.5"}>{T(complete() ? "connectNewSession" : "connectOnce")}</Text>
  </View>
}

export function Connect() {
  const width = signal(880)
  const stacked = () => width() <= 850
  const narrow = () => width() <= 560
  const rows = () => stacked() && !narrow() ? [[0,1,2],[3,4,5]] : [[0,1],[2,3],[4,5]]
  const transport = signal<ConnectTransport>("http")
  if (client.value === "generic") void connect.loadSnippets()
  void connect.refreshStatus()
  void memory.loadProjects()
  return <View testID="memory-connect" class="flex-1 min-h-0 min-w-0 w-full rounded-xl border border-memory-stroke/15 overflow-hidden bg-memory-bg"
    onLayout={e => width.set(e.bounds.size.width - 2)}>
    <Scroll testID="memory-connect-scroll" class="flex-1 min-h-0">
      <View class={narrow() ? "p-4" : "p-5"}>
        <View class={"flex-row justify-between mb-5 " + (stacked() ? "items-start flex-wrap " : "items-end ") + (narrow() ? "gap-3" : "gap-5")}>
          <View class="min-w-0">
            <Text class="text-[11px] text-memory-hint font-mono" style={{letterSpacing:1.76}}>CONNECT YOUR AGENT</Text>
            <Text class={"font-medium text-memory-heading my-2 " + (narrow() ? "text-2xl leading-[33.6px]" : "text-[26px] leading-[36.4px]")}>{T("connectHeading")}</Text>
            <Text class={body + "text-memory-muted"}>{T("connectSubheading")}</Text>
          </View>
          <View class="flex-row items-center gap-2 pb-[3px]">
            <View class="size-1.5 bg-memory-subtle rounded-full" />
            <Text class={small + "text-memory-subtle"}>{T(connect.serviceReady ? "connectServiceReady" : "connectServiceWaiting")}</Text>
          </View>
        </View>
        <View class={"rounded-xl border border-memory-stroke/15 overflow-hidden bg-memory-panel " + (stacked() ? "" : "flex-row")}>
          <View class={"border-memory-stroke/15 " + (narrow() ? "p-4 " : "p-5 ") +
            (stacked() ? "border-b" : "border-r min-w-[330px] w-[42.5%]")}>
            <Text class={body + "font-medium text-memory-text"}>{T("connectChooseAgent")}</Text>
            <RadioGroup axis="vertical" accessibilityLabel={T("connectChooseAgent")} class="mt-3.5 gap-2.5">
              <Each of={rows()} key={row => row.join("-")}>{row =>
                <View class="flex-row gap-2.5">
                  <Each of={row()} key={index => index}>{index =>
                    <Option index={index()} narrow={narrow()} />
                  }</Each>
                </View>
              }</Each>
              <Option index={6} narrow={narrow()} />
            </RadioGroup>
            <View class="flex-row items-center gap-3 mt-[18px] pt-4 border-t border-memory-stroke/12">
              <Image src={Shield} class="size-[22px] shrink-0 tint-memory-action" />
              <View class="flex-1 min-w-0">
                <Text class={body + "font-medium text-memory-hint"}>{T("connectGlobal")}</Text>
                <Text class={small + "mt-1 text-memory-subtle"}>{T("connectGlobalHelp")}</Text>
              </View>
            </View>
            <If when={client.value !== "generic"}><Action /></If>
          </View>
          <View class={"min-w-0 bg-memory-preview " + (narrow() ? "p-4 " : "p-5 ") + (stacked() ? "" : "flex-1")}>
            <If when={client.value === "generic"} else={<Automatic stacked={stacked()} narrow={narrow()} />}>
              <Manual transport={transport()} change={transport.set} />
            </If>
          </View>
        </View>
        <Advanced stacked={stacked()} />
      </View>
    </Scroll>
  </View>
}

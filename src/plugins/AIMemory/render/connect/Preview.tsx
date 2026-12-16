import { Image, reduceMotion, Scroll, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Tip } from "../../../../components/UI"
import { MemoryT as T } from "../lang"
import { MemoryConnectManager as connect } from "./connect-manager"
import { body, complete, current, operation, pathStyle, small } from "./clients"
import type { ConnectStep, ConnectTransport } from "./connect-controller"
import Loading from "../../../../../assets/icons/element-plus/Loading.svg"

function Caption(p: { manual?: boolean }) {
  const label = () => p.manual ? "connectOtherMcp" : operation()?.status === "running" ? "connectRunning" :
    complete() ? "connectConfigured" : operation()?.status === "partial" ? "connectPartialLabel" : "connectWaiting"
  return <View class="flex-row items-center justify-between flex-wrap gap-3">
    <Text class="text-[11px] font-mono text-memory-subtle" style={{letterSpacing:.88}}>
      {p.manual ? "MANUAL CONNECTION" : "LOCAL MEMORY CONNECTION"}
    </Text>
    <View class={"border rounded-[5px] px-2 py-1 " + (complete() ? "bg-memory-healthy/5 border-memory-healthy/30" : "border-memory-subtle/15")}>
      <Text class="text-xs leading-[18px] text-memory-healthy">{T(label())}</Text>
    </View>
  </View>
}

function Diagram(p: { stacked: boolean; narrow: boolean }) {
  const caption = () => small + "mt-[5px] text-center text-memory-subtle " + (p.narrow ? "max-w-[135px]" : "max-w-[190px]")
  return <View class={"my-6 py-2.5 flex-row justify-center items-center gap-1 " + (p.stacked ? "min-h-[180px]" : "flex-1 min-h-[200px]")}>
    <View class="items-center min-w-[90px] shrink">
      <View class="size-16 items-center justify-center rounded-full border border-memory-action/45">
        <View class="absolute -inset-[9px] rounded-full border border-memory-action/10" />
        <View class="absolute inset-y-1 -inset-x-[15px] rotate-[35deg] rounded-full border border-memory-action/20" />
        <View class="absolute top-[15px] right-px size-1 rounded-full bg-memory-gold" />
        <Text class="text-[26px] font-mono text-memory-gold">M</Text>
      </View>
      <Text class="text-[15px] leading-6 font-medium mt-3.5 text-memory-text">AI Memory</Text>
      <Text class={caption()}>{T("connectAcrossProjects")}</Text>
    </View>
    <View class="flex-1 min-w-[30px] max-w-[150px] mx-[3px] h-px -top-[25px]">
      <View class={"flex-row items-center justify-between h-px " + (complete() ? "bg-memory-healthy/60" : "bg-memory-stroke/30")}>
        <View class="size-[5px] rounded-full bg-memory-preview border border-memory-stroke" />
        <If when={operation()?.status === "running"}>
          <View class={"size-[3px] rounded-full bg-memory-gold " + (reduceMotion() ? "" : "animate-pulse")} />
          <View class={"size-[3px] rounded-full bg-memory-gold " + (reduceMotion() ? "" : "animate-pulse")} />
        </If>
        <View class="size-[5px] rounded-full bg-memory-preview border border-memory-stroke" />
      </View>
      <Text class="absolute top-3 w-full text-center text-[11px] text-memory-hint">{T(complete() ? "connectWireDone" : "connectWire")}</Text>
    </View>
    <View class="items-center min-w-[90px] shrink">
      <View class="size-16 items-center justify-center rounded-[15px] border border-memory-subtle/15 bg-memory-subtle/5">
        <Image src={current().logo} class="size-[34px] tint-memory-text" />
      </View>
      <Text class="text-[15px] leading-6 text-center font-medium mt-3.5 text-memory-text">{current().name}</Text>
      <Text class={caption()}>{T("connectYourAgent")}</Text>
    </View>
  </View>
}

const stepLabel = (step?: ConnectStep) => step === "done" ? "connectStepDone" : step === "running" ? "connectStepRunning" :
  step === "failed" ? "connectStepFailed" : step === "unknown" ? "connectStepUnknown" : "connectStepAutomatic"

function Step(p: { index: number; title: string; narrow: boolean }) {
  const step = () => operation()?.steps[p.index]
  const failed = () => step() === "failed" || step() === "unknown"
  const tone = () => failed() ? "text-memory-danger" : step() === "done" ? "text-memory-healthy" :
    step() === "running" ? "text-memory-gold" : "text-memory-muted"
  return <View class="flex-row items-center gap-2.5 min-h-12 border-b border-memory-subtle/10"
    tooltip={p.index === 2 && operation()?.rulesPath ? <Tip text={operation()!.rulesPath!} /> : undefined}>
    <If when={step() === "running"} else={
      <View class={"size-4 rounded-full border items-center justify-center " + (step() === "done" ? "border-memory-healthy" : "border-memory-subtle/30")}>
        <Text class={"text-[11px] " + tone()}>{step() === "done" ? "✓" : failed() ? "!" : ""}</Text>
      </View>}>
      <Image src={Loading} class={"size-4 tint-memory-gold " + (reduceMotion() ? "" : "animate-spin")} />
    </If>
    <Text class={"flex-1 " + (p.narrow ? "text-[13px] " : body) + tone()}>{p.title}</Text>
    <Text class={small + "text-memory-subtle"}>{T(stepLabel(step()))}</Text>
  </View>
}

export function Automatic(p: { stacked: boolean; narrow: boolean }) {
  return <View class={p.stacked ? "" : "flex-1"}>
    <Caption />
    <Diagram stacked={p.stacked} narrow={p.narrow} />
    <View class="flex-row items-center gap-3 pb-3 border-b border-memory-subtle/15">
      <Text class={body + "font-medium flex-1 text-memory-text"}>{T(complete() ? "connectComplete" : "connectAutomatic")}</Text>
      <Text class="text-xs font-mono text-memory-subtle">{(operation()?.steps.filter(step => step === "done").length ?? 0) + " / 3"}</Text>
    </View>
    <Step index={0} narrow={p.narrow} title={T("connectPrepareService")} />
    <Step index={1} narrow={p.narrow} title={T("connectConfigureClient") + " " + current().name} />
    <Step index={2} narrow={p.narrow} title={T("connectGlobalRules")} />
    <View class="flex-row gap-2 mt-4">
      <Text class="text-memory-gold">✧</Text>
      <Text class="flex-1 text-xs leading-[20.4px] text-memory-subtle">{T(operation()?.status === "partial" ? "connectPartial" :
        complete() ? "connectNotVerified" : operation()?.status === "failed" ? "connectFailed" : "connectPreserve")}</Text>
    </View>
    <If when={operation()?.errorCode}><Text class="text-[13px] text-memory-danger my-2">{T(operation()!.errorCode!)}</Text></If>
    <If when={operation()?.rulesPath}><Text class={pathStyle}>{operation()?.rulesPath}</Text></If>
  </View>
}

function ManualTitle(p: { number: string; label: string }) {
  return <View class="flex-row items-center gap-2.5">
    <Text class="font-mono text-xs text-memory-gold">{p.number}</Text>
    <Text class="text-[15px] font-medium text-memory-text">{T(p.label)}</Text>
  </View>
}

export function Manual(p: { transport: ConnectTransport; change(value: ConnectTransport): void }) {
  const feedback = () => connect.feedback["config:" + p.transport]
  const snippet = () => connect.snippets[p.transport]
  return <View accessibilityLabel={T("connectGeneric")}>
    <Caption manual />
    <Text class="my-5 text-xl leading-[30px] text-memory-text font-medium">{T("connectGenericHeading")}</Text>
    <View class="flex-row flex-wrap items-center justify-between gap-2.5">
      <ManualTitle number="01" label="connectAddMcp" />
      <View class="flex-row gap-[3px] p-[3px] border border-memory-stroke/20 rounded-md" accessibilityLabel={T("connectTransport")}>
        <Each of={["http", "stdio"] as ConnectTransport[]} key={mode => mode}>{mode =>
          <Button testID={"memory-connect-" + mode()} disabled={connect.busy} accessibilityState={{selected:p.transport === mode()}}
            onPress={() => p.change(mode())} class={"px-2.5 py-1 rounded focus-visible:outline " + (p.transport === mode() ? "bg-memory-gold/15" : "")}>
            <Text class={"text-[13px] " + (p.transport === mode() ? "text-memory-gold" : "text-memory-faint")}>{mode() === "http" ? "HTTP" : "stdio"}</Text>
          </Button>
        }</Each>
      </View>
    </View>
    <Text class="text-sm leading-[23.8px] text-memory-muted my-2.5">{T(p.transport === "http" ? "connectHttpHelp" : "connectStdioHelp")}</Text>
    <View class="rounded-[7px] overflow-hidden border border-memory-stroke/20">
      <View class="flex-row gap-2.5 items-center justify-between bg-memory-panel px-3.5 py-2.5">
        <Text class="text-xs font-mono text-memory-muted">{p.transport === "http" ? "Streamable HTTP · JSON" : "stdio · JSON"}</Text>
        <Button testID="memory-copy-config" disabled={!snippet()} onPress={() => void connect.copyConfig(p.transport)}
          class="p-0.5 focus-visible:outline disabled:opacity-50">
          <Text class={body + "text-memory-gold"}>{T("connectCopyConfig")}</Text>
        </Button>
      </View>
      <Scroll focusable accessibilityLabel={T("connectGeneric")} class="min-h-20 max-h-[350px] border-t border-memory-stroke/20 bg-memory-bg focus-visible:outline">
        <View class="p-4" selectable>
          <Text class="font-mono text-xs leading-[20.4px] text-memory-text select-text">{snippet() ||
            T(connect.snippetBusy ? "connectLoadingConfig" : connect.snippetErrors[p.transport] ?? "config_unavailable")}</Text>
        </View>
      </Scroll>
    </View>
    <Text class={small + "text-memory-faint my-2"}>{T("connectKeepRunning")}</Text>
    <If when={feedback()}><Text class="text-[13px] mt-2 text-memory-healthy">{T(feedback())}</Text></If>
    <View class="mt-5 pt-[18px] border-t border-memory-stroke/15">
      <View class="flex-row flex-wrap justify-between items-center gap-2.5">
        <ManualTitle number="02" label="connectAddRules" />
        <Button testID="memory-copy-rules" onPress={() => void connect.copyRules()} class="p-0.5 focus-visible:outline">
          <Text class={body + "text-memory-gold"}>{T("copyRules")}</Text>
        </Button>
      </View>
      <Text class="text-sm leading-[23.8px] text-memory-muted my-2.5">{T("connectGenericRulesHelp")}</Text>
      <If when={connect.feedback.rules}><Text class="text-[13px] mt-2 text-memory-healthy">{T(connect.feedback.rules)}</Text></If>
    </View>
    <View class="mt-[18px] flex-row gap-2">
      <Text class="text-memory-gold">✧</Text>
      <Text class="flex-1 text-xs text-memory-muted leading-[21.6px]">{T("connectGenericFooter")}</Text>
    </View>
  </View>
}

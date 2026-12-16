import { Image, openUrl, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { font, panel, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { fail } from "../../core/Notification"
import { GatewayActions, gatewayLabel } from "../../components/AiGateway/Actions"
import catalog from "../../../contracts/hermes-commands.json"
import { header, link, primary, Refresh, Task } from "./Controls"
import { label } from "./lang"
import type { HermesState } from "./State"

export function Service(p: { state: HermesState }) {
  const state = p.state
  const active = signal<string[]>(["common.category.basicInfo"])
  return <View testID="hermes-service" class={panel + " shadow-md"}>
    <View class={header}>
      <View class="flex-row items-center">
        <Text class={font}>Hermes-Agent</Text>
        <Button testID="hermes-home" class={link + " size-6 ml-2"} tooltip={<Tip text={label("hermes.HermesOfficialWebsite")} />}
          accessibilityLabel={label("hermes.HermesOfficialWebsite")} onPress={() => void openUrl("https://hermes-agent.nousresearch.com/").catch(fail)}>
          <Image src={icon("http")} class="size-5 tint-foreground group-hover:tint-primary" />
        </Button>
      </View>
      <Refresh id="hermes-refresh" busy={state.loading()} disabled={state.task.active()} refresh={() => void state.refresh()} />
    </View>
    <If when={state.task.active()}><Task state={state} /></If>
    <If when={!state.task.active() && !state.installed() && !state.loading()}>
      <View testID="hermes-missing" class="p-5">
        <Text class="font-mono text-sm leading-[24.5px] text-foreground">{label("hermes.notInstalled")}</Text>
        <Button testID="hermes-install" class={primary + " mt-5 self-start"}
          onPress={() => state.start("install", "", () => void state.refresh())}>
          <Text class="text-sm text-primary-foreground">{label("base.install")}</Text>
        </Button>
      </View>
    </If>
    <If when={!state.task.active() && !state.installed() && state.loading()}>
      <View class="flex-1 items-center justify-center"><Image src={icon("Loading")} class="size-10 tint-primary animate-spin" /></View>
    </If>
    <If when={!state.task.active() && state.installed()}>
      <View class="flex-1 min-h-0 min-w-0 p-5 overflow-hidden">
        <View class="shrink-0 mb-[18px]">
          <Text class={gatewayLabel}>{"Hermes " + label("base.version")}</Text>
          <Text testID="hermes-version" class="text-sm leading-[22.75px] text-dialog-foreground/85 select-text">{state.version()}</Text>
        </View>
        <GatewayActions id="hermes" active={active} categories={catalog.categories} label={label}
          loading={state.loading} running={state.running} toggle={state.service.toggle}
          command={item => state.start("command", item.label, () => { if (item.needRefresh) void state.refresh() })} />
      </View>
    </If>
  </View>
}

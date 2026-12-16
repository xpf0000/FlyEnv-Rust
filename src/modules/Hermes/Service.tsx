import { Image, openUrl, reduceMotion, Scroll, signal, Text, View } from "nsh"
import { Accordion, AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger, Button, Tooltip } from "nsh/base"
import { button, font, panel, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import catalog from "../../../contracts/hermes-commands.json"
import { header, link, primary, Refresh, Task } from "./Controls"
import { label } from "./lang"
import type { HermesState } from "./State"

const formLabel = "text-sm text-dialog-foreground leading-[22px] mb-2"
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
          <Text class={formLabel}>{"Hermes " + label("base.version")}</Text>
          <Text testID="hermes-version" class="text-sm leading-[22.75px] text-dialog-foreground/85 select-text">{state.version()}</Text>
        </View>
        <View class="shrink-0 mb-[18px]">
          <Text class={formLabel}>{label("common.gateway.status")}</Text>
          <Text class={"text-sm leading-8 " + (state.running() ? "text-[#01cc74]" : "text-foreground")}>
            {label(state.running() ? "common.gateway.running" : "common.gateway.stopped")}
          </Text>
        </View>
        <View class="shrink-0 h-[26px] mb-[18px] justify-center items-start">
          <Button testID={state.running() ? "hermes-stop" : "hermes-start"} class={link + " size-5"} disabled={state.loading()}
            accessibilityLabel={t(state.running() ? "stop" : "start")} onPress={state.service.toggle}>
            <Image src={icon(state.loading() ? "Loading" : state.running() ? "stop2" : "play")}
              class={"size-5 " + (state.loading() ? "tint-primary animate-spin" : state.running() ? "tint-[#cc5441]" : "tint-foreground group-hover:tint-yellow-500")} />
          </Button>
        </View>
        <View class="flex-1 min-h-0 min-w-0 mb-[18px]">
          <Text class={formLabel}>{label("common.label.action")}</Text>
            <Scroll testID="hermes-commands" class="flex-1 min-h-0">
              <Accordion multiple value={active()} onChange={({ value }) => active.set(value)}>
                <Each of={catalog.categories} key={group => group.nameKey}>{group =>
                  <AccordionItem value={group().nameKey} class="border-b border-border/50">
                    <AccordionHeader>
                      <AccordionTrigger testID={"hermes-group-" + group().nameKey.split(".").pop()}
                        class={"flex-row items-center justify-between focus-visible:outline active:opacity-70 " +
                          (active().includes(group().nameKey) ? "h-[49px]" : "h-12")}>
                        <Text class={font + " font-medium"}>{label(group().nameKey)}</Text>
                        <View class={"mr-3 size-[7px] rotate-45 border-muted-foreground border-r " +
                          (active().includes(group().nameKey) ? "border-b" : "border-t")} />
                      </AccordionTrigger>
                    </AccordionHeader>
                    <AccordionPanel reveal={!reduceMotion()} accessibilityLabel={label(group().nameKey)}>
                      <View class="flex-row flex-wrap gap-2 pb-2.5">
                        <Each of={group().commands} key={cmd => cmd.label}>{cmd =>
                          <Button testID={"hermes-command-" + cmd().label.replaceAll(" ", "-")} accessibilityLabel={cmd().label}
                            class={button + " group h-8 px-3 py-1.5 rounded shrink-0 border border-form-border bg-card hover:border-primary"}
                            tooltip={<Tooltip placement="top" delay={500} class="rounded bg-foreground px-3 py-1.5">
                              <Text class="text-xs text-card">{label(cmd().descriptionKey)}</Text>
                            </Tooltip>}
                            onPress={() => {
                              const item = cmd()
                              state.start("command", item.label, () => { if ("needRefresh" in item && item.needRefresh) void state.refresh() })
                            }}>
                            <Text class="text-xs font-medium text-dialog-foreground group-hover:text-primary">{cmd().label}</Text>
                          </Button>
                        }</Each>
                      </View>
                    </AccordionPanel>
                  </AccordionItem>
                }</Each>
              </Accordion>
            </Scroll>
        </View>
      </View>
    </If>
  </View>
}

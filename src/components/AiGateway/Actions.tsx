import { Image, reduceMotion, Scroll, type Signal, Text, View } from "nsh"
import { Accordion, AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger, Button, Tooltip } from "nsh/base"
import { button, font } from "../UI"
import { icon } from "../UI/icons"
import { t } from "../../lang"
import { link } from "./Controls"

export const gatewayLabel = "text-sm text-dialog-foreground leading-[22px] mb-2"
export interface GatewayCommand {
  label: string
  descriptionKey: string
  needRefresh?: boolean
}

export function GatewayActions(p: {
  id: string
  categories: { nameKey: string; commands: GatewayCommand[] }[]
  active: Signal<string[]>
  label(key: string): string
  command(item: GatewayCommand): void
  toggle(): void
  loading(): boolean
  running(): boolean
}) {
  return <>
    <View class="shrink-0 mb-[18px]">
      <Text class={gatewayLabel}>{p.label("common.gateway.status")}</Text>
      <Text class={"text-sm leading-8 " + (p.running() ? "text-success" : "text-foreground")}>
        {p.label(p.running() ? "common.gateway.running" : "common.gateway.stopped")}
      </Text>
    </View>
    <View class="shrink-0 h-[26px] mb-[18px] justify-center items-start">
      <Button testID={p.id + (p.running() ? "-stop" : "-start")} class={link + " size-[26px]"} disabled={p.loading()}
        accessibilityLabel={t(p.running() ? "stop" : "start")} onPress={p.toggle}>
        <Image src={icon(p.loading() ? "Loading" : p.running() ? "stop2" : "play")}
          class={"size-5 " + (p.loading() ? "tint-primary" + (reduceMotion() ? "" : " animate-spin") : p.running() ? "tint-form-error" : "tint-foreground group-hover:tint-yellow-500")} />
      </Button>
    </View>
    <View class="flex-1 min-h-0 min-w-0 mb-[18px]">
      <Text class={gatewayLabel}>{p.label("common.label.action")}</Text>
      <Scroll testID={p.id + "-commands"} class="flex-1 min-h-0">
        <Accordion multiple value={p.active()} onChange={({ value }) => p.active.set(value)}>
          <Each of={p.categories} key={group => group.nameKey}>{group =>
            <AccordionItem value={group().nameKey} class="border-b border-border/50">
              <AccordionHeader>
                <AccordionTrigger testID={p.id + "-group-" + group().nameKey.split(".").pop()}
                  class={"flex-row items-center justify-between focus-visible:outline active:opacity-70 " +
                    (p.active().includes(group().nameKey) ? "h-[49px]" : "h-12")}>
                  <Text class={font + " font-medium"}>{p.label(group().nameKey)}</Text>
                  <View class={"mr-3 size-[7px] rotate-45 border-muted-foreground border-r " +
                    (p.active().includes(group().nameKey) ? "border-b" : "border-t")} />
                </AccordionTrigger>
              </AccordionHeader>
              <AccordionPanel reveal={!reduceMotion()} accessibilityLabel={p.label(group().nameKey)}>
                <View class="flex-row flex-wrap gap-2 pb-2.5">
                  <Each of={group().commands} key={cmd => cmd.label}>{cmd =>
                    <Button testID={p.id + "-command-" + cmd().label.replaceAll(" ", "-")} accessibilityLabel={cmd().label}
                      class={button + " group h-8 px-3 py-1.5 rounded shrink-0 border border-form-border bg-card hover:border-primary"}
                      tooltip={<Tooltip placement="top" delay={500} class="rounded bg-foreground px-3 py-1.5">
                        <Text class="text-xs text-card">{p.label(cmd().descriptionKey)}</Text>
                      </Tooltip>}
                      onPress={() => p.command(cmd())}>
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
  </>
}

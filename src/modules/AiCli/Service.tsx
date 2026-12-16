import { cleanup, Clipboard, Image, openUrl, reduceMotion, Scroll, signal, Text, View, type JSX } from "nsh"
import {
  Accordion, AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger,
  Button, Menu, MenuItem, Tooltip,
} from "nsh/base"
import { button, font, panel } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import { catalog, type AiCliId, type Command } from "./Catalog"
import { serviceText } from "./lang"

export type AiCliServiceProps = {
  id: AiCliId
  loading: boolean
  installed: boolean
  version: string
  installing: boolean
  installEnd: boolean
  refresh(): void
  install(): void
  cancel(): void
  confirm(): void
  terminal(): JSX.Element
}

const link = "group items-center justify-center rounded active:opacity-70 focus-visible:outline disabled:opacity-40"
const formLabel = "text-sm text-dialog-foreground leading-[22px] mb-2"
const primary = button + " h-8 px-[15px] rounded border border-primary bg-primary hover:bg-primary-hover"
const secondary = button + " h-8 px-[15px] rounded border border-form-border bg-card"

function Links(p: { id: AiCliId }) {
  const open = signal(false)
  let timer: ReturnType<typeof setTimeout> | undefined
  let pressed = false
  const clear = () => clearTimeout(timer)
  cleanup(clear)
  function enter() {
    clear()
    if (!open()) timer = setTimeout(() => open.set(true), 150)
  }
  function leave() {
    clear()
    if (!pressed) timer = setTimeout(() => open.set(false), 150)
  }
  const label = (target: "home" | "docs") =>
    serviceText(p.id + (target === "home" ? ".officialWebsite" : ".officialDocs"))
  const item = (target: "home" | "docs") =>
    <MenuItem testID={"ai-" + target} accessibilityLabel={label(target)}
      onMouseEnter={clear} onMouseLeave={leave}
      onSelect={() => { void openUrl(catalog[p.id][target]).catch(fail) }}
      class="h-9 justify-center px-[15px] hover:bg-accent focus:bg-accent">
      <Text class="text-sm text-popover-foreground">{label(target)}</Text>
    </MenuItem>
  return <Menu open={open()} align="center" offset={12}
    onOpenChange={event => {
      clear()
      pressed = event.open
      open.set(event.open)
    }}
    popupClass="py-[5px] rounded border border-border shadow-md bg-popover"
    trigger={<Button testID="ai-links" class={link + " ml-2.5 size-[26px]"}
      accessibilityLabel={label("home") + " · " + label("docs")} onMouseEnter={enter} onMouseLeave={leave}>
      <Image src={icon("http")} class="size-5 tint-dialog-foreground group-hover:tint-primary" />
    </Button>}>
    {item("home")}
    {item("docs")}
  </Menu>
}

async function copy(label: string) {
  try {
    if (await Clipboard.writeText(label) !== "failed") {
      notify("aiCliService.base.copySuccess")
      return
    }
  } catch { /* A failed write must not show the success message. */ }
  notify("clipboardError", undefined, true)
}

function CommandButton(p: { item: Command }) {
  const description = () => serviceText(p.item.descriptionKey)
  return <Button testID={"ai-copy-" + encodeURIComponent(p.item.label)}
    accessibilityLabel={p.item.label} accessibilityHint={t("copy") + " · " + description()}
    class={button + " group h-8 px-3 py-1.5 rounded shrink-0 border border-form-border bg-card hover:border-primary"}
    onPress={() => { void copy(p.item.label) }}
    tooltip={<Tooltip placement="top" delay={500} class="max-w-[480px] rounded-md border border-border bg-popover px-2 py-1">
      <Text class="text-xs text-popover-foreground">{description()}</Text>
    </Tooltip>}>
    <Text class="text-xs font-medium text-dialog-foreground group-hover:text-primary">{p.item.label}</Text>
  </Button>
}

function groupId(key: string) {
  return key === "common.session.list" ? "sessions" : key.slice(key.lastIndexOf(".") + 1)
}

// Keep the expanded categories for this Service.vue mount, including a refresh
// or a temporary switch to the terminal. The parent owns the PTY across tabs.
export function AiCliService(p: AiCliServiceProps) {
  const active = signal<string[]>(["common.category.basic"])
  const info = () => catalog[p.id]
  const spin = () => reduceMotion() ? "" : " animate-spin"
  return <View testID="ai-service" class={panel + " shadow-md"}>
    <View class="shrink-0 flex-row items-center justify-between px-3 py-3.5 border-b border-border">
      <View class="flex-row items-center">
        <Text class={font}>{info().title}</Text>
        <Links id={p.id} />
      </View>
      <Button testID="ai-refresh" accessibilityLabel={t("refresh")} disabled={p.loading || p.installing}
        class={link + " size-[30px]"} onPress={() => p.refresh()}>
        <Image src={icon("icon_refresh")}
          class={"size-6 tint-dialog-foreground group-hover:tint-primary" + (p.loading ? spin() : "")} />
      </Button>
    </View>
    <View class="flex-1 min-h-0 min-w-0 overflow-hidden">
      <If when={p.installing}>
        <View testID="ai-terminal" class="flex-1 min-h-0 min-w-0 overflow-hidden p-5">{p.terminal()}</View>
      </If>
      <If when={!p.installing && !p.loading && !p.installed}>
        <View testID="ai-missing" class="p-5">
          <Text class="font-mono text-sm leading-[24.5px] text-foreground">{serviceText(p.id + ".notInstalled")}</Text>
          <Text testID="ai-install-command" class="mt-3 text-sm leading-5 text-muted-foreground select-text">
            {info().installCommand}
          </Text>
          <Button testID="ai-install" class={primary + " mt-5 self-start"} disabled={p.installing}
            onPress={() => p.install()}><Text class="text-sm font-medium text-primary-foreground">{t("install")}</Text></Button>
        </View>
      </If>
      <If when={!p.installing && p.installed}>
        <View class="flex-1 min-h-0 min-w-0 p-5 overflow-hidden">
          <View class="shrink-0 mb-[18px]">
            <Text class={formLabel}>{info().label + " " + t("version")}</Text>
            <Text testID="ai-version" class="text-sm leading-[22.75px] text-dialog-foreground/85 select-text">{p.version}</Text>
          </View>
          <View class="flex-1 min-h-0 min-w-0 mb-[18px]">
            <Text class={formLabel}>{t("action")}</Text>
            <Scroll testID="ai-commands" class="flex-1 min-h-0">
              <Accordion multiple value={active()} onChange={({ value }) => active.set(value)}>
                <Each of={info().categories} key={group => group.nameKey}>{group =>
                  <AccordionItem value={group().nameKey} class="border-b border-border/50">
                    <AccordionHeader>
                      <AccordionTrigger testID={"ai-group-" + groupId(group().nameKey)}
                        class={"flex-row items-center justify-between focus-visible:outline active:opacity-70 " +
                          (active().includes(group().nameKey) ? "h-[49px]" : "h-12")}>
                        <Text class={font + " font-medium"}>{serviceText(group().nameKey)}</Text>
                        <View class={"mr-3 size-[7px] rotate-45 border-muted-foreground border-r " +
                          (active().includes(group().nameKey) ? "border-b" : "border-t")} />
                      </AccordionTrigger>
                    </AccordionHeader>
                    <AccordionPanel reveal={!reduceMotion()} accessibilityLabel={serviceText(group().nameKey)}>
                      <View class="flex-row flex-wrap gap-2 pb-2.5">
                        <Each of={group().commands} key={cmd => cmd.label}>{cmd =>
                          <CommandButton item={cmd()} />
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
      <If when={!p.installing && !p.installed && p.loading}>
        <View testID="ai-loading" class="flex-1 items-center justify-center" accessibilityState={{ busy: true }}>
          <Image src={icon("Loading")} class={"size-10 tint-primary" + spin()} accessibilityLabel={t("loading")} />
        </View>
      </If>
    </View>
    <If when={p.installing}>
      <View class="shrink-0 flex-row py-[18px] px-5 border-t border-border">
        <If when={p.installEnd} else={
          <Button testID="ai-cancel" class={secondary} onPress={() => p.cancel()}>
            <Text class="text-sm font-medium text-dialog-foreground">{t("cancel")}</Text>
          </Button>
        }>
          <Button testID="ai-confirm" class={primary} onPress={() => p.confirm()}>
            <Text class="text-sm font-medium text-primary-foreground">{serviceText("base.confirm")}</Text>
          </Button>
        </If>
      </View>
    </If>
  </View>
}

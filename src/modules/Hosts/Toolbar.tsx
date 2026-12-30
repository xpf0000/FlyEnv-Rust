import { cleanup, effect, platform, signal, Text, View, windowSize } from "nsh"
import { Button, HoverCard, Popover, Switch, Tooltip } from "nsh/base"
import { button, font, Glyph } from "../../components/UI"
import { SiteRefresh, SiteSpinner, siteShadow, type SiteToolbarSlot } from "../../components/SiteTable"
import { fail, messageError, messageSuccess, messageWarning } from "../../core/Notification"
import { t } from "../../lang"
import { hasActiveLicense } from "../../store/License"
import type { createSiteNetwork } from "./SiteNetwork"
import { siteText as text } from "./lang"

const control = "h-8 flex-row items-center justify-center rounded border border-form-border bg-site-control hover:bg-accent disabled:opacity-40 focus-visible:ring-2 focus-visible:ring-ring "
const popup = "rounded bg-popover py-[5px] border border-site-line shadow-md"
const item = "h-8 px-4 justify-center hover:bg-accent focus-visible:bg-accent disabled:opacity-40"

function AddSite(p: { id: string; total: number; compact: boolean; disabled: boolean; add(): void; openLicense?: () => void }) {
  const licensed = signal<boolean | undefined>(undefined)
  let generation = 0
  cleanup(() => { generation++ })
  effect(() => {
    const request = ++generation
    if (p.total < 3) return
    licensed.set(undefined)
    void hasActiveLicense().then(
      active => { if (request === generation) licensed.set(active) },
      error => { if (request === generation) { licensed.set(false); fail(error) } },
    )
  })
  const locked = () => p.total >= 3 && licensed() === false
  return <Button testID={p.id} class={control + "gap-2 rounded-r-none " + (p.compact ? "px-3" : "px-[30px]")}
    accessibilityLabel={text(locked() ? "licenseTips" : "add")}
    disabled={p.disabled || (p.total >= 3 && licensed() === undefined)}
    tooltip={locked() ? <Tooltip placement="right" class="rounded bg-popover border border-border p-3">
      <Text class={font}>{text("licenseTips")}</Text>
    </Tooltip> : undefined}
    onPress={() => locked() ? p.openLicense?.() : p.add()}>
    <If when={locked()}><Glyph name="lock" size={14} /></If>
    <Text class={font}>{text("add")}</Text>
  </Button>
}

export interface ToolbarCommand {
  id: string
  label: string
  disabled?: boolean
  divided?: boolean
  hint?: string
  children?: {id:string; label:string; run():void}[]
  run?(): void
}

export function SiteToolbar(p: {
  controls: Parameters<SiteToolbarSlot>[0]
  network: ReturnType<typeof createSiteNetwork>
  tomcat: boolean
  hasTomcat: boolean
  disabled: boolean
  select(project: string): void
  openLicense?: () => void
  openHosts(): void
  openDns(): void
  commands: ToolbarCommand[]
}) {
  const menu = signal(false)
  const templates = signal(false)
  const projects = signal(false)
  const state = p.network.state
  const toolbarWidth = signal(0)
  const toolsWidth = signal(0)
  const folded = () => windowSize().width <= 960
  // The expanded sidebar can leave less space than an 800 pt folded window.
  // Keep both switches on the same line as the two trailing actions.
  const compact = () => !!state()?.writeHosts && toolbarWidth() - (folded() ? 20 : 0)
    < 698 + (p.tomcat ? 20 : 0) + (p.controls.total() >= 3 ? 22 : 0)
  const shortDns = () => toolsWidth() < 104
  const saving = p.network.busy
  // An import synchronizes only the Hosts switches. Keep the other
  // toolbar actions available while it waits for permission.
  const locked = () => p.disabled || p.network.changing()
  const switchesLocked = () => p.disabled || saving()
  const change = async (key: "ipv6" | "writeHosts") => {
    if (switchesLocked()) return
    const before = state()
    if (!before) return
    try {
      const {enabled, ipv6, writeHosts, revision} = before
      const result = await p.network.configure({enabled, ipv6, writeHosts, revision, [key]: !before[key]})
      if (result.preferencesError !== undefined && result[key] !== before[key]) {
        messageWarning("", t("sites.hostsAppliedPreferencesFailed", {error: result.preferencesError}))
      } else if (result.error) messageError(result.error, "")
      else if (result[key] !== before[key]) messageSuccess("success")
    } catch (cause) {
      messageError((cause instanceof Error && cause.message) || t("helper.hostsSaveFailed"), "")
    }
  }
  const refresh = async () => {
    // DNS reads the same registration file. A rejected load owns its error.
    if (await p.controls.refresh() && ["macos","windows","linux"].includes(platform.os) && !p.network.busy())
      await p.network.status().catch(fail)
  }
  function Setting(q: { name: "ipv6" | "writeHosts"; label: string }) {
    return <View class="flex-row items-center gap-3" tooltip={q.name === "writeHosts" ?
      <Tooltip placement="bottom" delay={600} class="rounded bg-popover border border-border p-3">
        <Text class={font}>{text("hostsTip")}</Text>
      </Tooltip> : undefined}>
      <Text class="text-base text-foreground">{q.label + ":"}</Text>
      <View class="w-10 h-8 justify-center">
        <Switch testID={q.name === "ipv6" ? "site-enable-ipv6" : "site-enable-hosts"}
          accessibilityLabel={q.name === "ipv6" ? q.label : text("writeHosts")}
          checked={!!state()?.[q.name]} disabled={switchesLocked() || !state()} onChange={() => void change(q.name)}
          class="justify-center disabled:opacity-60"
          trackClass="h-5 w-10 p-0.5 rounded-full bg-site-switch checked:bg-primary transition-colors"
          thumbClass="size-4 rounded-full bg-knob transition-transform checked:translate-x-5" />
        <If when={saving()}>
          <View testID={"site-saving-"+q.name} class="absolute top-[10px]"
            style={{left:state()?.[q.name] ? 24 : 4, pointerEvents:"none"}}>
            <SiteSpinner size={12} />
          </View>
        </If>
      </View>
    </View>
  }
  return <View onLayout={({bounds}) => toolbarWidth.set(bounds.size.width)}
    class={"mt-[10px] flex-row flex-wrap items-center " + (compact() ? "gap-1.5" : "gap-2.5") + (folded() ? " pl-5" : "")}>
    <If when={p.hasTomcat}>
      <HoverCard placement="bottom" align="center" offset={12} openDelay={150} closeDelay={150}
        open={projects()} onOpenChange={e => {if (e.reason !== "triggerPress") projects.set(e.open)}}
        popupClass={popup} popupStyle={{boxShadow:siteShadow()}}
        trigger={<Button testID="site-project" disabled={locked()} onPress={() => projects.set(true)}
          class={control + (compact() ? "px-1.5 gap-2" : "px-[15px] gap-2")}>
          <Text class={font}>{text(p.tomcat ? "tomcatProjects" : "phpProjects")}</Text>
          <View class="size-[8px] -mt-1 mr-[3px] rotate-45 border-r border-b border-foreground" />
        </Button>}>
        <Text class="text-sm px-4 py-2 text-disabled">{text("serviceGroup")}</Text>
        {(["php","tomcat"] as const).map(key =>
          <Button testID={"site-project-"+key} class={item} onPress={() => { projects.set(false); p.select(key) }}>
            <Text class={font}>{text(key+"Projects")}</Text>
          </Button>)}
      </HoverCard>
    </If>
    <View class="flex-row items-center">
      <AddSite id={p.tomcat ? "tc-add" : "site-add"} total={p.controls.total()} compact={compact()}
        disabled={locked() || p.controls.disabled()} add={p.controls.add} openLicense={p.openLicense} />
      <Popover placement="bottom" align="center" offset={12} open={menu()} onOpenChange={e => {menu.set(e.open); if (!e.open) templates.set(false)}}
        popupClass={popup} popupStyle={{boxShadow:siteShadow()}}
        trigger={<Button testID="site-more" accessibilityLabel={text("more")} disabled={locked() || p.controls.disabled()}
          class={control + "w-8 rounded-l-none border-l-0"}>
          <View class="rotate-90"><Glyph name="more1" size={16} /></View>
        </Button>}>
        <Each of={p.commands} key={action => action.id}>{action =>
          <View class={action().divided ? "mt-[6px] pt-[6px] border-t border-site-line" : ""}>
            <If when={!!action().children} else={
            <Button testID={action().id} class={item} disabled={action().disabled}
              tooltip={action().hint ? <Tooltip placement="bottom" delay={600} class="rounded bg-popover border border-border p-3">
                <Text class={font + " max-w-[400px]"}>{action().hint}</Text>
              </Tooltip> : undefined}
              onPress={() => { menu.set(false); action().run?.() }}>
              <Text class={font}>{action().label}</Text>
            </Button>}>
              <HoverCard placement="right" align="start" offset={6} open={templates()} openDelay={100} closeDelay={250}
                onOpenChange={e => { if (e.reason !== "triggerPress") templates.set(e.open) }} popupClass={popup}
                trigger={<Button testID={action().id} class={item} onPress={() => templates.set(true)}>
                  <Text class={font}>{action().label}</Text>
                </Button>}>
                <Each of={action().children ?? []} key={child => child.id}>{child =>
                  <Button testID={child().id} class={item} onPress={() => {
                    templates.set(false); menu.set(false); child().run()
                  }}><Text class={font}>{child().label}</Text></Button>}
                </Each>
              </HoverCard>
            </If>
          </View>}
        </Each>
      </Popover>
    </View>
    <Button testID="site-open-hosts" disabled={locked()} onPress={p.openHosts}
      class={control + (compact() ? "px-1.5" : "px-[15px]")}>
      <Text class={font}>{text("openHosts")}</Text>
    </Button>
    <If when={["macos","windows","linux"].includes(platform.os)}>
      <View class="ml-2"><Setting name="writeHosts" label={text("enable")} /></View>
      <If when={!!state()?.writeHosts}><Setting name="ipv6" label="IPv6" /></If>
    </If>
    <View class="flex-1 min-w-[60px] flex-row items-center" onLayout={({bounds}) => toolsWidth.set(bounds.size.width)}>
      <If when={platform.os === "macos"}>
        <Button testID="site-dns" accessibilityLabel={text("dns")} disabled={locked()} onPress={p.openDns}
          class={button + (shortDns() ? " size-8" : " h-8 px-2 flex-row gap-1")} tooltip={<Tooltip placement="bottom" class={popup}>
            <Text class={font + " px-2"}>{text("dns")}</Text>
          </Tooltip>}>
          <If when={!shortDns()}><Glyph name="dns2" size={16} success={state()?.running} /></If>
          <Text class={shortDns() && state()?.running ? "text-sm text-success" : font}>DNS</Text>
        </Button>
      </If>
      <View class="flex-1" />
      <SiteRefresh id={p.tomcat ? "tc-refresh" : "site-refresh"} compact={shortDns()}
        loading={p.controls.loading()} disabled={locked()} refresh={refresh} />
    </View>
  </View>
}

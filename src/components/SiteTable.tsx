// Shared geometry for the two Host project lists. Each project owns its rows,
// query, operations, and the lifetime of any editor opened from a menu.
import tokens from "../theme/tokens.json"
import { colorScheme, Image, reduceMotion, signal, Text, View, type JSX } from "nsh"
import { Button, HoverCard, Input, Popover, Slider } from "nsh/base"
import { button, Tip, Toggle } from "./UI"
import subsiteIcon from "../../assets/icons/host-create-subsite.svg"
import linkIcon from "../../assets/icons/tomcat-link.svg"
import { icon } from "./UI/icons"
import { registerMessages, t } from "../lang"

registerMessages("siteTable", { empty: ["No Data", "暂无数据"] })

export function SiteEmptyRow() {
  return <View testID="site-table-empty" class="h-[60px] items-center justify-center">
    <Text class="text-sm text-disabled">{t("siteTable.empty")}</Text>
  </View>
}

export interface SiteToolbarSlot {
  (controls: {
    total(): number
    hasSites?(): boolean
    loading(): boolean
    disabled(): boolean
    add(): void
    refresh(): Promise<boolean>
  }): JSX.Element
}

export function SiteSpinner(p: {size?: number}) {
  return <Image src={icon("icon_refresh")} style={{width:p.size ?? 18, height:p.size ?? 18}} class={"tint-foreground" + (reduceMotion() ? "" : " animate-spin")} />
}

export function SiteRefresh(p: {id:string; loading:boolean; disabled:boolean; compact?:boolean; refresh():void}) {
  return <Button testID={p.id} class={button+(p.compact ? " h-8 w-7" : " size-8")} accessibilityLabel={t("refresh")}
    tooltip={<Tip text={t("refresh")} />} disabled={p.disabled || p.loading} busy={p.loading} onPress={p.refresh}>
    <If when={p.loading} else={<Image src={icon("icon_refresh")} class="size-[18px] tint-foreground" />}>
      <SiteSpinner />
    </If>
  </Button>
}

export const siteShadow = () => [{x:0, y:colorScheme() === "dark" ? 0 : 2, blur:12,
  color:tokens.cssVars[colorScheme()]["site-shadow"]}]

// Host/Index.vue and Host/ListTable.vue use the el-card shadow in both
// themes. Keep the clipping of the scrolling rows inside the shadow.
export function SiteCard(p: {children: JSX.Element}) {
  return <View class="mt-5 flex-1 min-h-0 min-w-0 rounded bg-card" style={{boxShadow:siteShadow()}}>
    <View class="min-h-0 min-w-0 flex-1 overflow-hidden rounded border border-site-line">{p.children}</View>
  </View>
}
export const siteTextColor = "text-sm text-foreground dark:text-dialog-foreground"
export const siteRow = "group min-h-[55px] flex-row items-center border-b border-site-line hover:bg-muted "
const header = "text-sm font-semibold text-muted-foreground"

export function SiteHeader(p: {
  id: string; site: string; php?: string; comment: string; action: string
  value: string; placeholder: string; onChange(value: string): void
}) {
  return <View class="h-[53px] shrink-0 flex-row items-center border-b border-site-line">
    <View class="flex-1 flex-row items-center min-w-0 px-3 gap-5">
      <Text class={header}>{p.site}</Text>
      <View class="flex-1 min-w-0 max-w-[188px] h-[26px] flex-row items-center rounded border border-input px-[10px] focus-within:border-primary">
        <Input testID={p.id} accessibilityLabel={p.placeholder} value={p.value} placeholder={p.placeholder}
          class="h-6 flex-1 min-w-0 text-sm font-medium text-foreground placeholder:text-disabled"
          autoCapitalize="none" autoCorrect={false} onChange={({value}) => p.onChange(value)} />
        <If when={!!p.value}><Button testID={p.id + "-clear"} accessibilityLabel={t("clear")}
          class="size-4 items-center justify-center rounded-full border border-disabled hover:bg-accent" onPress={() => p.onChange("")}>
          <Image src={icon("close")} class="size-[9px] tint-foreground" />
        </Button></If>
      </View>
    </View>
    <If when={!!p.php}><Text class={header + " w-[120px] text-center"}>{p.php}</Text></If>
    <View class="min-w-0 flex-1 px-3"><Text class={header}>{p.comment}</Text></View>
    <Text class={header + " w-[100px] text-center"}>{p.action}</Text>
  </View>
}

export interface SiteMenuEntry {
  id: string
  title: string
  icon: string
  run(): void
}

function actionIcon(name: string) {
  if (name === "link") return linkIcon
  if (name === "subsite") return subsiteIcon
  return icon(name)
}

export function SiteActionMenu(p: {
  id: string; label: string; disabled: boolean; entries: SiteMenuEntry[]
  deleting?: boolean; editing?: boolean
}) {
  const open = signal(false)
  const run = (entry: SiteMenuEntry) => {
    open.set(false)
    if (!p.disabled) entry.run()
  }
  return <View class="w-[100px] items-center justify-center">
    <If when={!p.editing}>
      <If when={!p.deleting} else={<SiteSpinner />}>
        <HoverCard placement="left" align="start" offset={12} openDelay={200} closeDelay={260}
          open={open() && !p.disabled} onOpenChange={e => {
            if (e.reason !== "triggerPress") open.set(e.open)
          }}
          popupClass="min-w-[150px] rounded bg-site-menu" popupStyle={{boxShadow:siteShadow()}}
          trigger={<Button testID={p.id} accessibilityLabel={p.label} disabled={p.disabled}
            class="group w-[30px] h-[34px] items-center justify-center rounded-[7px] focus-visible:ring-2 focus-visible:ring-ring"
            onPress={() => open.set(true)}>
            <Image src={icon("more1")} class="size-[22px] tint-foreground group-hover:tint-brew-warning" />
          </Button>}>
          <Each of={p.entries} key={entry => entry.id}>{entry =>
            <Button testID={entry().id} accessibilityLabel={entry().title} disabled={p.disabled}
              class="flex-row items-center gap-3 py-2 px-[15px] hover:bg-site-menu-hover focus-visible:bg-site-menu-hover"
              onPress={() => run(entry())}>
              <Image src={actionIcon(entry().icon)} class="size-[13px] tint-primary-foreground" />
              <Text class="text-sm leading-[20px] text-primary-foreground">{entry().title}</Text>
            </Button>
          }</Each>
        </HoverCard>
      </If>
    </If>
  </View>
}

// Host/Sort has no Save button. Closing an unchanged popover is a no-op.
export function SiteSort(p: {
  prefix: string; label: string; sticky: string
  top: boolean; max: number; index: number
  preview(top: boolean, index: number): void
  close(): void
}) {
  return <Popover open placement="left" align="center" offset={110} margin={10}
    onOpenChange={e => { if (!e.open) p.close() }}
    trigger={<View class="w-0 h-8" />}

    popupClass="w-[98px] rounded bg-site-menu items-center pt-[15px] pb-[30px] gap-5 shadow-md">
    <View class="flex-row items-center gap-2">
      <Text class="text-sm text-primary-foreground">{p.sticky}</Text>
      <Toggle id={p.prefix+"-sticky"} label={p.sticky} checked={p.top} onChange={() => p.preview(!p.top, 0)} />
    </View>
    <Slider testID={p.prefix+"-position"} axis="vertical" accessibilityLabel={p.label}
      min={0} max={Math.max(1,p.max)} step={1} disabled={!p.max} value={p.max - p.index}
      trackClass="w-8 h-[200px] items-center" indicatorClass="w-1.5 h-[200px] rounded-full bg-site-track"
      rangeClass="rounded-full bg-primary" thumbClass="size-5 rounded-full border-2 border-primary bg-primary-foreground"
      onChange={({ value }) => { if (typeof value === "number") p.preview(p.top, p.max - value) }} />
  </Popover>
}

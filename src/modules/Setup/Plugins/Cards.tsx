import { Image, reduceMotion, Text, View } from "nsh"
import { Button } from "nsh/base"
import type { MarketItem } from "../../../bridge"
import { button, faint, Toggle } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import { t } from "../../../lang"
import Link from "../../../../assets/icons/element-plus/Link.svg"
import { actionFor, market, pluginDescription } from "./controller"
import { tr } from "./lang"
import Box from "./Box.svg"
import RefreshRight from "./RefreshRight.svg"

const avatarGradients = [
  "linear-gradient(135deg, #8b9cf9 0%, #667eea 100%)",
  "linear-gradient(135deg, #fdab1f 0%, #f67b0c 100%)",
  "linear-gradient(135deg, #34c9a3 0%, #1e9e8a 100%)",
  "linear-gradient(135deg, #f78fb3 0%, #e15f8b 100%)",
]
function avatarGradient(id: string) {
  let hash = 0
  for (const ch of id) hash = (hash * 31 + ch.charCodeAt(0)) >>> 0
  return avatarGradients[hash % avatarGradients.length]
}

export function BoxIcon(p: { large?: boolean }) {
  return <View class={"shrink-0 rounded-lg items-center justify-center bg-primary/10 " + (p.large ? "size-[88px]" : "size-14")}>
    <Image src={Box} class={p.large ? "size-10 tint-primary" : "size-7 tint-primary"} />
  </View>
}
export function SourceIcon(p: { small?: boolean }) {
  return <Image src={Link} class={p.small ? "size-3 tint-muted-foreground" : "size-4 tint-primary"} />
}
export function Status(p: { active: boolean; text: string }) {
  return <View class="flex-row items-center gap-1.5">
    <View class={"size-[7px] rounded-full " + (p.active ? "bg-success" : "bg-disabled")} />
    <Text class={p.active ? "text-xs leading-4 text-success" : faint + " leading-4"}>{p.text}</Text>
  </View>
}
export function Spinner(p: { filled?: boolean }) {
  return <Image src={icon("Loading")} class={"size-3.5 " +
    (p.filled ? "tint-primary-foreground" : "tint-foreground") + (reduceMotion() ? "" : " animate-spin")} />
}
export function Refresh(p: { again?: boolean }) {
  return <Button testID={p.again ? "plugin-market-again" : "plugin-market-refresh"}
    class={button + " h-8 flex-row gap-1.5 border border-border bg-card px-3"}
    disabled={market.loading()} onPress={() => void market.refresh()}>
    <If when={market.loading()} else={<Image src={RefreshRight} class="size-3.5 tint-foreground" />}><Spinner /></If>
    <Text class="text-sm text-foreground">{p.again ? tr("CheckAgain") : t("refresh")}</Text>
  </Button>
}
export interface Actions {
  install(item: MarketItem): void
  toggle(item: MarketItem): void
  uninstall(item: MarketItem): void
}

export function Card(p: { item: MarketItem; installed?: boolean; actions: Actions }) {
  const enabled = () => p.item.enabled && market.report().items.some(row => row.id === p.item.id && row.executable)
  const busy = () => market.busyById().has(p.item.id)
  const warning = () => !market.licensed() || actionFor(p.item) === "Update"
  const third = () => p.installed ? !!p.item.source && p.item.source !== "official" : !p.item.official
  const description = () => pluginDescription(p.item) || (p.installed ? "" : p.item.id)
  return (
    <View testID={"plugin-card-" + p.item.id} class={"flex-row items-start gap-4 rounded-lg border border-border bg-card p-5 shadow-sm hover:border-primary/50 " +
      (p.installed && !p.item.enabled ? "opacity-[0.55]" : "")}>
      <View class="size-12 rounded-lg shrink-0 items-center justify-center shadow-sm"
        style={{ backgroundImage: avatarGradient(p.item.id) }}>
        <Text class="text-xl font-bold text-primary-foreground">{(p.item.name.trim()[0] ?? "?").toUpperCase()}</Text>
      </View>
      <View class="min-w-0 flex-1">
        <View class="flex-row items-center gap-2 flex-wrap">
          <Text class="text-[15px] leading-[26.25px] font-semibold text-foreground">{p.item.name}</Text>
          <If when={p.installed || p.item.official}>
            <Text class="px-2 py-px rounded-full text-[11px] text-primary bg-primary/10">{"v" + p.item.version}</Text>
          </If>
          <If when={third()}>
            <Text class="px-2 py-0.5 rounded-full border border-warning/20 text-xs text-warning bg-warning/10">Third-party</Text>
          </If>
          <If when={!p.installed && p.item.official}>
            <Text class="px-2 py-0.5 rounded-full border border-success/20 text-xs text-success bg-success/10">Official</Text>
          </If>
        </View>
        <If when={p.installed} else={
          <Text class="text-xs leading-4 text-foreground opacity-50 mt-1">{(p.item.author || "FlyEnv") + (third() ? " · v" + p.item.version : "")}</Text>
        }>
          <View class="mt-1.5"><Status active={enabled()} text={tr(enabled() ? "Enabled" : p.item.enabled ? "PreferenceOnly" : "Disabled")} /></View>
          <Text class="text-xs leading-4 text-foreground opacity-40 mt-1">{p.item.id}</Text>
        </If>
        <If when={!!description()}>
          <Text class="mt-2 text-[13px] leading-[21px] text-foreground opacity-60" style={{numberOfLines: 2}}>{description()}</Text>
        </If>
        <If when={!p.installed && third()}>
          <View class="flex-row items-center gap-1.5 mt-1.5 opacity-60">
            <SourceIcon small /><Text class={faint + " leading-4 shrink"} style={{numberOfLines: 1}}>{p.item.source}</Text>
          </View>
        </If>
      </View>
      <View class="shrink-0 self-stretch items-end justify-between gap-2">
        <If when={p.installed} else={
          <>
            <If when={!!p.item.installed}><Status active text={t("installed")} /></If>
            <Button testID={"plugin-install-" + p.item.id} accessibilityLabel={tr(actionFor(p.item)) + " " + p.item.name}
              disabled={busy() || !p.item.compatible} onPress={() => p.actions.install(p.item)}
              class={button + " h-6 flex-row gap-1 px-2 " + (warning() ? "bg-brew-warning hover:bg-warning" : "bg-primary hover:bg-primary-hover")}>
              <If when={busy()} else={<If when={!market.licensed()}><Image src={icon("lock")} class="size-3 tint-primary-foreground" /></If>}>
                <Spinner filled />
              </If>
              <Text class="text-xs text-primary-foreground">{tr(actionFor(p.item))}</Text>
            </Button>
          </>
        }>
          <If when={busy()}><Spinner /></If>
          <Toggle preference id={"plugin-toggle-" + p.item.id} label={p.item.name} checked={p.item.enabled}
            disabled={busy()} onChange={() => p.actions.toggle(p.item)} />
          <Button testID={"plugin-uninstall-" + p.item.id} disabled={busy()} onPress={() => p.actions.uninstall(p.item)}
            class={button + " flex-row h-6 gap-1"}>
            <If when={busy()} else={<Image src={icon("Delete")} class="size-3 tint-destructive" />}><Spinner /></If>
            <Text class="text-xs text-destructive">{tr("Uninstall")}</Text>
          </Button>
        </If>
      </View>
    </View>
  )
}

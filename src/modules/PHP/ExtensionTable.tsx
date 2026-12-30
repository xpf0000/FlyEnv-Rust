import { computed, Image, List, reduceMotion, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import download from "../../../assets/icons/element-plus/Download.svg"
import link from "../../../assets/icons/element-plus/Link.svg"
import installed from "../../../assets/icons/ok.svg"
import type { BrewFormulaSnapshot } from "../../bridge"
import { CleanupOldVersions } from "../../components/VersionManager/brew/CleanupOldVersions"
import { Empty, font, Tip, Toggle } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { registerMessages, t } from "../../lang"

import { TableSearch } from "../../components/UI/TableSearch"
import type { ExtensionPackage } from "./Wire"

export type ExtensionRow = ExtensionPackage & { status: boolean }

registerMessages("phpPackages", {
  enabled: ["Enabled", "启用状态"],
  enable: ["Enable in php.ini", "在 php.ini 中启用"],
  disable: ["Disable in php.ini", "在 php.ini 中停用"],
  copy: ["Copy Link", "复制链接"],
  template: ["Copy config template", "复制配置模板"],
  delete: ["Delete", "删除"],
  upgrade: ["Update", "更新"],
  cleanup: ["Clean old versions", "清理旧版本"],
})

export type ExtensionAction = "toggle" | "install" | "delete" | "copy" | "template" | "upgrade" | "cleanup"

interface Props {
  source: "brew" | "port"
  rows: ExtensionRow[]
  busy: boolean
  blocked: boolean
  enabled?(row: ExtensionRow): boolean | undefined
  canRemove?: boolean
  action(kind: ExtensionAction, row: ExtensionRow): void
  upgrade(row: ExtensionPackage): BrewFormulaSnapshot | undefined
}

const prefix = "php-packages-"
const heading = "text-sm text-muted-foreground font-semibold"
const images = { install: download, copy: link, delete: icon("Delete"), template: icon("Document") }
const label = (kind: ExtensionAction) => t(kind === "install" ? "install" : "phpPackages." + kind)

function PackageRow(p: Omit<Props, "rows"> & { row: ExtensionRow }) {
  const id = (part: string) => prefix + part + "-" + encodeURIComponent(p.row.name)
  const snapshot = computed(() => p.source === "brew" ? p.upgrade(p.row) : undefined)
  const enabled = () => p.enabled?.(p.row)
  const toggleLabel = () => t(enabled() ? "phpPackages.disable" : "phpPackages.enable")
  const actions = computed(() => {
    const items: ExtensionAction[] = []
    if (snapshot()?.outdated) items.push("upgrade")
    const value = snapshot()
    if (value && value.installedVersions.length > 1 && value.reason !== "identity") items.push("cleanup")
    if (p.row.status) {
      items.push("copy")
      if (p.row.name === "xdebug") items.push("template")
      items.push("delete")
    } else items.push("install")
    return items
  })
  const disabled = (kind: ExtensionAction) => {
    if (p.busy) return true
    if (kind === "delete") return p.canRemove === false
    if (kind === "upgrade") return p.blocked || !snapshot()?.eligible
    return p.blocked && (kind === "install" || kind === "cleanup")
  }
  return <View testID={id("row")} class="flex-row items-center min-h-[53.2px] border-b border-border hover:bg-accent">
    <View class="flex-1 min-w-0">
      <Text class={font + " ml-9"} style={{ numberOfLines: 1 }}>{p.row.name}</Text>
    </View>
    <View class="flex-1 flex-row items-center">
      <View class="flex-1 items-center">
        <If when={p.row.status}>
          <Image testID={id("installed")} src={installed} class="size-[18px] tint-success" accessibilityLabel={t("installed")} />
        </If>
      </View>
      <View class="flex-1 items-center">
        <If when={p.row.status && enabled() !== undefined}>
          <View tooltip={<Tip fileTool text={toggleLabel()} />}>
            <Toggle id={id("toggle")} label={toggleLabel() + " " + p.row.name} checked={!!enabled()}
              disabled={p.busy || p.blocked} onChange={() => p.action("toggle", p.row)} />
          </View>
        </If>
      </View>
    </View>
    <View class="flex-row flex-wrap px-3 py-2" style={{ width: p.source === "brew" ? 190 : 150 }}>
      <Each of={actions()} key={kind => kind}>
        {(kind, index) => {
          if (kind() === "cleanup") return <View class={"h-[32.2px] justify-center" + (index() ? " ml-3" : "")}>
            <CleanupOldVersions id={id("cleanup")} snapshot={snapshot()!} disabled={disabled("cleanup")}
              confirm={value => {
                if (value === snapshot() && !disabled("cleanup")) p.action("cleanup", p.row)
              }} />
          </View>
          const image = () => {
            const name = kind()
            return name === "toggle" || name === "upgrade" || name === "cleanup" ? undefined : images[name]
          }
          return <Button testID={id(kind())} accessibilityLabel={label(kind()) + " " + p.row.name}
            tooltip={image() ? <Tip fileTool text={label(kind())} /> : undefined}
            class={"h-[32.2px] px-[3px] justify-center items-center focus-visible:outline disabled:opacity-50" +
              (index() ? " ml-3" : "")}
            disabled={disabled(kind())} onPress={() => { if (!disabled(kind())) p.action(kind(), p.row) }}>
            <If when={!!image()} else={
              <Text class="text-sm text-primary">{label(kind())}</Text>
            }>
              <Image src={image()!} class="size-[17px] tint-primary" />
            </If>
          </Button>
        }}
      </Each>
    </View>
  </View>
}

export function ExtensionTable(p: Props) {
  const search = signal("")
  const rows = computed(() => {
    const query = search().trim().toLowerCase()
    return p.rows.filter(row => {
      const name = row.name.toLowerCase()
      return name.includes(query) || query.includes(name)
    }).sort((a, b) => Number(b.status) - Number(a.status))
  })
  return <View class="flex-1 min-h-0" testID={prefix + "table"}>
    <View class="flex-row items-center h-[53.2px] border-b border-border">
      <View class="flex-1 min-w-0 flex-row items-center gap-5">
        <Text class={heading + " ml-3"}>{t("name")}</Text>
        <View class="flex-1 min-w-0 flex-row pr-3">
          <TableSearch compact disabled={p.busy} prefix={prefix} value={search()} change={value => search.set(value)} />
        </View>
      </View>
      <View class="flex-1 flex-row items-center">
        <Text class={heading + " flex-1 text-center"}>{t("installed")}</Text>
        <Text class={heading + " flex-1 text-center"}>{t("phpPackages.enabled")}</Text>
      </View>
      <Text testID={prefix + "action"} class={heading + " pl-3"} style={{ width: p.source === "brew" ? 190 : 150 }}>{t("action")}</Text>
    </View>
    <If when={!!rows().length} else={
      <View testID={prefix + "empty"} class="flex-1"><Empty label={t(p.busy ? "loading" : "empty")} /></View>
    }>
      <List testID={prefix + "list"} class="flex-1 min-h-0" accessibilityLabel={p.source === "brew" ? "Homebrew" : "Macports"}
        each={rows()} keyExtractor={row => row.libName} estimatedItemSize={53.2}>
        {row => <PackageRow source={p.source} row={row()} enabled={p.enabled} canRemove={p.canRemove} busy={p.busy} blocked={p.blocked}
          action={p.action} upgrade={p.upgrade} />}
      </List>
    </If>
    <If when={p.busy}>
      <View testID={prefix + "loading"} class="absolute top-0 bottom-0 left-0 right-0 bg-dialog/90 justify-center items-center"
        accessibilityLabel={t("loading")}>
        <Image src={icon("icon_refresh")} class={"size-10 tint-primary" + (reduceMotion() ? "" : " animate-spin")} />
      </View>
    </If>
  </View>
}

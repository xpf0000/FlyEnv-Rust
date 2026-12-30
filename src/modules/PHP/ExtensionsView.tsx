import { computed, Image, List, reduceMotion, signal, Text, View, windowSize, type JSX } from "nsh"
import { MessageLayer } from "../../components/UI/MessageLayer"
import { Button, Sheet } from "nsh/base"
import installed from "../../../assets/icons/ok.svg"
import { Empty, font, Glyph, panel, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { registerMessages, t } from "../../lang"
import { TableSearch } from "../../components/UI/TableSearch"
import type { ExtensionSource } from "./Wire"

registerMessages("phpExtensions", {
  title: ["PHP Extensions", "PHP 扩展"],
  loaded: ["Loaded Extensions", "已加载"],
  open: ["Open", "打开"],
  default: ["Default", "默认"],
})

interface Props {
  close(): void
  openIni(): void
  folder(): void
  directory: string
  directoryError: string
  names: string[]
  busy: boolean
  error: string
  refresh(): void
  source?: ExtensionSource
  sourceBusy?: boolean
  resume?: boolean
  sourceChanged?(show: boolean): void
  packages?: () => JSX.Element
  packageBusy?: boolean
  packageRefresh?(): void
}

const tool = "w-[46px] h-8 border justify-center items-center focus-visible:ring-2 focus-visible:ring-ring"
const heading = "text-sm text-muted-foreground font-semibold"
const key = (suffix: string) => "php-extensions-" + suffix

export function ExtensionsView(p: Props) {
  const search = signal("")
  const extra = signal(!!p.resume)
  const choose = (show: boolean) => {
    p.sourceChanged?.(show)
    extra.set(show)
  }
  const hasSource = () => !!p.source && p.source !== "static"
  const name = () => p.source === "brew" ? "Homebrew" : p.source === "port" ? "Macports" : t("phpExtensions.default")
  const busy = () => extra() ? !!p.packageBusy : p.busy
  const Packages = p.packages ?? (() => <View />)
  const tab = "h-[22px] px-3 border justify-center focus-visible:outline "
  const selected = "bg-primary border-primary"
  const idle = "bg-dialog border-border"
  const rows = computed(() => {
    const query = search().trim().toLowerCase()
    return p.names.filter(name => name.toLowerCase().includes(query)).sort((a, b) => a.localeCompare(b))
  })
  const folderLabel = () => p.directory ? t("phpExtensions.open") : p.directoryError
  return <Sheet open side="right" closeOnBackdropPress={false} accessibilityLabel={t("phpExtensions.title")}
    onOpenChange={({ open }) => { if (!open) p.close() }}
    popupStyle={{ width: Math.round(windowSize().width * .8) }}
    popupClass="bg-form-nav" backdropClass="bg-black/50">
    <View class="flex-1 min-h-0" testID="php-extensions">
      <View class="h-[55px] flex-row items-center justify-between pl-3 pr-5">
        <Button testID={key("close")} class="flex-row items-center gap-3 h-8 focus-visible:outline"
          accessibilityLabel={t("close")} onPress={p.close}>
          <View class="size-6 items-center justify-center"><Glyph name="delete" size={16} /></View>
          <Text class="text-base text-foreground">{t("phpExtensions.title")}</Text>
        </Button>
        <View class="flex-row items-center">
          <Button testID={key("ini")} accessibilityLabel="php.ini" tooltip={<Tip fileTool text="php.ini" />}
            class={tool + " border-border bg-dialog hover:bg-accent rounded-l"} onPress={p.openIni}>
            <Glyph name="Memo" size={14} />
          </Button>
          <If when={!!p.directory || !!p.directoryError}>
            <View tooltip={<Tip text={folderLabel()} fileTool={!!p.directory} />}>
              <Button testID={key("folder")} accessibilityLabel={folderLabel()} disabled={!p.directory}
                onPress={() => { if (p.directory) p.folder() }}
                class={tool + " rounded-r " + (p.directory ? "border-border bg-dialog hover:bg-accent" : "border-danger-disabled bg-danger-disabled")}>
                <Glyph name="folder" size={14} onPrimary={!p.directory} />
              </Button>
            </View>
          </If>
        </View>
      </View>
      <View class="flex-1 min-h-0 p-3 bg-card dark:bg-background">
        <View class={panel + " shadow-md"}>
          <View class="h-[57px] px-3 flex-row items-center justify-between border-b border-border">
            <View class="flex-row items-center">
              <Button testID={key("loaded")} selected={!extra()} accessibilityLabel={t("phpExtensions.loaded")}
                class={tab + (hasSource() ? "rounded-l " : "rounded ") + (extra() ? idle : selected)}
                onPress={() => choose(false)}>
                <Text class={extra() ? "text-xs text-dialog-foreground" : "text-xs text-primary-foreground"}>{t("phpExtensions.loaded")}</Text>
              </Button>
              <If when={hasSource()}>
                <Button testID={key("source")} selected={extra()} disabled={p.sourceBusy} accessibilityLabel={name()}
                  class={tab + "rounded-r " + (extra() ? selected : idle)}
                  onPress={() => { search.set(""); choose(true) }}>
                  <Text class={extra() ? "text-xs text-primary-foreground" : "text-xs text-dialog-foreground"}>{name()}</Text>
                </Button>
              </If>
            </View>
            <Button testID={key("refresh")} accessibilityLabel={t("refresh")} class="size-6 focus-visible:outline"
              busy={busy()} disabled={busy()} onPress={() => extra() ? p.packageRefresh?.() : p.refresh()}>
              <Image src={icon("icon_refresh")} class={"size-6 tint-dialog-foreground" +
                (busy() && !reduceMotion() ? " animate-spin" : "")} />
            </Button>
          </View>
          <If when={!extra()} else={<Packages />}>
            <If when={!!p.error}>
              <View testID={key("error")} class="h-10 mb-3 px-4 justify-center rounded bg-error-alert">
                <Text class="text-sm text-error-label" style={{ numberOfLines: 1 }} tooltip={<Tip text={p.error} />}>{p.error}</Text>
              </View>
            </If>
            <View class="flex-1 min-h-0">
              <View class="flex-row items-center h-[53.2px] border-b border-border">
                <View class="flex-1 flex-row items-center gap-5">
                  <Text class={heading + " ml-3"}>{t("name")}</Text>
                  <TableSearch compact disabled={p.busy} prefix={key("")} value={search()} change={value => search.set(value)} />
                </View>
                <Text class={heading + " flex-1 text-center"}>{t("status")}</Text>
              </View>
              <If when={!!rows().length} else={
                <View testID={key("empty")} class="flex-1"><Empty label={t(p.busy ? "loading" : "empty")} /></View>
              }>
                <List testID={key("list")} class="flex-1 min-h-0" accessibilityLabel={t("phpExtensions.loaded")}
                  each={rows()} keyExtractor={name => name} estimatedItemSize={53.2}>
                  {name => <View testID={"php-extension-" + encodeURIComponent(name().toLowerCase())}
                    class="flex-row items-center h-[53.2px] border-b border-border hover:bg-accent">
                    <View class="flex-1 min-w-0">
                      <Text class={font + " ml-9"} style={{ numberOfLines: 1 }}>{name()}</Text>
                    </View>
                    <View class="flex-1 items-center">
                      <Image src={installed} class="size-[18px] tint-success" accessibilityLabel={t("installed")} />
                    </View>
                  </View>}
                </List>
              </If>
              <If when={p.busy}>
                <View testID={key("loading")} class="absolute top-0 bottom-0 left-0 right-0 bg-dialog/90 justify-center items-center"
                  accessibilityLabel={t("loading")}>
                  <Image src={icon("icon_refresh")} class={"size-10 tint-primary" + (reduceMotion() ? "" : " animate-spin")} />
                </View>
              </If>
            </View>
          </If>
        </View>
      </View>
      <MessageLayer modal />
    </View>
  </Sheet>
}

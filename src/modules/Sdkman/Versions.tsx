import { Clipboard, Image, List, Text, View } from "nsh"
import { Button } from "nsh/base"
import installed from "../../../assets/icons/ok.svg"
import { Empty, font, Tip } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Action, Candidate, CatalogRow } from "./Wire"

export function sdkCommand(candidate: Candidate, action: Action, identifier: string) {
  return ["sdk", action, candidate, identifier].join(" ")
}

async function copy(command: string) {
  try {
    const status = await Clipboard.writeText(command)
    notify(status === "failed" ? "clipboardError" : "copied", undefined, status === "failed")
  } catch (error) {
    fail(error)
  }
}

const heading = "text-sm font-semibold text-muted-foreground"
const library = "flex-1 min-w-0 pl-9 pr-3"
const version = "w-[150px] px-3"
const status = "w-[120px] items-center px-2"

// VersionManager/sdkman/index.vue uses a vendor column only for Java.
// Keep large SDKMAN catalogs virtualized while the shared source header stays mounted.
export function Versions(p: {
  candidate: Candidate
  entries: CatalogRow[]
  loading: boolean
  busy: boolean
  error: string
  change: (identifier: string, action: Action) => void
}) {
  const prefix = "sdkman-" + p.candidate
  const java = p.candidate === "java"
  return <View class="flex-1 min-h-0">
    <View class="h-[53px] flex-row items-center border-b border-border">
      <View class={library}><Text class={heading}>{t("managerCatalog.library")}</Text></View>
      <If when={java}><View class="w-[140px] px-3"><Text class={heading}>Vendor</Text></View></If>
      <View class={version}><Text class={heading}>{t("version")}</Text></View>
      <View class={status}><Text class={heading}>{t("isInstalled")}</Text></View>
      <View class={status}><Text class={heading}>{t("action")}</Text></View>
    </View>
    <If when={!!p.error}>
      <Text class="px-4 py-2 text-sm text-destructive" accessibilityLiveRegion="assertive">{p.error}</Text>
    </If>
    <If when={p.entries.length > 0}>
      <List class="flex-1 min-h-0" testID={prefix + "-catalog"} accessibilityLabel="SDKMAN"
        each={p.entries} keyExtractor={row => row.identifier} estimatedItemSize={49.2}>
        {row => {
          const action = (): Action => row().installed ? "uninstall" : "install"
          const name = () => java ? row().identifier : p.candidate + "-" + row().version
          const command = () => sdkCommand(p.candidate, action(), row().identifier)
          return <View testID={prefix + "-row-" + row().identifier}
            class="h-[49.2px] flex-row items-center border-b border-border hover:bg-accent">
            <View class={library}>
              <Button testID={prefix + "-copy-" + row().identifier} accessibilityLabel={t("copy") + " · " + name()}
                tooltip={<Tip fileTool text={command()} />} onPress={() => void copy(command())}
                class="min-w-0 h-8 justify-center rounded focus-visible:outline">
                <Text class={font + " hover:text-warning"} style={{ numberOfLines: 1 }}>{name()}</Text>
              </Button>
            </View>
            <If when={java}>
              <View class="w-[140px] px-3">
                <Text class={font} style={{ numberOfLines: 1 }}>{row().vendor ?? ""}</Text>
              </View>
            </If>
            <View class={version}>
              <Text class={font} style={{ numberOfLines: 1 }}>{row().version}</Text>
            </View>
            <View class={status} testID={row().current ? prefix + "-current-" + row().identifier : undefined}>
              <If when={row().installed}>
                <Image src={installed} class="size-[18px] tint-success" testID={prefix + "-installed-" + row().identifier}
                  accessibilityLabel={t(row().current ? "sdkman.current" : row().local ? "sdkman.local" : "installed")} />
              </If>
            </View>
            <View class={status}>
              <Button testID={prefix + "-change-" + row().identifier} accessibilityLabel={t(action())}
                disabled={p.loading || p.busy || !!p.error}
                class="h-5 px-[3px] justify-center focus-visible:outline disabled:opacity-50"
                onPress={() => p.change(row().identifier, action())}>
                <Text class="text-sm text-primary">{t(action())}</Text>
              </Button>
            </View>
          </View>
        }}
      </List>
    </If>
    <If when={!p.entries.length && !p.error}>
      <Empty label={t(p.loading ? "sdkman.loading" : "sdkman.empty")} />
    </If>
  </View>
}

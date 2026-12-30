import { Clipboard, Image, List, Text, View, computed, effect, signal, untracked, type JSX } from "nsh"
import { Button } from "nsh/base"
import installed from "../../../assets/icons/ok.svg"
import type { ModuleTab } from "../../components/ModulePage/Index"
import { Action, Empty, Glyph, Header, IconButton, Segments, Tip, button, font, panel } from "../../components/UI"
import { TableSearch } from "../../components/UI/TableSearch"
import type { StaticSource } from "../../components/VersionManager/Provider"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { targetRows, versionRows } from "./RustupRows"
import type { RustupSnapshot, RustupTarget } from "./Wire"

registerMessages("rustup", {
  targets: ["Target Platforms", "目标平台"],
  default: ["Default", "默认"],
  setDefault: ["Set as default", "设为默认"],
  reveal: ["Show in Finder", "在访达中显示"],
  installConfirm: ["OK", "确定"],
  noVersions: ["No available version", "无可用版本"],
  toolchainRead: ["Could not read every toolchain.", "未能读取全部工具链。"],
  targetRead: ["Could not load target platforms.", "无法读取目标平台。"],
})

export interface RustupLookup {
  read(): Promise<RustupSnapshot>
  reveal(id: string): Promise<void>
}

export type RustupAction =
  | { action: "bootstrap" }
  | { action: "install" | "uninstall"; version: string }
  | { action: "default"; id: string }
  | { action: "addTarget" | "removeTarget"; target: string; id: string }

export interface RustupActions {
  busy(): boolean
  view(): JSX.Element | null
  start(action: RustupAction, refresh: () => Promise<void>): void
  dispose(): void
}

const heading = "text-sm font-semibold text-muted-foreground"
const centered = "w-[150px] shrink-0 items-center"
const leading = "pl-[60px] pr-3 flex-1 min-w-0"

function Installed(p: { shown: boolean }) {
  return <View class={centered}>
    <If when={p.shown}>
      <Image src={installed} accessibilityLabel={t("installed")} class="size-[18px] tint-success" />
    </If>
  </View>
}

function RowAction(p: { id: string; installed: boolean; disabled: boolean; run(): void }) {
  const label = () => t(p.installed ? "uninstall" : "install")
  return <View class={centered}>
    <Button testID={p.id} accessibilityLabel={label()} disabled={p.disabled}
      class="h-5 px-1 justify-center focus-visible:outline disabled:opacity-50" onPress={p.run}>
      <Text class="text-sm text-primary">{label()}</Text>
    </Button>
  </View>
}

async function copyTarget(name: string) {
  try {
    if (await Clipboard.writeText(name) === "failed") notify("clipboardError", undefined, true)
  } catch (error) {
    fail(error)
  }
}

// Rust/rustup.vue uses the shared Static releases and a separate local Rustup snapshot.
export function createRustupPage(lookup: RustupLookup, releases: StaticSource,
  actions: RustupActions): { tab: ModuleTab; pending(): boolean; dispose(): void } {
  const tab = signal<"version" | "target">("version")
  const versionQuery = signal("")
  const targetQuery = signal("")
  const state = signal<RustupSnapshot | null>(null)
  const loading = signal(false)
  const error = signal("")
  let disposed = false
  let inFlight: Promise<void> | undefined
  const refresh = () => {
    if (disposed) return Promise.resolve()
    if (inFlight) return inFlight
    loading.set(true)
    error.set("")
    inFlight = Promise.resolve().then(() => lookup.read())
      .then(snapshot => {
        if (!disposed) state.set(snapshot)
      })
      .catch(cause => {
        if (!disposed) error.set(cause instanceof Error ? cause.message : String(cause))
      })
      .finally(() => {
        inFlight = undefined
        if (!disposed) loading.set(false)
      })
    return inFlight
  }
  const versions = computed(() => versionRows(releases.catalog(), state()?.toolchains ?? [], versionQuery()))
  const targets = computed(() => targetRows(state()?.targets ?? [], targetQuery()))
  const blocked = () => loading() || actions.busy() || !!error()
  const versionBlocked = () => blocked() || !!state()?.toolchainError
  const targetBlocked = () => blocked() || !!state()?.targetError

  function changeTarget(target: RustupTarget) {
    const id = state()?.targetToolchain
    if (id) actions.start({action: target.installed ? "removeTarget" : "addTarget", target: target.name, id}, refresh)
  }

  function VersionTable() {
    return <View class="flex-1 min-h-0">
      <View class="h-[53px] flex-row border-b border-border items-center">
        <View class="flex-1 min-w-0 flex-row pl-3 pr-2 items-center gap-3">
          <Text class={heading}>{t("version")}</Text>
          <TableSearch compact height={24} prefix="rustup-version-" value={versionQuery()} change={versionQuery.set} />
        </View>
        <View class={centered}><Text class={heading}>{t("isInstalled")}</Text></View>
        <View class={centered}><Text class={heading}>{t("rustup.default")}</Text></View>
        <View class={centered}><Text class={heading}>{t("action")}</Text></View>
      </View>
      <If when={!!state()?.toolchainError}>
        <Text class="px-3 py-2 text-sm text-destructive" accessibilityLiveRegion="assertive">
          {t("rustup.toolchainRead")} {state()?.toolchainError}
        </Text>
      </If>
      <If when={!!releases.error()}>
        <Text class="px-3 py-2 text-sm text-destructive" accessibilityLiveRegion="assertive">{releases.error()}</Text>
      </If>
      <If when={versions().length > 0} else={<Empty label={t(loading() || releases.loading() ? "loading" : "rustup.noVersions")} />}>
        <List testID="rustup-versions" accessibilityLabel={t("version")} each={versions()}
          estimatedItemSize={49.2} keyExtractor={row => row.key} class="flex-1 min-h-0">
          {row => {
            const id = () => row().toolchain?.id
            return <View class="h-[49.2px] flex-row items-center border-b border-border group hover:bg-accent"
              testID={"rustup-version-row-" + row().key}>
              <View class={leading}>
                <If when={!!id()} else={<Text class={font} style={{ numberOfLines: 1 }}>{row().version}</Text>}>
                  <Button testID={"rustup-reveal-" + row().key} accessibilityLabel={t("rustup.reveal") + " · " + row().version}
                    class="min-w-0 h-8 justify-center focus-visible:outline"
                    onPress={() => { const token = id(); if (token) void lookup.reveal(token).catch(fail) }}>
                    <Text class={font + " hover:text-warning"} style={{ numberOfLines: 1 }}>{row().version}</Text>
                  </Button>
                </If>
              </View>
              <Installed shown={!!id()} />
              <View class={centered}>
                <If when={row().isDefault}>
                  <View testID={"rustup-current-" + row().key} accessibilityLabel={t("rustup.default")}
                    class="size-6 items-center justify-center"><Glyph name="select" active /></View>
                </If>
                <If when={!row().isDefault && !!id()}>
                  <Button testID={"rustup-default-" + row().key}
                    accessibilityLabel={t("rustup.setDefault") + " · " + row().version}
                    tooltip={<Tip text={t("rustup.setDefault")} />}
                    disabled={blocked()}
                    class={button + " size-6 opacity-0 group-hover:opacity-100 focus-visible:opacity-100 transition-opacity"}
                    onPress={() => { const token = id(); if (token) actions.start({action: "default", id: token}, refresh) }}>
                    <Glyph name="select" />
                  </Button>
                </If>
              </View>
              <RowAction id={"rustup-version-action-" + row().key} installed={!!id()} disabled={id() ? blocked() : versionBlocked()}
                run={() => actions.start({action: id() ? "uninstall" : "install", version: row().version}, refresh)} />
            </View>
          }}
        </List>
      </If>
    </View>
  }

  function TargetTable() {
    return <View class="flex-1 min-h-0">
      <View class="h-[53px] flex-row border-b border-border items-center">
        <View class="flex-1 min-w-0 flex-row pl-3 pr-2 items-center gap-3">
          <Text class={heading}>{t("rustup.targets")}</Text>
          <TableSearch compact height={24} prefix="rustup-target-" value={targetQuery()} change={targetQuery.set} />
        </View>
        <View class={centered}><Text class={heading}>{t("isInstalled")}</Text></View>
        <View class={centered}><Text class={heading}>{t("action")}</Text></View>
      </View>
      <If when={!!state()?.targetError}>
        <Text class="px-3 py-2 text-sm text-destructive" accessibilityLiveRegion="assertive">
          {t("rustup.targetRead")} {state()?.targetError}
        </Text>
      </If>
      <If when={targets().length > 0} else={<Empty label={t(loading() ? "loading" : "rustup.noVersions")} />}>
        <List testID="rustup-targets" accessibilityLabel={t("rustup.targets")} each={targets()}
          estimatedItemSize={49.2} keyExtractor={row => row.name} class="flex-1 min-h-0">
          {row => <View class="h-[49.2px] flex-row items-center border-b border-border hover:bg-accent"
            testID={"rustup-target-row-" + row().name}>
            <View class={leading}>
              <Button testID={"rustup-target-copy-" + row().name} accessibilityLabel={t("copy") + " · " + row().name}
                class="min-w-0 h-8 justify-center focus-visible:outline"
                onPress={() => void copyTarget(row().name)}>
                <Text class={font + " hover:text-warning"} style={{ numberOfLines: 1 }}>{row().name}</Text>
              </Button>
            </View>
            <Installed shown={row().installed} />
            <RowAction id={"rustup-target-action-" + row().name} installed={row().installed} disabled={targetBlocked()}
              run={() => changeTarget(row())} />
          </View>}
        </List>
      </If>
    </View>
  }

  function Page() {
    effect(() => untracked(() => {
      // Match the original Rustup mount. Check the local manager every entry and
      // fill the shared Static list only if the versions page has not loaded it.
      if (!actions.busy()) void refresh()
      if (!releases.catalog().length && !releases.loading()) void releases.refresh()
    }))
    return <View class={panel} testID="rustup-panel">
      <Header label="Rustup" right={<IconButton id="rustup-refresh" name="icon_refresh"
        size={20} label={t("refresh")} loading={loading()} disabled={loading() || actions.busy()} onPress={() => void refresh()} />}>
        <View class="ml-4">
          <Segments id="rustup-tabs" joined="small" onCard value={tab()}
            onChange={value => { if (value === "version" || value === "target") tab.set(value) }} items={[
              { value: "version", title: t("version") },
              { value: "target", title: t("rustup.targets") },
            ]} />
        </View>
      </Header>
      <If when={actions.busy()} else={<>
        <If when={!!error()}><Text class="px-3 py-2 text-sm text-destructive" accessibilityLiveRegion="assertive">{error()}</Text></If>
        <If when={state()?.installed === false && !error()}>
          <View class="flex-1 flex-col items-center justify-center p-10 gap-5" testID="rustup-missing">
            <Text class={font}>Install Rustup?</Text>
            <Action id="rustup-install-manager" primary label={t("rustup.installConfirm")} disabled={blocked()}
              onPress={() => actions.start({action: "bootstrap"}, refresh)} />
          </View>
        </If>
        <If when={state()?.installed !== false && !error() && tab() === "version"}><VersionTable /></If>
        <If when={state()?.installed !== false && !error() && tab() === "target"}><TargetTable /></If>
      </>}>{actions.view()}</If>
    </View>
  }

  return {
    tab: { id: "rustup", title: () => "Rustup", page: () => <Page /> },
    pending: () => actions.busy(),
    dispose: () => { disposed = true; actions.dispose() },
  }
}

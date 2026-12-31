import { effect, openUrl, signal, Text, untracked, View } from "nsh"
import { StaticTable } from "./StaticTable"
import { ManagerContent } from "./ManagerContent"
import { t } from "../../lang/index"
import { fail } from "../../core/Notification"
import { CardAppearance } from "../UI/ModuleCard"
import { Action, Empty, faint, Header, IconButton, Segments } from "../UI/index"
import type { VersionManagerProvider } from "./Provider"
import type { Source } from "./PackageSources"

const titles = { static: "Static", brew: "Homebrew", port: "MacPorts" }
export const versionQueryMessages = { loading: "versionTable.gettingVersion", empty: "managerCatalog.empty" }

export default function VersionManager(p: { provider: VersionManagerProvider; headerHeight?: number }) {
  const previous = signal<Source>(p.provider.static ? "static" : "brew")
  const options = (): Source[] =>
    p.provider.catalogs?.options ?? [
      ...(p.provider.static ? ["static" as const] : []),
      ...(p.provider.brew ? ["brew" as const] : []),
    ]
  const extra = () => p.provider.extra?.selected() ?? false
  const selected = () =>
    p.provider.catalogs
      ? p.provider.catalogs.selected()
      : options().includes(previous())
        ? previous()
        : (options()[0] ?? null)
  const source = () => extra() ? null : selected()
  const choose = (value: string) => {
    if (p.provider.extra && value === p.provider.extra.id) {
      p.provider.extra.select(true)
      return
    }
    const next = options().find((id) => id === value)
    if (!next) return
    if (p.provider.catalogs) p.provider.catalogs.choose(next)
    else previous.set(next)
    p.provider.extra?.select(false)
  }
  const catalog = () => {
    const value = source()
    return value && value !== "static" ? p.provider.catalogs?.[value] : undefined
  }
  effect(() => {
    const value = source(),
      providers = p.provider
    return untracked(() => {
      if (extra()) return
      if (value === "static") return providers.static?.enter()
      if (value) {
        if (value === "brew" && providers.operations?.loadBrew) providers.operations.loadBrew()
        else void providers.catalogs?.load(value)
      } else providers.catalogs?.detectDefault()
    })
  })
  const refresh = () => {
    const value = source()
    if (extra()) void p.provider.extra?.refresh()
    else if (value === "static") void p.provider.static?.refresh()
    else if (value) void p.provider.catalogs?.load(value, true)
  }
  const showSources = () => !p.provider.title || options().length > 1 || !!p.provider.extra
  const loading = () => extra() ? !!p.provider.extra?.loading() : source() === "static"
    ? !!p.provider.static?.loading() : !!catalog()?.loading()
  return (
    <View class={CardAppearance().panel}>
      <Header
        minHeight={p.headerHeight}
        label={p.provider.title}
        right={
          <IconButton
            id="catalog-refresh"
            name="icon_refresh"
            size={24}
            label={t("refresh")}
            loading={catalog()?.fetching() ?? loading()}
            disabled={loading() || (!extra() && (source() === "static"
              ? !p.provider.static : !catalog() || (source() === "brew"
                ? !!p.provider.operations?.brewBusy?.() : !!p.provider.operations?.portBusy?.())))}
            onPress={refresh}
          />
        }
      >
        <If when={showSources()}>
          <View class="justify-center">
            <Segments
              id="version-source"
              joined="small" itemHeight={22} onCard
              value={(extra() ? p.provider.extra?.id : source()) ?? ""}
              onChange={choose}
              items={[
                ...options().map((value) => ({ value, title: titles[value] })),
                ...(p.provider.extra ? [{ value: p.provider.extra.id, title: p.provider.extra.title }] : []),
              ]}
            />
          </View>
        </If>
        <If when={p.provider.homepage}>
          <IconButton
            id="catalog-homepage"
            name="http"
            size={20}
            label={p.provider.homepage!.label}
            onPress={() => void openUrl(p.provider.homepage!.url).catch(fail)}
          />
        </If>
      </Header>
      <If when={!!p.provider.catalogs?.discoveryError()}>
        <Text class={"select-text p-2 " + faint}>{p.provider.catalogs?.discoveryError()}</Text>
      </If>
      <If when={source() === "static" && !!p.provider.static}>
        <StaticTable source={p.provider.static!} insetLibrary={p.provider.insetLibrary} copyMessage={p.provider.copyMessage}
          queryMessages={p.provider.queryMessages} inlineProgress={p.provider.inlineProgress} />
      </If>
      <If when={extra()}>{p.provider.extra?.page()}</If>
      <If when={source() === "brew" && !!p.provider.catalogs}>
        <ManagerContent insetLibrary={p.provider.insetBrewLibrary} copyMessage={p.provider.copyMessage} spacious={p.provider.spacious}
          loadingMessage={p.provider.queryMessages?.loading} manager="brew" catalog={p.provider.catalogs!.brew} operations={p.provider.operations} />
      </If>
      <If when={source() === "port" && !!p.provider.catalogs}>
        <ManagerContent insetLibrary={p.provider.insetPortLibrary} spacious={p.provider.spacious}
          copyMessage={p.provider.insetPortLibrary ? p.provider.copyMessage : undefined}
          loadingMessage={p.provider.insetPortLibrary ? p.provider.queryMessages?.loading : undefined}
          manager="port" catalog={p.provider.catalogs!.port} operations={p.provider.operations} />
      </If>
      <If when={!source() && !extra()}>
        <Empty label={t(options().length ? "loading" : "unavailable")} />
      </If>
      <If when={source() === "brew" && !!p.provider.brew &&
        !p.provider.operations?.updates?.installingBrew() &&
        (!catalog() || (!catalog()!.loading() && !catalog()!.error() && !!catalog()!.data()))}>
        <View class="flex-row flex-wrap items-center gap-2 border-t border-border px-3 py-2">
          <Text class={faint}>{p.provider.brew?.formula}</Text>
          <Action
            id="brew-version"
            label={t("brewVersion")}
            onPress={() => p.provider.brew?.run("version")}
          />
          <Action
            id="brew-install"
            disabled={!!p.provider.operations?.brewBusy?.()}
            label={t("install")}
            onPress={() => p.provider.brew?.run("install")}
          />
          <Action
            id="brew-uninstall"
            disabled={!!p.provider.operations?.brewBusy?.()}
            label={t("uninstall")}
            onPress={() => p.provider.brew?.run("uninstall")}
          />
          <Action
            id="brew-shell"
            label={t("terminal")}
            onPress={() => p.provider.brew?.run("shell")}
          />
        </View>
      </If>
    </View>
  )
}

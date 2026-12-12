import { effect, openUrl, signal, Text, untracked, View } from "nsh"
import { StaticTable } from "./StaticTable"
import { ManagerContent } from "./ManagerContent"
import { t } from "../../lang/index"
import { fail } from "../../core/Notification"
import { Action, Empty, faint, Header, IconButton, panel, Segments } from "../UI/index"
import type { VersionManagerProvider } from "./Provider"
import type { Manager, Source } from "./PackageSources"

const titles = { static: "Static", brew: "Homebrew", port: "MacPorts" }

export default function VersionManager(p: { provider: VersionManagerProvider }) {
  const previous = signal<Source>(p.provider.static ? "static" : "brew")
  const options = (): Source[] =>
    p.provider.catalogs?.options ?? [
      ...(p.provider.static ? ["static" as const] : []),
      ...(p.provider.brew ? ["brew" as const] : []),
    ]
  const source = () =>
    p.provider.catalogs
      ? p.provider.catalogs.selected()
      : options().includes(previous())
        ? previous()
        : (options()[0] ?? null)
  const choose = (value: string) => {
    const next = options().find((id) => id === value)
    if (!next) return
    if (p.provider.catalogs) p.provider.catalogs.choose(next)
    else previous.set(next)
  }
  const catalog = () => {
    const value = source()
    return value && value !== "static" ? p.provider.catalogs?.[value] : undefined
  }
  effect(() => {
    const value = source(),
      providers = p.provider
    return untracked(() => {
      if (value === "static") return providers.static?.enter()
      if (value) {
        if (value !== "brew" || !providers.operations?.ownBrewTerminal?.()) void providers.catalogs?.load(value)
      } else providers.catalogs?.detectDefault()
    })
  })
  const refresh = () => {
    const value = source()
    if (value === "static") void p.provider.static?.refresh()
    else if (value) void p.provider.catalogs?.load(value, true)
  }
  return (
    <View class={panel}>
      <Header
        label={p.provider.title}
        right={
          <IconButton
            id="catalog-refresh"
            name="icon_refresh"
            size={24}
            label={t("refresh")}
            disabled={
              source() === "static"
                ? !p.provider.static || p.provider.static.loading()
                : !catalog() || catalog()!.loading() || (source() === "brew" && !!p.provider.operations?.brewBusy?.())
            }
            onPress={refresh}
          />
        }
      >
        <If when={!p.provider.title || options().length > 1}>
          <Segments
            id="version-source"
            joined="small"
            value={source() ?? ""}
            onChange={choose}
            items={options().map((value) => ({ value, title: titles[value] }))}
          />
        </If>
        <If when={p.provider.homepage}>
          <IconButton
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
        <StaticTable source={p.provider.static!} />
      </If>
      <If when={!!catalog()}>
        <ManagerContent manager={source() as Manager} catalog={catalog()!} operations={p.provider.operations} />
      </If>
      <If when={!source()}>
        <Empty label={t(options().length ? "loading" : "unavailable")} />
      </If>
      <If when={source() === "brew" && !!p.provider.brew}>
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

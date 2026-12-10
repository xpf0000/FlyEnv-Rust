import { effect, untracked, openUrl, signal, Text, View } from "nsh"
import { StaticTable } from "./StaticTable"
import { t } from "../../lang/index"
import { fail } from "../../core/Notification"
import { Action, font, Header, IconButton, panel, Segments } from "../UI/index"
import type { VersionManagerProvider } from "./Provider"

export default function VersionManager(p: { provider: VersionManagerProvider }) {
  const source = signal(p.provider.static ? "static" : "brew")
  effect(() => {
    const data = p.provider.static
    const brew = p.provider.brew
    return untracked(() => {
      if ((source() === "static" && !data) || (source() === "brew" && !brew))
        source.set(data ? "static" : "brew")
      return data?.enter()
    })
  })
  return (
    <View class={panel}>
      <Header
        right={
          <If when={source() === "static" && !!p.provider.static}>
            <IconButton
              id="catalog-refresh"
              name="icon_refresh"
              label={t("refresh")}
              disabled={p.provider.static?.loading() ?? true}
              onPress={() => void p.provider.static?.refresh()}
            />
          </If>
        }
      >
        <Segments
          value={source()}
          onChange={(v) => source.set(v)}
          items={[
            ...(p.provider.static ? [{ value: "static", title: "Static" }] : []),
            ...(p.provider.brew ? [{ value: "brew", title: "Homebrew" }] : []),
          ]}
        />
        <If when={p.provider.homepage}>
          <IconButton
            name="http"
            label={p.provider.homepage!.label}
            onPress={() => {
              void openUrl(p.provider.homepage!.url).catch(fail)
            }}
          />
        </If>
      </Header>
      <If
        when={source() === "static"}
        else={
          <View class="gap-4 p-4">
            <Text class={font}>Homebrew · {p.provider.brew?.formula}</Text>
            <View class="flex-row flex-wrap gap-2">
              <Action
                id="brew-version"
                label={t("brewVersion")}
                onPress={() => p.provider.brew?.run("version")}
              />
              <Action
                id="brew-install"
                label={t("install")}
                onPress={() => p.provider.brew?.run("install")}
              />
              <Action
                id="brew-uninstall"
                label={t("uninstall")}
                onPress={() => p.provider.brew?.run("uninstall")}
              />
              <Action
                id="brew-shell"
                label={t("terminal")}
                onPress={() => p.provider.brew?.run("shell")}
              />
            </View>
          </View>
        }
      >
        <If when={p.provider.static}>
          <StaticTable source={p.provider.static!} />
        </If>
      </If>
    </View>
  )
}

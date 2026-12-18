import { Image, platform, Scroll, Text, View, windowSize } from "nsh"
import { Button } from "nsh/base"
import { t, locale, localeOptions } from "../../lang/index"
import { images } from "../../components/UI/icons"
import { fail } from "../../core/Notification"
import { saveSettings, settings, trayStyle, type Preferences } from "../../store/Preferences"
import { accents } from "../../theme/index"
import { ChoiceField, font, panel, Segments, Tip } from "../../components/UI/index"

import type { AppModules } from "../../core/AppModules"
import { License } from "./License"
import { PluginMarket } from "./Plugins/Index"
import { Visibility } from "./Visibility"
import About from "./About"
import EditorSettings from "./EditorSettings"
import { LegacyPreferences } from "../../components/Settings/LegacyPreferences"
import { LegacyVersions } from "./LegacyVersions"

export default function Settings(p: { modules: AppModules; tab: { (): string; set(v: string): void } }) {
  return (
    <View class="flex-1 min-w-0 gap-3">
      <View class="shrink-0" style={{ paddingLeft: windowSize().width <= 960 ? 20 : 0 }}>
        <Segments id="setup-tabs" value={p.tab()} onChange={v => p.tab.set(v)}
          items={["base", "module", "editor", "licenses", "about", "plugins"].map(value => ({ value, title: t("setup." + value) }))} />
      </View>
      <If when={p.tab() === "base"}><Appearance modules={p.modules} /></If>
      <If when={p.tab() === "module"}><Visibility modules={p.modules} /></If>
      <If when={p.tab() === "editor"}><EditorSettings /></If>
      <If when={p.tab() === "licenses"}><License /></If>
      <If when={p.tab() === "about"}><About /></If>
      <If when={p.tab() === "plugins"}><PluginMarket licenses={() => p.tab.set("licenses")} /></If>
    </View>
  )
}
function Appearance(p: { modules: AppModules }) {
  const update = (changes: Partial<Preferences>) =>
    void saveSettings(changes).catch(fail)
  return (
    <View class={panel}>
      <Scroll class="flex-1">
        <View class="gap-6 p-5">
          <View class="flex-row items-center gap-3">
            <Image src={images.logo} class="size-10" />
            <Text class="text-lg font-semibold text-foreground">FlyEnv</Text>
          </View>
          <View class="gap-2">
            <Text class={font}>{t("language")}</Text>
            <ChoiceField
              id="settings-language"
              label={t("language")}
              items={localeOptions}
              value={locale()}
              onChange={(v) => update({ locale: v as Preferences["locale"] })}
            />
          </View>
          <View class="gap-2">
            <Text class={font}>{t("theme")}</Text>
            <ChoiceField
              id="settings-theme"
              label={t("theme")}
              items={["system", "light", "dark"].map((value) => ({ value, title: t(value) }))}
              value={settings().theme}
              onChange={(v) => update({ theme: v as Preferences["theme"] })}
            />
          </View>
          <If when={["macos", "windows", "linux"].includes(platform.os)}>
            <View class="gap-2">
              <Text class={font}>{t("setup.trayStyle")}</Text>
              <ChoiceField id="settings-tray-style" label={t("setup.trayStyle")}
                items={["classic", "modern"].map((value) => ({ value, title: t("setup." + value) }))}
                value={trayStyle()}
                onChange={value => update({ trayStyle: value as Preferences["trayStyle"] })} />
            </View>
          </If>
          <View class="gap-2">
            <Text class={font}>{t("accent")}</Text>
            <View class="flex-row gap-2">
              <Each of={Object.entries(accents)} key={(v) => v[0]}>
                {(v) => (
                  <Button
                    testID={"accent-" + v()[0]}
                    accessibilityLabel={t(v()[0])}
                    tooltip={<Tip text={t(v()[0])} />}
                    selected={v()[1] === settings().accent}
                    class="size-8 items-center justify-center rounded-full border border-border active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring"
                    style={{ backgroundColor: v()[1] }}
                    onPress={() => update({ accent: v()[1] })}
                  >
                    <Text class="text-sm text-primary-foreground">
                      {settings().accent === v()[1] ? "✓" : ""}
                    </Text>
                  </Button>
                )}
              </Each>
            </View>
          </View>
          <If when={platform.os === "macos"}>
            <View class="flex-row flex-wrap gap-2">
              <LegacyPreferences modules={p.modules} id="settings-legacy-preferences" />
              <LegacyVersions modules={p.modules} />
            </View>
          </If>
        </View>
      </Scroll>
    </View>
  )
}

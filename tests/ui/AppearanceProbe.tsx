import { mount, setColorScheme, signal, Text, token, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action, ChoiceField, Segments, Toggle } from "../../src/components/UI/index"
import { locale, localeOptions, t, type Locale } from "../../src/lang/index"
function Probe() {
  const tab = signal("service"),
    enabled = signal(false)
  return (
    <View class="flex-1 bg-background gap-3 p-4">
      <Segments
        items={["service", "versions", "config"].map((value) => ({ value, title: t(value) }))}
        value={tab()}
        onChange={(v) => tab.set(v)}
      />
      <Toggle
        id="service-toggle"
        label="Service"
        checked={enabled()}
        onChange={() => enabled.update((v) => !v)}
      />
      <ChoiceField
        id="language"
        label={t("language")}
        value={locale()}
        items={localeOptions}
        onChange={(v) => locale.set(v as Locale)}
      />
      <Action id="dark" label={t("dark")} onPress={() => setColorScheme("dark")} />
      <Text>{t(tab()) + " / " + t(enabled() ? "running" : "stopped")}</Text>
      <Text>{token("background")}</Text>
      <Text>{t("matches", { count: 3 })}</Text>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)

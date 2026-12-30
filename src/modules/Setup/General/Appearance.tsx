import { colorScheme, Image, reduceMotion, signal, View, type ViewRef } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { request, type AppTheme, type Languages } from "../../../bridge"
import { HelperTip } from "../../../components/FlyEnvHelper/Index"
import { icon } from "../../../components/UI/icons"
import { messageError } from "../../../core/Notification"
import { locale } from "../../../lang"
import { refreshLanguage, saveSettings, settings } from "../../../store/Preferences"
import { general, row, SettingsCard, SettingsSelect, update } from "./Fields"

const choices = signal<{ value: string; title: string }[]>([])
const listing = signal(false)
const switching = signal(false)

// Keep the original option codes distinct. A custom "zh-CN" can appear
// alongside the built-in "zh" even though both resolve to the same pack.
const menuCode = (code: string) => code === "zh-CN" ? "zh" : code

// Electron compares custom codes by letter, then by case. QuickJS compares
// code points, so fold case and put '_' before '-' for locale identifiers.
function compareCodes(a: string, b: string) {
  const primary = (code: string) => code.toLowerCase().replaceAll("_", " ")
  return primary(a).localeCompare(primary(b)) || (a < b ? 1 : a > b ? -1 : 0)
}

async function listLanguages() {
  if (listing()) return
  listing.set(true)
  try {
    const { builtIn, custom } = await request<Languages>("settings.languages")
    custom.sort((a, b) => compareCodes(a.locale, b.locale))
    choices.set([
      ...builtIn.map(item => ({ value: item.locale, title: item.locale + " - " + item.label })),
      ...custom.map(item => ({ value: item.locale, title: item.label })),
    ])
    const current = settings().locale
    if (custom.some(item => item.locale === menuCode(current))) await refreshLanguage(current)
  } catch (error) {
    messageError(error)
  } finally {
    listing.set(false)
  }
}

async function changeLanguage(code: string) {
  if (switching() || (code === menuCode(settings().locale) && menuCode(locale()) === code)) return
  switching.set(true)
  try {
    await saveSettings({ locale: code === "zh" ? "zh-CN" : code })
  } catch (error) {
    messageError(error)
  } finally {
    switching.set(false)
  }
}

function LanguageTools() {
  let refresh: ViewRef | undefined
  let folder: ViewRef | undefined
  return <>
    <View class="w-7 items-center">
      <Button testID="settings-language-refresh" disabled={listing()} busy={listing()} accessibilityLabel={general("setup.langTips")}
        ref={view => { refresh = view }} tooltip={<HelperTip hint="top" text={general("setup.langTips")} anchor={() => refresh} />}
        onPress={() => void listLanguages()}
        class="group size-[22px] items-center justify-center rounded focus-visible:ring-2 focus-visible:ring-ring">
        <Image src={icon(listing() ? "Loading" : "Refresh")} class={"size-4 tint-foreground dark:tint-form-line group-hover:tint-primary" +
          (listing() && !reduceMotion() ? " animate-spin" : "")} />
      </Button>
    </View>
    <Button testID="settings-language-folder" accessibilityLabel={general("setup.openLangDir")}
      ref={view => { folder = view }} tooltip={<HelperTip hint="top" text={general("setup.openLangDir")} anchor={() => folder} />}
      onPress={() => void FlyEnv.openLanguageDirectory(locale()).catch(messageError)}
      class="group size-[22px] items-center justify-center rounded focus-visible:ring-2 focus-visible:ring-ring">
      <Image src={icon("FolderOpened")} class="size-4 tint-foreground dark:tint-form-line group-hover:tint-primary" />
    </Button>
  </>
}

export function Appearance() {
  void listLanguages()
  return <View class={row}>
    <SettingsCard id="settings-language" title={general("base.lang")} buttons={<LanguageTools />}>
      <SettingsSelect id="settings-language" title={general("base.lang")} value={menuCode(locale())}
        placeholder={general("base.changeLang")} choices={choices()} disabled={switching()} change={changeLanguage} />
    </SettingsCard>
    <SettingsCard id="settings-theme" title={general("base.theme")}>
      <SettingsSelect id="settings-theme" title={general("base.theme")}
        value={settings().themeInherited ? colorScheme() : settings().theme}
        choices={[
          { value: "dark", title: general("base.themeDark") },
          { value: "light", title: general("base.themeLight") },
          { value: "system", title: general("base.themeAuto") },
        ]} change={value => update({ theme: value as AppTheme })} />
    </SettingsCard>
  </View>
}

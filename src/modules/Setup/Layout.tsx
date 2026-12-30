import { Scroll, View, windowSize, type JSX } from "nsh"
import { Segments } from "../../components/UI"
import { locale, t } from "../../lang"
import "./General/Messages"

const tabs = [
  ["base", "general.base.setupBase"], ["module", "general.setup.moduleTitle"], ["editor", "setup.editor"],
  ["licenses", "general.setup.Licenses"], ["about", "general.base.about"], ["plugins", "general.setup.pluginsTitle"],
]

type SettingsTab = { (): string; set(value: string): void }

export function SettingsLayout(p: { tab: SettingsTab; children?: JSX.Element }) {
  return (
    <View class="flex-1 min-w-0 gap-3">
      <View class={locale() === "zh-CN" ? "shrink-0 tracking-[0.2px]" : "shrink-0"}
        style={{ paddingLeft: windowSize().width <= 960 ? 20 : 0 }}>
        <Segments id="setup-tabs" elevated value={p.tab()} onChange={v => p.tab.set(v)}
          items={tabs.map(([value, key]) => ({ value, title: t(key) }))} />
      </View>
      {p.children}
    </View>
  )
}

// Setup/Index.vue leaves 20px above Common.vue. The shell already accounts
// for the right and bottom insets of .main-block.
export function BaseScroll(p: { children?: JSX.Element }) {
  return (
    <View class="mt-2 flex-1 min-h-0 min-w-0 overflow-hidden bg-background">
      <Scroll testID="setup-base-scroll" bounces={false} class="flex-1">{p.children}</Scroll>
    </View>
  )
}

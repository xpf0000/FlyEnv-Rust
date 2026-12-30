import type { AppModules } from "../../core/AppModules"
import { General } from "./General/Index"
import { SettingsLayout } from "./Layout"
import { License } from "./License"
import { PluginMarket } from "./Plugins/Index"
import { Visibility } from "./Visibility"
import About from "./About"
import EditorSettings from "./EditorSettings"

export default function Settings(p: { modules: AppModules; tab: { (): string; set(v: string): void } }) {
  return (
    <SettingsLayout tab={p.tab}>
      <If when={p.tab() === "base"}><General /></If>
      <If when={p.tab() === "module"}><Visibility modules={p.modules} /></If>
      <If when={p.tab() === "editor"}><EditorSettings /></If>
      <If when={p.tab() === "licenses"}><License /></If>
      <If when={p.tab() === "about"}><About /></If>
      <If when={p.tab() === "plugins"}><PluginMarket licenses={() => p.tab.set("licenses")} /></If>
    </SettingsLayout>
  )
}

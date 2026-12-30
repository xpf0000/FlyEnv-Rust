import { platform, View } from "nsh"
import { WindowsSettings } from "../../../components/FlyEnvHelper/Windows"
import { HelperSettings } from "../../../components/FlyEnvHelper/Index"
import { settings } from "../../../store/Preferences"
import { BaseScroll } from "../Layout"
import { Appearance } from "./Appearance"
import { general, row, ToggleCard, update } from "./Fields"
import { ProxySettings } from "./Proxy"
import { Sources } from "./Sources"
import { Startup, TrayStyle } from "./Startup"

export function General() {
  return <BaseScroll>
    <Appearance />
    <ProxySettings />
    <If when={platform.os === "macos"}><Sources /></If>
    <View class={row}>
      <ToggleCard id="settings-force-start" title={general("util.forceStart")} tip={general("util.forceStartInfo")}
        helpId="force-start-help" checked={!!settings().forceStart} change={forceStart => update({ forceStart })} />
      <ToggleCard id="settings-show-ai" title={general("util.showAIRobot")} checked={settings().showAIRobot !== false}
        change={showAIRobot => update({ showAIRobot })} />
    </View>
    <View class={row}>
      <ToggleCard id="settings-show-tool" title={general("util.showToolBtn")} checked={settings().showTool !== false}
        change={showTool => update({ showTool })} />
      <ToggleCard id="settings-auto-check" title={general("base.autoUpdate")} checked={settings().autoCheck !== false}
        change={autoCheck => update({ autoCheck })} />
    </View>
    <Startup />
    <View class={row}>
      <ToggleCard id="settings-auto-hide" title={general("setup.autoHide")} tip={general("setup.autoHideTips")}
        helpId="auto-hide-help" checked={!!settings().autoHide} change={autoHide => update({ autoHide })} />
      <TrayStyle />
    </View>
    <If when={platform.os === "macos" || platform.os === "linux"}><HelperSettings /></If>
    <If when={platform.os === "windows"}><WindowsSettings /></If>
  </BaseScroll>
}

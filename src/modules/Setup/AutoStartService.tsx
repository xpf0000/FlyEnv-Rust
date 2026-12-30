import { View } from "nsh"
import { general, half, row, ToggleCard, type Toggle } from "./General/Fields"

export function AutoStartService(p: Toggle & { login?: Toggle }) {
  return <View testID="auto-start-row" class={row}>
    <If when={!!p.login} else={<View class={half} />}>
      <ToggleCard id="auto-launch" helpId="auto-launch-help"
        title={general("setup.autoLaunch")} tip={general("setup.autoLaunchTips")}
        checked={p.login!.checked} disabled={p.login!.disabled} change={value => p.login!.change(value)} />
    </If>
    <ToggleCard id="auto-start-service" helpId="auto-start-help"
      title={general("setup.autoStartService")} tip={general("setup.autoStartServiceTips")}
      checked={p.checked} change={p.change} />
  </View>
}

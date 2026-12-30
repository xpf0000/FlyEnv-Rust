import { Text } from "nsh"
import { Radio, RadioGroup } from "nsh/base"
import { settings, trayStyle } from "../../../store/Preferences"
import { AutoStartService } from "../AutoStartService"
import { general, SettingsCard, update } from "./Fields"
import { login, readLogin } from "./Login"

export function Startup() {
  void readLogin()
  return <AutoStartService checked={!!settings().autoStartService} change={autoStartService => update({ autoStartService })}
    login={login()} />
}

const styles = ["classic", "modern"] as const

export function TrayStyle() {
  return <SettingsCard id="settings-tray-style" title={general("tray.trayMenuBarStyle")} tip={general("tray.trayMenuBarStyleTips")} helpId="tray-style-help">
    <RadioGroup axis="horizontal" testID="settings-tray-style" class="h-[30px] flex-row min-w-0 items-start"
      accessibilityLabel={general("tray.trayMenuBarStyle")}>
      <Each of={styles} key={value => value}>
        {item => <Radio testID={"settings-tray-" + item()} accessibilityLabel={general("tray." + item())}
          checked={trayStyle() === item()} onChange={() => { if (trayStyle() !== item()) update({ trayStyle: item() }) }}
          class={"group h-[30px] px-[14.5px] border items-center justify-center focus-visible:ring-2 focus-visible:ring-ring " +
            (item() === "classic" ? "rounded-l " : "rounded-r border-l-0 pl-[15px] ") +
            (trayStyle() === item() ? "bg-primary border-primary" : "bg-onboarding-card border-form-border")}>
          <Text class={"text-sm font-normal " + (trayStyle() === item()
            ? "text-primary-foreground" : "text-dialog-foreground group-hover:text-primary")}>{general("tray." + item())}</Text>
        </Radio>}
      </Each>
    </RadioGroup>
  </SettingsCard>
}

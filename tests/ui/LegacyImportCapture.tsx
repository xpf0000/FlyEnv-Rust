// The original General page has no import actions. Keep the import dialogs
// exercised in isolation with their real controllers and file pickers.
import { mount, View } from "nsh"
import { Window } from "nsh/desktop"
import AppShell from "../../src/app/AppShell"
import { modules, sessions, requestExit, groupPower, desktopStartup } from "../../src/app/Composition"
import { LegacyPreferences } from "../../src/components/Settings/LegacyPreferences"
import { LegacyVersions } from "../../src/modules/Setup/LegacyVersions"

mount(() => <Window id="main" title="FlyEnv" defaultSize={{ width: 1200, height: 800 }}
  titleBar={{ style: "hidden", height: 30 }}>
  <AppShell modules={modules} sessions={sessions} requestExit={requestExit} groupPower={groupPower} startup={desktopStartup} />
  <If when={modules.selected()?.moduleType === "settings"}>
    <View class="absolute bottom-4 right-4 flex-row items-center gap-2 rounded-lg p-2 bg-background">
      <LegacyPreferences modules={modules} id="settings-legacy-preferences" />
      <LegacyVersions modules={modules} />
    </View>
  </If>
</Window>)

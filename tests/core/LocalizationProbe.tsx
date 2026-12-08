import { mount, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI/index"
import { locale, registerMessages, t } from "../../src/lang/index"
import "../../src/modules/Nginx/lang"

function Probe() {
  return (
    <View>
      <Action
        id="register"
        label="Register dictionary"
        onPress={() =>
          registerMessages("example", {
            save: ["Keep {count}", "保留 {count}"],
            onlyEnglish: ["English fallback"],
          })
        }
      />
      <Action id="translate" label="简体中文" onPress={() => locale.set("zh-CN")} />
      <Text>{t("example.save", { count: 3 })}</Text>
      <Text>{t("example.onlyEnglish")}</Text>
      <Text>{t("nginx.noHttp") + " / " + t("noHttp")}</Text>
      <Text>{t("nginx.matches", { count: 4 })}</Text>
      <Text>{t("terminal.session_missing")}</Text>
      <Text>{t("example.unknownKey")}</Text>
    </View>
  )
}

mount(() => <Window id="main">{Probe}</Window>)

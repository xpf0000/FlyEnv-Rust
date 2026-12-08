import { View, windowSize } from "nsh"
import type { ModuleDefinition } from "../../core/AppModules"
import { t } from "../../lang/index"
import { IconButton } from "../../components/UI/index"

export default function TitleBar(p: {
  folded: boolean
  service?: ModuleDefinition["service"]
  fold: () => void
  exit: () => void
  activity: () => void
}) {
  return (
    <View
      class={
        (p.folded ? "items-center gap-1" : "flex-row items-center justify-between") + " px-3 pb-2"
      }
      style={{ paddingTop: 32 }}
    >
      <IconButton name="exit" label={t("exit")} onPress={() => p.exit()} />
      <IconButton name="log" label={t("lastAction")} onPress={() => p.activity()} />
      <IconButton
        name="switch"
        label={t("nginx.group")}
        disabled={p.service?.disabled() ?? true}
        onPress={() => p.service?.toggle()}
      />
      <IconButton
        name={p.folded ? "expand" : "fold"}
        label={t(p.folded ? "expand" : "collapse")}
        disabled={windowSize().width < 960}
        onPress={() => p.fold()}
      />
    </View>
  )
}

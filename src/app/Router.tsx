import { View } from "nsh"
import type { AppModules, ModuleDefinition } from "../core/AppModules"
import { localizedLabel, t } from "../lang/index"
import { Empty, Header, panel } from "../components/UI/index"

export default function Router(p: { modules: AppModules }) {
  const route = (): ModuleDefinition[] => {
    const item = p.modules.selected()
    return item ? [item] : []
  }
  return (
    <Each of={route()} key={(module) => module.typeFlag}>
      {(item) => {
        const Page = item().page
        const name = () => localizedLabel(item().label)
        if (Page) return <Page />
        return (
          <View class={panel}>
            <Header label={name()} />
            <Empty label={t("unmigrated", { module: name() })} />
          </View>
        )
      }}
    </Each>
  )
}

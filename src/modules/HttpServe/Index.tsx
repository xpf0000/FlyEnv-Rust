import { effect, View, windowSize } from "nsh"
import { Segments } from "../../components/UI"
import { t } from "../../lang"
import { List, type ListProps } from "./List"

export function Index(p: ListProps & { choosing: boolean; choose: () => void; watch: () => () => void }) {
  effect(() => p.watch())
  // The main window folds the aside below 960 (800 is folded, 960 can be
  // expanded). Original SCSS adds 20 points to the direct toolbar at <=960.
  return <View testID="http-serve-page" class="flex-1 min-h-0 min-w-0 -mr-2 -mb-5">
    <View class="shrink-0" style={{ marginLeft: windowSize().width <= 960 ? 20 : 0 }}>
      <Segments id="http-serve-toolbar" items={[{ value: "http-serve-add", title: t("add"), disabled: p.choosing }]}
        value="http-serve-add" onChange={p.choose} />
    </View>
    <List rows={p.rows} loading={p.loading} choosing={p.choosing} choose={p.choose} retry={p.retry}
      dropped={p.dropped} working={p.working} start={p.start} stop={p.stop} remove={p.remove}
      openDirectory={p.openDirectory} loadQr={p.loadQr} saveQr={p.saveQr} />
  </View>
}

import { cleanup, Clipboard, View } from "nsh"
import { Action, Empty } from "../../components/UI"
import type { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Extensions } from "./ExtensionLists"
import { directive, xdebugTemplate } from "./ExtensionConfig"
import { ExtensionTable, type ExtensionAction, type ExtensionRow } from "./ExtensionTable"

registerMessages("phpExtensionCopy", {
  link: ["Extension link copied to clipboard", "扩展链接已复制到剪贴板"],
  template: ["xdebug configuration template copied to clipboard", "xdebug配置模板已复制到剪贴板"],
})

export function ExtensionSourceView(p: { state: Extensions; operations: CatalogOperations }) {
  const state = p.state
  const source = state.source.value()
  if (source !== "brew" && source !== "port") return <View class="flex-1" testID="php-packages-default" />
  const catalog = state.packages
  let mounted = true
  cleanup(() => { mounted = false })
  const tap = () => {
    const data = catalog.value()
    if (!mounted || !data?.missingTap || catalog.busy() || catalog.error()) return
    void p.operations.addTap(data.missingTap, data.managerPath, () => state.loadPackages(true))
  }
  void state.loadPackages().then(loaded => {
    if (loaded && mounted && !p.operations.brewBusy() && state.offerTap()) tap()
  })
  const action = async (kind: ExtensionAction, row: ExtensionRow) => {
    const data = catalog.value()
    if (!data || !row.status || (kind !== "copy" && kind !== "template")) return
    const template = kind === "template"
    const text = template ? xdebugTemplate(row, data.outputDir) : directive(row)
    if (await Clipboard.writeText(text) === "failed") notify("clipboardError", undefined, true)
    else notify(template ? "phpExtensionCopy.template" : "phpExtensionCopy.link")
  }
  return <View class="flex-1 min-h-0">
    <If when={!!catalog.error()}>
      <Empty label={catalog.error()} action={<Action id="php-packages-retry" label={t("retry")}
        onPress={() => void state.loadPackages(true)} />} />
    </If>
    <If when={!!catalog.value()?.missingTap && !catalog.error()}>
      <View class="flex-row items-center px-3 py-1">
        <Action id="php-packages-tap" label={t("managerCatalog.tap", { tap: catalog.value()?.missingTap ?? "" })}
          disabled={catalog.busy() || p.operations.brewBusy()} onPress={tap} />
      </View>
    </If>
    <If when={!catalog.error()}>
      <ExtensionTable source={source} rows={state.rows()} busy={state.packageBusy()} blocked
        canRemove={false} upgrade={() => undefined} action={(kind, row) => void action(kind, row).catch(fail)} />
    </If>
  </View>
}

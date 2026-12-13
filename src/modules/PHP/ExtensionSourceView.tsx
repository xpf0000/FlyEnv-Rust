import { cleanup, Clipboard, View } from "nsh"
import { Action, confirm, Empty } from "../../components/UI"
import { UpgradeDialog } from "../../components/VersionManager/brew/UpgradeDialog"
import { PackageTerminal } from "../../components/VersionManager/ManagerContent"
import { UpdateWarning } from "../../components/VersionManager/ManagerTable"
import { packageCommand } from "../../components/VersionManager/PackageSources"
import type { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Extensions } from "./ExtensionLists"
import { directive, xdebugTemplate } from "./ExtensionConfig"
import { ExtensionTable, type ExtensionAction, type ExtensionRow } from "./ExtensionTable"

registerMessages("phpExtensionCopy", {
  remove: ["Delete {file}?", "确定删除 {file} 吗？"],
  link: ["Extension link copied to clipboard", "扩展链接已复制到剪贴板"],
  template: ["xdebug configuration template copied to clipboard", "xdebug配置模板已复制到剪贴板"],
})

export function ExtensionSourceView(p: { bin: string; state: Extensions; operations: CatalogOperations }) {
  const state = p.state
  const source = state.source.value()
  if (source !== "brew" && source !== "port") return <View class="flex-1" testID="php-packages-default" />
  const catalog = state.packages
  const task = p.operations.updates
  const owner = p.operations.relatedOwner(p.bin, () => state.loadPackages(true), source)
  const own = () => task.relatedBin() === p.bin && task.port() === (source === "port")
  const terminal = () => own() && task.visible()
  let mounted = true
  cleanup(() => {
    mounted = false
    task.releasePreview(owner)
  })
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
    if (!mounted || !data || catalog.error() || state.packageBusy()) return
    if (kind === "delete") {
      const folder = state.folder.value()
      if (!row.status || !folder || p.operations.brewBusy()) return
      const file = folder.path + "/" + row.soname
      if (!await confirm(t("phpPackages.delete"), t("phpExtensionCopy.remove", { file }))) return
      if (!mounted || state.packageBusy() || catalog.value() !== data || state.folder.value() !== folder) return
      await p.operations.removeRelated({
        source, managerPath: data.managerPath, bin: p.bin, name: row.libName,
        revision: folder.revision, confirmed: true,
      }, async () => {
        await state.folder.load(true)
        if (state.folder.error()) fail(state.folder.error())
      })
      return
    }
    if (kind === "install" || kind === "upgrade" || kind === "cleanup") {
      if (p.operations.brewBusy()) return
      const name = row.libName
      if (kind === "install") {
        if (row.status) return
        const command = packageCommand(source, { name, version: "", installationKnown: true, installed: [], active: null },
          { path: data.managerPath, elevated: data.elevated })
        if (!command || !await confirm(source === "port" ? "MacPorts" : "Homebrew", t("managerCatalog.confirm", { command }))) return
        if (mounted && !p.operations.brewBusy() && !state.packageBusy() && catalog.value() === data)
          task.installRelated(owner, data.managerPath, name)
        return
      }
      if (source !== "brew") return
      const snapshot = state.updates?.get(name)
      if (!snapshot || snapshot.identity.bin !== data.managerPath) return
      const selection = { relatedBin: p.bin, managerPath: data.managerPath, name,
        version: snapshot.availableVersion, fingerprint: snapshot.fingerprint }
      if (kind === "upgrade" && snapshot.outdated && snapshot.eligible) await task.prepare(owner, selection)
      if (kind === "cleanup" && snapshot.kegs.length > 1 && snapshot.reason !== "identity") task.cleanup(owner, selection)
      return
    }
    if (!row.status || (kind !== "copy" && kind !== "template")) return
    const template = kind === "template"
    const text = template ? xdebugTemplate(row, data.outputDir) : directive(row)
    if (await Clipboard.writeText(text) === "failed") notify("clipboardError", undefined, true)
    else notify(template ? "phpExtensionCopy.template" : "phpExtensionCopy.link")
  }
  return <View class="flex-1 min-h-0">
    <If when={own() && !!task.preview()}>
      <UpgradeDialog preview={task.preview()!} warnSeries={false}
        confirm={keep => task.confirm(keep)} cancel={() => task.decline()} />
    </If>
    <If when={terminal()}><PackageTerminal task={task} /></If>
    <If when={!terminal() && !!state.updates?.error()}>
      <UpdateWarning error={state.updates?.error() ?? ""} />
    </If>
    <If when={!terminal() && !!catalog.error()}>
      <Empty label={catalog.error()} action={<Action id="php-packages-retry" label={t("retry")}
        onPress={() => void state.loadPackages(true)} />} />
    </If>
    <If when={!terminal() && !!catalog.value()?.missingTap && !catalog.error()}>
      <View class="flex-row items-center px-3 py-1">
        <Action id="php-packages-tap" label={t("managerCatalog.tap", { tap: catalog.value()?.missingTap ?? "" })}
          disabled={catalog.busy() || p.operations.brewBusy()} onPress={tap} />
      </View>
    </If>
    <If when={!terminal() && !catalog.error()}>
      <ExtensionTable source={source} rows={state.rows()} busy={state.packageBusy()} blocked={p.operations.brewBusy()}
        canRemove={!p.operations.brewBusy()} upgrade={row => state.updates?.get(row.libName)} action={(kind, row) => void action(kind, row).catch(fail)} />
    </If>
  </View>
}

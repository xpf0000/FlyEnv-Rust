import { cleanup, Clipboard, computed, effect, signal, untracked, View } from "nsh"
import { Action, confirm, Empty } from "../../components/UI"
import { UpgradeDialog } from "../../components/VersionManager/brew/UpgradeDialog"
import { PackageTerminal } from "../../components/VersionManager/ManagerContent"
import { UpdateWarning } from "../../components/VersionManager/ManagerTable"
import { packageCommand, shellArgument } from "../../components/VersionManager/PackageSources"
import type { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Extensions } from "./ExtensionLists"
import type { ConfigFile } from "../../bridge"
import { directive, extensionIni, xdebugTemplate } from "./ExtensionConfig"
import { ExtensionTable, type ExtensionAction, type ExtensionRow } from "./ExtensionTable"

registerMessages("phpExtensionCopy", {
  enabled: ["Enabled {name} in php.ini", "已在 php.ini 中启用 {name}"],
  disabled: ["Disabled {name} in php.ini", "已在 php.ini 中停用 {name}"],
  invalidPath: ["Cannot write the extension path to php.ini.", "无法将扩展路径写入 php.ini。"],
  draft: ["Save or discard your php.ini edits first.", "请先保存或放弃 php.ini 中的修改。"],
  remove: ["Delete {file}?", "确定删除 {file} 吗？"],
  link: ["Extension link copied to clipboard", "扩展链接已复制到剪贴板"],
  template: ["xdebug configuration template copied to clipboard", "xdebug配置模板已复制到剪贴板"],
})

export function ExtensionSourceView(p: {
  bin: string
  state: Extensions
  operations: CatalogOperations
  editing?: boolean
  readIni?(): Promise<ConfigFile>
  saveIni?(text: string, revision: string): Promise<ConfigFile>
}) {
  const state = p.state
  const source = state.source.value()
  if (source !== "brew" && source !== "port") return <View class="flex-1" testID="php-packages-default" />
  const catalog = state.packages
  const task = p.operations.task(source)
  const owner = p.operations.relatedOwner(p.bin, () => state.loadPackages(true), source)
  const own = () => task.relatedBin() === p.bin
  const busy = () => p.operations.managerBusy(source)
  const terminal = () => own() && task.visible()
  let mounted = true
  const file = signal<ConfigFile | undefined>(undefined)
  const settings = computed(() => file() ? extensionIni(file()!.text) : undefined)
  const saving = signal(false)
  let generation = 0
  const reload = async () => {
    if (!p.readIni) return
    const turn = ++generation
    file.set(undefined)
    try {
      const next = await p.readIni()
      if (mounted && generation === turn) file.set(next)
    } catch (error) {
      if (mounted && generation === turn) fail(error)
    }
  }
  effect(() => {
    if (!p.editing && state.folder.value()) untracked(() => { void reload() })
  })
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
    if (loaded && mounted && !busy() && state.offerTap()) tap()
  })
  const action = async (kind: ExtensionAction, row: ExtensionRow) => {
    const data = catalog.value()
    if (!mounted || !data || catalog.error() || state.packageBusy()) return
    if (saving()) return
    if (kind === "toggle") {
      const current = file(), ini = settings()
      if (!row.status || !current || !ini || !p.saveIni || busy() || p.editing) return
      saving.set(true)
      try {
        const directory = source === "brew" ? state.folder.value()?.path ?? "" : undefined
        const text = ini.toggle(row, directory)
        if (text === undefined) throw Error(t("phpExtensionCopy.invalidPath"))
        const next = await p.saveIni(text, current.revision)
        if (mounted) {
          generation++
          file.set(next)
        }
        notify(ini.enabled(row) ? "phpExtensionCopy.disabled" : "phpExtensionCopy.enabled",
          undefined, false, { name: row.name })
        void state.names.load(true)
      } catch (error) {
        if (mounted) void reload()
        throw error
      } finally {
        saving.set(false)
      }
      return
    }
    if (kind === "delete") {
      const folder = state.folder.value()
      if (!row.status || !folder || busy()) return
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
      if (busy()) return
      const name = row.libName
      if (kind === "install") {
        if (row.status) return
        const install = packageCommand(source, { name, version: "", installationKnown: true, installed: [], active: null },
          { path: data.managerPath, elevated: data.elevated })
        if (!install) return
        const command = source === "brew"
          ? shellArgument(data.managerPath) + " trust shivammathur/extensions && " + install
          : install
        if (!await confirm(source === "port" ? "MacPorts" : "Homebrew", t("managerCatalog.confirm", { command }))) return
        if (mounted && !busy() && !state.packageBusy() && catalog.value() === data)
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
          disabled={catalog.busy() || busy()} onPress={tap} />
      </View>
    </If>
    <If when={!terminal() && !catalog.error()}>
      <ExtensionTable source={source} rows={state.rows()} busy={state.packageBusy()} blocked={busy() || saving()}
        enabled={row => settings()?.enabled(row)}
        canRemove={!busy() && !saving()} upgrade={row => state.updates?.get(row.libName)} action={(kind, row) => void action(kind, row).catch(fail)} />
    </If>
  </View>
}

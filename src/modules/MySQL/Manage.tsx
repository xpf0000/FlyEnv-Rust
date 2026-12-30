import { cleanup, colorScheme, effect, Image, Scroll, signal, Text, untracked, View, windowSize } from "nsh"
import { Button, Popover, Sheet } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import arrow from "../../../assets/icons/element-plus/ArrowDown.svg"
import { Action, button, Glyph, IconButton } from "../../components/UI"
import { MessageLayer } from "../../components/UI/MessageLayer"
import { RowButton } from "../../components/ServiceManager/RowButton"
import emptyLight from "../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../assets/icons/mkcert-empty-dark.svg"
import { notify } from "../../core/Notification"
import { t } from "../../lang"
import { ManageEditor } from "./ManageEditor"
import { ManageTable } from "./ManageTable"
import type { Client, Editor, Owner, Row, ServiceList } from "./Management"
import type { Operations } from "./Wire"
import { tr } from "./lang"

// The controller outlives the sheet. Reopening it must show the same in-flight control.
const serviceTargets = new WeakMap<ServiceList, ReturnType<typeof serviceControls>>()
function serviceControls(list: ServiceList) {
  const target = signal("")
  return {
    target,
    async run(action: "start" | "stop" | "restart", bin: string) {
      if (list.serviceBusy() || target()) return
      target.set(bin)
      try { await list.serviceAction(action, bin, action === "stop") }
      finally { target.set("") }
    },
  }
}

export default function Manage(p: {
  family?: "mysql" | "mariadb"
  item: Installation
  list: ServiceList
  close(): void
  phpMyAdmin(): void
  onBusy(value: boolean): void
  client?: Client
}) {
  const engine = p.family === "mariadb" ? "MariaDB" : "MySQL"
  const client = p.client ?? new ModuleClient<Installation, Operations>(p.family ?? "mysql")
  const { bin, version, installDir } = p.item
  const settings = signal(false)
  const rows = signal<Row[]>([]), selected = signal<string[]>([]), directory = signal("")
  const error = signal(""), report = signal(""), busy = signal(false), loading = signal(false)
  const retrying = signal(false)
  const editor = signal<Editor[]>([]), revision = signal(0)
  const service = p.list.service
  const running = () => service()?.bin === bin && service()?.state === "running"
  const owner = (): Owner => ({ bin, generation: service()?.generation ?? -1 })
  const controls = serviceTargets.get(p.list) ?? serviceControls(p.list)
  serviceTargets.set(p.list, controls)
  const transitioning = () => controls.target() === bin || (service()?.bin === bin &&
    (service()?.state === "starting" || service()?.state === "stopping"))
  const locked = () => transitioning() || busy() || p.list.serviceBusy() || loading() || !service()
  const setBusy = (value: boolean) => { busy.set(value); p.onBusy(value) }
  const close = () => { if (!busy() && !editor().length) p.close() }
  const check = (before: Owner) => {
    if (!mounted || before.generation !== owner().generation) throw new Error(tr("changed"))
  }
  let mounted = true, request = 0, last = ""
  cleanup(() => { mounted = false; request++ })
  const reload = async () => {
    const turn = ++request
    rows.set([]); selected.set([]); directory.set(""); error.set(""); revision.update(n => n + 1)
    loading.set(running())
    if (!running()) return
    try {
      const result = await client.specific("listDatabases", owner())
      if (request !== turn) return
      rows.set(result.rows); directory.set(result.backupDir)
    } catch (cause) {
      if (request === turn) error.set(String(cause))
    } finally {
      if (request === turn) loading.set(false)
    }
  }
  effect(() => {
    if (busy()) return
    const key = String(owner().generation) + "/" + running()
    if (key === last) return
    last = key
    untracked(() => { void reload() })
  })
  const run = async (task: (before: Owner) => Promise<void>) => {
    if (locked()) return
    setBusy(true)
    try { await task(owner()) }
    catch (cause) { if (mounted) error.set(String(cause)) }
    finally { setBusy(false) }
  }
  const start = async () => {
    if (!running() && !await p.list.serviceAction("start", bin)) throw new Error(tr("stopped", { engine }))
    if (!running()) throw new Error(tr("changed"))
    const current = owner()
    // Bind retries to the generation we just started, never an unrelated restart.
    const form = editor()[0]
    if (form) form.owner = current
    return current
  }
  const edit = (mode: Editor["mode"], user = "root") => void run(async before => {
    let password = ""
    if (mode !== "add" && mode !== "dir") password = await client.specific("savedPassword", { ...before, user })
    if (mode !== "dir" && !password) password = await client.specific("generatePassword", {})
    check(before)
    editor.set([{ owner: before, mode, user, password }])
  })
  const backup = () => void run(async before => {
    const databases = [...selected()]
    const backupDir = directory() || await FlyEnv.chooseConfigDirectory("")
    if (!backupDir || !databases.length) return
    check(before)
    report.set(""); error.set("")
    const result = await client.specific("backupDatabases", { ...before, databases, backupDir })
    report.set(result.files.join("\n")); error.set(result.errors.join("\n"))
    if (result.files.length) {
      try { await client.specific("openBackupDir", { ...before, backupDir }) }
      catch (cause) { error.update(message => [message, String(cause)].filter(Boolean).join("\n")) }
    }
  })
  const title = version + " - " + installDir
  return <Sheet open side="right" accessibilityLabel={title} closeOnBackdropPress={!busy() && !editor().length}
    closeOnEscape={!busy() && !editor().length} onOpenChange={({ open }) => { if (!open) close() }}
    popupStyle={{ width: windowSize().width * .85 }} popupClass="bg-form-surface" backdropClass="bg-black/50">
    <View class="flex-1 min-h-0" testID="mysql-manage">
      <View class="h-[55px] flex-row items-center bg-form-nav pl-3 pr-5">
        <Button testID="mysql-close" accessibilityLabel={t("close")} disabled={busy()}
          class="flex-1 h-9 flex-row items-center gap-3 focus-visible:outline disabled:opacity-50" onPress={close}>
          <Glyph name="close" />
          <Text class="text-sm text-foreground flex-1" style={{ numberOfLines: 1, textOverflow: "ellipsis-middle" }}>{title}</Text>
        </Button>
      </View>
      <View class="flex-1 min-h-0 m-3 rounded border border-border bg-card">
        <View class="flex-row items-center gap-3 flex-wrap border-b border-border px-3 py-[18px]">
          <If when={transitioning()} else={<>
            <RowButton id="mysql-toggle" name={running() ? "stop2" : "play"} label={t(running() ? "stop" : "start")} disabled={locked()}
              onPress={() => void controls.run(running() ? "stop" : "start", bin)} />
            <If when={running()}>
              <RowButton id="mysql-restart" name="icon_refresh" label={t("restart")} disabled={locked()}
                onPress={() => void controls.run("restart", bin)} />
            </If>
          </>}>
            <RowButton id="mysql-transition" name="Loading" size={14} label={t("loading")} spinning disabled />
          </If>
          <Action id="mysql-add" label={tr("add")} disabled={locked()} onPress={() => edit("add")} />
          <Action id="mysql-root" label={tr("root")} disabled={locked()} onPress={() => edit("root")} />
          <Action id="mysql-admin" label="phpMyAdmin" disabled={busy()} onPress={p.phpMyAdmin} />
          <View class="flex-row ml-1">
            <Action id="mysql-backup" label={tr("backup")} disabled={locked() || !selected().length} onPress={backup} />
            <Popover placement="bottom" open={settings()} onOpenChange={({ open }) => settings.set(open)}
              popupClass="bg-popover rounded border border-border shadow-md p-1"
              trigger={<Button testID="mysql-dir" accessibilityLabel={tr("dir")} disabled={locked() || !selected().length}
                class={button + " size-8 border border-border bg-card"}>
                <Image src={arrow} class="size-3 tint-foreground" />
              </Button>}>
              <Button testID="mysql-dir-setting" class={button + " h-8 px-3"} onPress={() => { settings.set(false); edit("dir") }}>
                <Text class="text-sm text-foreground">{tr("dir")}</Text>
              </Button>
            </Popover>
          </View>
        </View>
        <If when={!!report()}>
          <Scroll class="max-h-24"><Text class="select-text text-sm text-success m-2">{report()}</Text></Scroll>
        </If>
        <If when={!!error() || retrying()}>
          <View class="flex-row items-center m-2">
            <Scroll class="flex-1 max-h-24"><Text class="select-text text-sm text-destructive">{error()}</Text></Scroll>
            <IconButton id="mysql-retry" name="icon_refresh" label={t("reload")}
              loading={retrying()} disabled={locked() || retrying()} onPress={() => {
                retrying.set(true)
                void reload().finally(() => retrying.set(false))
              }} />
          </View>
        </If>
        <If when={busy()}><Text class="text-center text-muted-foreground">{t("loading")}</Text></If>
        <If when={running()} else={
          <View class="items-center pt-10 gap-5">
            <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
            <Text class="text-sm text-muted-foreground">{tr("stopped", { engine })}</Text>
          </View>
        }>
          <ManageTable rows={rows()} version={revision()} selected={selected()} select={selected.set} locked={locked()} edit={edit}
            saveMark={(row, mark) => void run(async before => {
              await client.specific("saveMark", { ...before, database: row.database, user: row.user, mark })
              check(before)
              rows.update(items => items.map(item => item.database === row.database ? { ...item, mark } : item))
            })}
            password={(user, receive) => void run(async before => {
              const value = await client.specific("savedPassword", { ...before, user })
              check(before); receive(value)
            })} />
        </If>
      </View>
    </View>
    <Each of={editor()} key={item => item.mode}>
      {item => <ManageEditor family={p.family} client={client} version={version} editor={item()} directory={directory()}
        busy={busy()} setBusy={setBusy} start={start} checkOwner={() => check(item().owner)}
        close={() => editor.set([])} saved={async path => {
          editor.set([]); notify("mysqlManage.success")
          if (path !== undefined) { directory.set(path); return }
          await p.list.refreshStatus()
          if (mounted) last = ""
        }} />}
    </Each>
    <MessageLayer modal />
  </Sheet>
}

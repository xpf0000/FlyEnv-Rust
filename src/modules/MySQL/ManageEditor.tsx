import { FlyEnv } from "flyenv-native"
import { reduceMotion, signal, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import { Action, ChoiceField, confirm, Field, IconButton } from "../../components/UI"
import { t } from "../../lang"
import { collations, type Client, type Editor, type Owner } from "./Management"
import { tr } from "./lang"

export function ManageEditor(p: {
  client: Client
  editor: Editor
  family?: "mysql" | "mariadb"
  version: string
  directory: string
  busy: boolean
  setBusy(value: boolean): void
  checkOwner(): void
  start(): Promise<Owner>
  close(): void
  saved(directory?: string): Promise<void>
}) {
  const { user, mode } = p.editor
  const database = signal(""), account = signal(mode === "add" ? "" : user), password = signal(p.editor.password)
  const charset = signal("utf8mb4"), collation = signal("default"), directory = signal(p.directory)
  const error = signal("")
  const engine = p.family === "mariadb" ? "MariaDB" : "MySQL"
  const title = () => mode === "add" || mode === "dir" ? tr(mode) : tr("change", { user })
  const cancel = () => { if (!p.busy) p.close() }
  const run = async (task: () => Promise<void>) => {
    if (p.busy) return
    p.setBusy(true)
    error.set("")
    try { p.checkOwner(); await task() }
    catch (cause) { error.set(cause instanceof Error ? cause.message : String(cause)) }
    finally { p.setBusy(false) }
  }
  const submit = (reset = false) => void run(async () => {
    const client = p.client
    if (mode === "add") {
      if (!/^[a-zA-Z][a-zA-Z0-9_]{2,63}$/.test(database())) throw new Error(tr("dbInvalid"))
      if (!/^[a-zA-Z][a-zA-Z0-9_]{2,31}$/.test(account())) throw new Error(tr("userInvalid"))
      if (password().length < 3 || /['"，。？！；：“”‘’（）【】《》￥&\u4e00-\u9fa5]/.test(password()))
        throw new Error(tr("invalid"))
      const args = { database: database(), user: account(), password: password(), charset: charset(),
        collation: collation() === "default" ? "" : collation() }
      await client.specific("addDatabase", { ...await p.start(), ...args })
    } else if (mode === "dir") {
      await client.specific("saveBackupDir", { ...p.editor.owner, backupDir: directory() })
    } else {
      if (!password()) throw new Error(tr("password"))
      if (reset && !await confirm(tr("reset"), tr("resetConfirm", { user, engine }))) return
      p.checkOwner()
      const target = reset ? await p.start() : p.editor.owner
      await client.specific(reset ? "resetPassword" : "savePassword", { ...target, user, password: password() })
    }
    await p.saved(mode === "dir" ? directory() : undefined)
  })
  const label = "text-sm text-foreground"
  return <Dialog open testID="mysql-editor" accessibilityLabel={title()} animation={reduceMotion() ? "none" : "fade"}
    closeOnEscape={!p.busy} closeOnBackdropPress={!p.busy} onOpenChange={({ open }) => { if (!open) cancel() }}
    class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg gap-2" backdropClass="bg-black/50"
    style={{ width: Math.min(600, windowSize().width - 32), marginTop: Math.min(0.15 * windowSize().height, Math.max(8, windowSize().height - 530)) }}>
    <View class="flex-row items-center mb-2">
      <Text class="flex-1 text-lg text-foreground">{title()}</Text>
      <IconButton name="close" label={t("close")} disabled={p.busy} onPress={cancel} />
    </View>
    <If when={mode === "add"}>
      <Text class={label}>{tr("name")}</Text>
      <View class="flex-row"><Field id="mysql-database" disabled={p.busy} placeholder={tr("dbPlaceholder")} autoFocus
        value={database()} onChange={value => { database.set(value); account.set(value) }} /></View>
      <Text class={label}>{tr("charset")}</Text>
      <ChoiceField id="mysql-charset" fill dropdown disabled={p.busy} value={charset()} label={tr("charset")}
        items={["utf8", "utf8mb4", "gbk", "big5"].map(value => ({ value, title: value }))}
        onChange={value => { charset.set(value); collation.set("default") }} />
      <Text class={label}>{tr("collation")}</Text>
      <ChoiceField id="mysql-collation" fill dropdown disabled={p.busy} value={collation()} label={tr("collation")}
        items={[{ value: "default", title: tr("default") }, ...collations(p.version, charset(), p.family).map(value => ({ value, title: value }))]}
        onChange={collation.set} />
      <Text class={label}>{tr("user")}</Text>
      <View class="flex-row"><Field id="mysql-user" disabled={p.busy} placeholder={tr("userPlaceholder")}
        value={account()} onChange={account.set} /></View>
      <Text class={label}>{tr("password")}</Text>
    </If>
    <View class="flex-row items-center">
      <If when={mode === "dir"} else={<>
        <Field id="mysql-password" placeholder={tr("password")} disabled={p.busy} value={password()} onChange={password.set} />
        <IconButton id="mysql-generate" name="icon_refresh" label={tr("generate")} disabled={p.busy}
          onPress={() => void run(async () => { password.set(await p.client.specific("generatePassword", {})) })} />
      </>}>
        <Field id="mysql-directory" placeholder={tr("dir")} disabled={p.busy} value={directory()} onChange={directory.set} />
        <IconButton id="mysql-browse" name="folder" label={tr("dir")} disabled={p.busy}
          onPress={() => void run(async () => { const dir = await FlyEnv.chooseConfigDirectory(directory()); if (dir) directory.set(dir) })} />
      </If>
    </View>
    <If when={mode === "root" || mode === "save" || mode === "reset"}>
      <Text class="text-xs text-muted-foreground">{tr("hint", { engine })}</Text>
    </If>
    <If when={!!error()}><Text testID="mysql-form-error" class="text-sm text-destructive">{error()}</Text></If>
    <View class="mt-3 flex-row gap-3 justify-end">
      <Action id="mysql-cancel" label={t("cancel")} disabled={p.busy} onPress={cancel} />
      <If when={mode === "root" || mode === "reset"}>
        <Action id="mysql-reset" label={tr("reset")} tone="warning" disabled={p.busy} onPress={() => submit(true)} />
      </If>
      <If when={mode !== "reset"}>
        <Action id={mode === "add" || mode === "dir" ? "mysql-submit" : "mysql-save"} primary
          label={mode === "add" || mode === "dir" ? t("confirm") : tr("save")} disabled={p.busy} onPress={() => submit()} />
      </If>
    </View>
  </Dialog>
}

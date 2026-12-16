import { FlyEnv } from "flyenv-native"
import { cleanup, effect, Image, reduceMotion, signal, Text, untracked, View, windowSize } from "nsh"
import { Button, Dialog, Input } from "nsh/base"
import { button, font, Glyph, Tip } from "../UI"
import { icon } from "../UI/icons"
import { notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Outcome, User } from "./Service"

registerMessages("ftpForm", {
  edit: ["Edit", "编辑"],
  ok: ["OK", "确定"],
  generate: ["Generate password", "生成密码"],
  choose: ["Choose root directory", "选择根目录"],
  required: ["Required", "必填"],
  duplicate: ["Username already exists.", "用户名已存在。"],
  changed: ["This account has changed. Reopen the editor.", "账号已变更，请重新打开编辑窗口。"],
})

// FTP/Add.vue and FTPSRV/Add.vue use distinct literal placeholders in both locales.
const field = (invalid: boolean) => "h-[42px] min-w-0 flex-1 text-sm text-foreground " +
  "placeholder:text-muted-foreground dark:placeholder:text-form-line " +
  (invalid ? "border-b-2 border-form-error" : "border-b border-form-line hover:border-b-2 focus:border-b-2 focus:border-success")

export function FtpDialog(p: {
  pure: boolean
  users: User[]
  item?: User
  disabled: boolean
  save(item: User, editing: boolean): Promise<Outcome>
  password(): Promise<string>
  close(): void
}) {
  const original = p.item
  const user = signal(original?.user ?? "")
  const pass = signal(original?.pass ?? "")
  const dir = signal(original?.dir ?? "")
  const saving = signal(false)
  const generating = signal(false)
  const choosing = signal(false)
  const touched = signal(false)
  const submitted = signal(false)
  const composing = signal(false)
  const title = () => t(original ? "ftpForm.edit" : "add")
  const locked = () => saving() || choosing()
  const disabled = () => p.disabled || locked() || generating()
  const userError = () => {
    if (!(touched() || submitted())) return ""
    if (!user().trim()) return t("ftpForm.required")
    return !original && p.users.some(row => row.user === user().trim()) ? t("ftpForm.duplicate") : ""
  }
  const passError = () => submitted() && !pass().trim()
  const missing = signal(false)
  const dirError = () => missing() || (submitted() && !dir())
  function changed(username = false) {
    submitted.set(false)
    touched.set(username)
    missing.set(false)
  }
  let active = true
  let passwordGeneration = 0
  function dispose() {
    active = false
    pass.set("")
  }
  cleanup(dispose)
  function dismiss() {
    if (!active || locked()) return
    dispose()
    p.close()
  }
  async function generate() {
    if (!active || disabled()) return
    generating.set(true)
    const turn = ++passwordGeneration
    try {
      const next = await p.password()
      if (active && passwordGeneration === turn) { changed(); pass.set(next) }
    } catch {
      if (active && passwordGeneration === turn) notify("operationFailed", undefined, true)
    } finally {
      if (active) generating.set(false)
    }
  }
  if (!original) effect(() => untracked(() => { void generate() }))
  async function choose() {
    if (!active || locked() || p.disabled) return
    choosing.set(true)
    try {
      const next = await FlyEnv.chooseProjectDirectory()
      if (active && next) { changed(); dir.set(next) }
    } catch {
      if (active) notify("operationFailed", undefined, true)
    } finally {
      if (active) choosing.set(false)
    }
  }
  async function submit() {
    if (!active || disabled() || composing()) return
    missing.set(false)
    submitted.set(true)
    if (userError() || passError() || dirError()) return
    if (original && !p.users.some(row => row.user === original.user &&
      row.pass === original.pass && row.dir === original.dir)) {
      notify("ftpForm.changed", undefined, true)
      return
    }
    saving.set(true)
    try {
      const saved = await p.save({ user: original?.user ?? user().trim(), pass: pass().trim(), dir: dir() }, !!original)
      if (active && saved === "directory") { missing.set(true); return }
      if (active && saved) {
        if (saved === true) notify("success")
        dispose()
        p.close()
      }
    } catch {
      if (active) notify("operationFailed", undefined, true)
    } finally {
      if (active) saving.set(false)
    }
  }
  const accessory = button + " ml-[30px] size-[18px] shrink-0"
  return <Dialog testID="ftp-dialog" accessibilityLabel={title()} animation={reduceMotion() ? "none" : "fade"}
    closeOnEscape={!locked()} closeOnBackdropPress={!locked()}
    onOpenChange={({ open }) => { if (!open) dismiss() }}
    class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg" backdropClass="bg-black/50"
    style={{ width: 600, marginTop: windowSize().height * 0.15 }}>
    <View class="h-[40.5px] flex-row justify-between">
      <Text class="flex-1 text-lg text-foreground">{title()}</Text>
      <Button testID="ftp-close" accessibilityLabel={t("close")} class={button + " -mr-1 -mt-2 size-7"}
        disabled={locked()} onPress={dismiss}><Image src={icon("close")} class="size-3 tint-disabled" /></Button>
    </View>
    <View class="mx-[10px] mt-[5px] mb-[21px] rounded-lg bg-form-panel p-5">
      <View class="flex-row items-end mt-3 mb-5">
        <Input testID="ftp-user" accessibilityLabel={t("ftp.username")} placeholder={p.pure ? "Username" : "username"}
          readonly={!!original || locked()} value={user()} autoCapitalize="none" autoCorrect={false}
          class={field(!!userError())} accessibilityDescription={userError() || undefined}
          onCompositionChange={e => composing.set(e.composing)} onBlur={() => composing.set(false)}
          onChange={({ value }) => { changed(true); user.set(value) }} />
      </View>
      <View class="flex-row items-end my-5">
        <Input testID="ftp-pass" accessibilityLabel={t("ftp.password")} placeholder={p.pure ? "Password" : "password"}
          readonly={locked()} value={pass()} autoCapitalize="none" autoCorrect={false}
          class={field(passError())} accessibilityDescription={passError() ? t("ftpForm.required") : undefined}
          onCompositionChange={e => composing.set(e.composing)} onBlur={() => composing.set(false)}
          onChange={({ value }) => { passwordGeneration++; changed(); pass.set(value) }} />
        <Button testID="ftp-generate" accessibilityLabel={t("ftpForm.generate")} tooltip={<Tip text={t("ftpForm.generate")} />}
          class={accessory} disabled={disabled()} onPress={() => void generate()}>
          <Glyph name="icon_refresh" success />
        </Button>
      </View>
      <View class="flex-row items-end my-5">
        <Input testID="ftp-dir" accessibilityLabel={t("ftp.root")} value={dir()} readonly
          placeholder={p.pure ? "Document Root Directory" : "root path"} class={field(dirError())}
          accessibilityDescription={dirError() ? t("ftpForm.required") : undefined} />
        <Button testID="ftp-choose" accessibilityLabel={t("ftpForm.choose")} tooltip={<Tip text={t("ftpForm.choose")} />}
          class={accessory} disabled={locked() || p.disabled} onPress={() => void choose()}>
          <Glyph name="folder" success />
        </Button>
      </View>
    </View>
    <View class="flex-row justify-end gap-3">
      <Button testID="ftp-cancel" class={button + " h-8 border border-form-border bg-onboarding-card px-[15px]"} disabled={locked()} onPress={dismiss}>
        <Text class={font + " font-medium"}>{t("cancel")}</Text>
      </Button>
      <Button testID="ftp-confirm" class={button + " h-8 min-w-[52px] flex-row gap-1 px-4 bg-primary hover:bg-primary-hover"}
        disabled={disabled() || composing()} busy={saving()} onPress={() => void submit()}>
        <If when={saving()}>
          <Image src={icon("icon_refresh")} class={"size-3 tint-primary-foreground" + (reduceMotion() ? "" : " animate-spin")} />
        </If>
        <Text class="text-sm font-medium text-primary-foreground">{t("ftpForm.ok")}</Text>
      </Button>
    </View>
  </Dialog>
}

import { cleanup, Image, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Dialog, Input, Radio, RadioGroup } from "nsh/base"
import { button, ChoiceField } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { t } from "../../lang"
import Show from "../../../assets/icons/element-plus/View.svg"
import Hide from "../../../assets/icons/element-plus/Hide.svg"
import { userText as label } from "./UserLang"
import type { Editor, UserModel } from "./UserState"

export function UserButton(p: {
  id: string; text: string; size?: "small"; tone?: "primary" | "danger"
  disabled?: boolean; loading?: boolean; press(): void
}) {
  const small = () => p.size === "small"
  return <Button testID={"n8n-users-" + p.id} accessibilityLabel={p.text} onPress={p.press}
    disabled={p.disabled || p.loading} accessibilityState={{ busy: !!p.loading }}
    class={button + " flex-row border shrink-0 " + (small() ? "h-6 px-[11px] " : "h-8 px-[15px] ") +
      (p.tone === "primary" ? "bg-primary border-primary hover:bg-primary-hover"
       : p.tone === "danger" ? "bg-error-label border-error-label hover:opacity-80" : "border-form-border")}>
    <If when={p.loading}>
      <Image src={icon("Loading")} class={"mr-1 size-3.5 " + (p.tone ? "tint-primary-foreground" : "tint-foreground") +
        (reduceMotion() ? "" : " animate-spin")} />
    </If>
    <Text class={(small() ? "text-xs " : "text-sm ") + (p.tone ? "text-primary-foreground" : "text-dialog-foreground")}>
      {p.text}
    </Text>
  </Button>
}

function Popup(p: {
  model: UserModel; mode: string; title: string; width: number; children: JSX.Element
  disabled: boolean; confirm(): void
}) {
  const model = p.model
  const danger = p.mode === "delete"
  return <Dialog testID={"n8n-users-dialog-" + p.mode} accessibilityLabel={p.title} role={danger ? "alertdialog" : "dialog"}
    animation={reduceMotion() ? "none" : "fade"} closeOnEscape={!model.writing()} closeOnBackdropPress={!model.writing()}
    onOpenChange={e => { if (!e.open) model.dismiss() }} backdropClass="bg-black/50"
    class="mx-auto mb-auto rounded bg-onboarding-card p-4 shadow-lg"
    style={{ width: p.width, marginTop: windowSize().height * 0.15 }}>
    <View class="h-[41.5px] flex-row justify-between">
      <Text class="flex-1 text-lg text-foreground">{p.title}</Text>
      <Button testID="n8n-users-close" accessibilityLabel={t("close")} class={button + " -mr-1 -mt-2 size-7"}
        disabled={model.writing()} onPress={model.dismiss}><Image src={icon("close")} class="size-3 tint-disabled" /></Button>
    </View>
    {p.children}
    <If when={!!model.error()}>
      <Text testID="n8n-users-error" class="text-sm text-error-label">{label(model.error())}</Text>
    </If>
    <View class="mt-4 flex-row justify-end gap-3">
      <UserButton id="cancel" text={label("cancel")} disabled={model.writing()} press={model.dismiss} />
      <UserButton id="confirm" tone={danger ? "danger" : "primary"} text={label(danger ? "delete" : "confirm")}
        disabled={p.disabled} loading={model.writing()} press={p.confirm} />
    </View>
  </Dialog>
}

export function ScanResults(p: { model: UserModel }) {
  const model = p.model
  const selected = signal(model.choices()[0] ?? "")
  return <Popup model={model} mode="scan" title={label("usersDataDirScanTitle")} width={520}
    disabled={!selected()} confirm={() => void model.pick("apply", selected())}>
    <Text class="text-sm text-muted-foreground leading-5 mb-3">{label("usersDataDirScanTip")}</Text>
    <Scroll class="max-h-[300px]">
      <RadioGroup axis="vertical" class="items-center gap-2" accessibilityLabel={label("usersDataDirScanTitle")}>
        <Each of={model.choices()} key={item => item}>{item =>
          <Radio testID={"n8n-users-scan-" + encodeURIComponent(item())} accessibilityLabel={item()}
            class="group flex-row items-center gap-2 min-h-8 max-w-full focus-visible:outline"
            checked={item() === selected()} onChange={() => selected.set(item())}>
            <View class="size-3.5 shrink-0 items-center justify-center rounded-full border border-form-border group-checked:border-primary group-checked:bg-primary">
              <View class="size-1 rounded-full group-checked:bg-primary-foreground" />
            </View>
            <Text class="shrink min-w-0 text-sm text-dialog-foreground group-checked:text-primary">{item()}</Text>
          </Radio>
        }</Each>
      </RadioGroup>
    </Scroll>
  </Popup>
}

const dialog = {
  create: { title: "usersAddUser", width: 480, label: 120 },
  name: { title: "changeName", width: 440, label: 110 },
  role: { title: "changeRole", width: 400, label: 80 },
  password: { title: "resetPassword", width: 440, label: 130 },
  ownerPassword: { title: "changeOwnerPassword", width: 480, label: 130 },
  delete: { title: "usersActions", width: 440, label: 0 },
}
const captions = {
  email: "usersEmail", firstName: "usersFirstName", lastName: "usersLastName",
  roleSlug: "usersRole", password: "usersNewPassword",
}

// Every editor is mounted with a single captured UserSnapshot revision. The
// selection and sensitive drafts are discarded together with the form.
export function UserEditor(p: { model: UserModel; form: Editor }) {
  const model = p.model
  const form = p.form
  const mode = form.mode
  const layout = dialog[mode]
  const fields = {
    email: signal(""),
    firstName: signal(mode === "name" ? form.user?.firstName ?? "" : ""),
    lastName: signal(mode === "name" ? form.user?.lastName ?? "" : ""),
    roleSlug: signal(mode === "role" ? form.user?.roleSlug ?? "global:member" : mode === "create" ? "global:member" : ""),
    password: signal(""),
  }
  const reveal = signal(false)
  const composing = signal(false)
  cleanup(() => { fields.password.set(""); reveal.set(false) })

  function confirm() {
    if (composing()) return
    void model.submit(form, {
      email: fields.email(), firstName: fields.firstName(), lastName: fields.lastName(),
      roleSlug: fields.roleSlug(), password: fields.password(),
    })
  }
  function field(key: keyof typeof fields) {
    const value = fields[key]
    const id = "n8n-users-" + key
    const secret = key === "password"
    return <View class="flex-row items-center mb-[18px]">
      <View class="shrink-0 items-end pr-3" style={{ width: layout.label }}>
        <Text class="text-sm text-dialog-foreground">{label(captions[key])}</Text>
      </View>
      <View class="flex-1 min-w-0">
        {key === "roleSlug"
          ? <ChoiceField id={id} dropdown fill label={label(captions[key])} value={value()}
              items={[{ value: "global:member", title: label("usersRoleMember") }, { value: "global:admin", title: label("usersRoleAdmin") }]}
              onChange={value.set} disabled={model.writing()} />
          : <View class="h-8 flex-row items-center border rounded border-form-border hover:border-disabled focus-within:border-primary px-[10px]">
              <Input testID={id} accessibilityLabel={label(captions[key])} value={value()} onChange={e => value.set(e.value)}
                keyboardType={key === "email" ? "email-address" : "default"} autoCapitalize="none" autoCorrect={false}
                class="h-[30px] min-w-0 flex-1 text-sm text-dialog-foreground" masked={secret && !reveal()} readonly={model.writing()}
                onCompositionChange={e => composing.set(e.composing)} onBlur={() => composing.set(false)} />
              <If when={secret && !!value()}>
                <Button testID="n8n-users-reveal" class={button + " ml-2 size-5"} disabled={model.writing()}
                  accessibilityLabel={label(reveal() ? "hide" : "show")} onPress={() => reveal.set(!reveal())}>
                  <Image src={reveal() ? Show : Hide} class="size-3.5 tint-muted-foreground" />
                </Button>
              </If>
            </View>}
      </View>
    </View>
  }

  return <Popup model={model} mode={mode} title={label(layout.title)} width={layout.width}
    disabled={composing()} confirm={confirm}>
    <If when={mode === "delete"}>
      <Text class="text-sm leading-5 text-dialog-foreground mb-3">{label("usersDeleteConfirm", { email: form.user?.email ?? "" })}</Text>
    </If>
    <If when={mode === "create"}>{field("email")}</If>
    <If when={mode === "create" || mode === "name"}>
      {field("firstName")}{field("lastName")}
    </If>
    <If when={mode === "create" || mode === "role"}>{field("roleSlug")}</If>
    <If when={mode === "create" || mode === "password" || mode === "ownerPassword"}>{field("password")}</If>
  </Popup>
}

import { Clipboard, Image, reduceMotion, Text, View, windowSize, type JSX } from "nsh"
import { Button, Dialog } from "nsh/base"
import { button } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import { fail, notify } from "../../../core/Notification"
import { registerMessages, t } from "../../../lang"
import { label } from "../lang"
import type { ResourceModel } from "./Model"

registerMessages("podmanResource", {
  select: ["Select", "请选择"],
  changed: ["The Podman connection changed. Refresh and try again.", "Podman 连接已改变，请刷新后重试。"],
  quotes: ["Close the quotes in the command or arguments.", "请补全命令或参数中的引号。"],
  network: ["Select bridge mode to use a named network.", "使用自定义网络名时请选择 bridge 模式。"],
})

export function guard(model: ResourceModel) {
  const identity = model.identity()
  return () => {
    if (identity === model.identity()) return true
    notify("podmanResource.changed", undefined, true)
    return false
  }
}

export function copy(text: string) {
  void Clipboard.writeText(text)
    .then((result) => {
      const failed = result === "failed"
      notify(failed ? "clipboardError" : "podman.base.copySuccess", undefined, failed)
    })
    .catch(fail)
}

export const field =
  "h-8 min-w-0 rounded border border-input bg-dialog px-[10px] text-sm text-dialog-foreground placeholder:text-disabled hover:border-disabled focus:border-primary"
export const link = "group items-center justify-center focus-visible:outline active:opacity-70 disabled:opacity-50"
export function Spinner() {
  return (
    <Image src={icon("Loading")} class={"size-3.5 tint-foreground" + (reduceMotion() ? "" : " animate-spin")} />
  )
}
export function Action(p: {
  id: string
  text: string
  press(): void
  primary?: boolean
  small?: boolean
  loading?: boolean
  disabled?: boolean
}) {
  return (
    <Button
      testID={p.id}
      accessibilityLabel={p.text}
      disabled={p.disabled}
      onPress={p.press}
      class={
        button +
        " shrink-0 flex-row border gap-1 " +
        (p.small ? "h-6 px-[11px] " : "h-8 px-[15px] ") +
        (p.primary ? "bg-primary border-primary hover:bg-primary-hover" : "border-form-border")
      }
    >
      <Text
        class={
          (p.small ? "text-xs " : "text-sm ") + (p.primary ? "text-primary-foreground" : "text-dialog-foreground")
        }
      >
        {p.text}
      </Text>
      <If when={p.loading}>
        <Spinner />
      </If>
    </Button>
  )
}
export function Field(p: { title: string; required?: boolean; extra?: JSX.Element; children: JSX.Element }) {
  return (
    <View class="mb-[18px] shrink-0">
      <View class="h-[22px] mb-2 flex-row items-center gap-1">
        <If when={p.required}>
          <Text class="text-sm text-error-label">*</Text>
        </If>
        <Text class="text-sm text-dialog-foreground">{p.title}</Text>
        {p.extra}
      </View>
      {p.children}
    </View>
  )
}

export function Modal(p: {
  id: string
  title: string
  close(): void
  confirm?(): void
  children: JSX.Element
  large?: boolean
  prompt?: boolean
  busy?: boolean
  preview?: boolean
}) {
  return (
    <Dialog
      testID={p.id + "-dialog"}
      accessibilityLabel={p.title || label("podman.ImageName")}
      animation={reduceMotion() ? "none" : "fade"}
      closeOnEscape={!p.busy}
      closeOnBackdropPress={!p.busy}
      onOpenChange={(e) => {
        if (!e.open && !p.busy) p.close()
      }}
      backdropClass="bg-black/50"
      class={(p.prompt ? "m-auto " : "mx-auto mb-auto ") + "rounded bg-onboarding-card p-4 shadow-lg"}
      style={{
        width: p.prompt ? 420 : 600,
        marginTop: p.prompt ? undefined : windowSize().height * 0.15,
        height: p.large ? windowSize().height * 0.75 : undefined,
      }}
    >
      <View class={(p.prompt ? "h-7" : "h-[41.5px]") + " shrink-0 flex-row justify-between"}>
        <Text class="flex-1 text-lg text-foreground" style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>
          {p.title}
        </Text>
        <Button
          testID={p.id + "-close"}
          accessibilityLabel={t("close")}
          class={button + " -mr-1 -mt-2 size-7"}
          disabled={p.busy}
          onPress={p.close}
        >
          <Image src={icon("close")} class="size-3 tint-disabled" />
        </Button>
      </View>
      {p.children}
      <View class="mt-4 shrink-0 flex-row justify-end gap-3">
        <Action
          id={p.id + "-cancel"}
          text={label(p.preview || !p.confirm ? "common.action.close" : "base.cancel")}
          disabled={p.busy}
          press={p.close}
        />
        <If when={!!p.confirm}>
          <Action
            primary
            id={p.id + "-confirm"}
            text={label(p.preview ? "common.action.copy" : "base.confirm")}
            disabled={p.busy}
            loading={p.busy}
            press={() => p.confirm?.()}
          />
        </If>
      </View>
    </Dialog>
  )
}

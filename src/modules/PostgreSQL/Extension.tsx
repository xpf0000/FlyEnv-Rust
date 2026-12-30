import Download from "../../../assets/icons/element-plus/Download.svg"
import { Image, signal, Text, View, windowSize } from "nsh"
import { Button, Sheet } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { createManagedTask } from "../../components/Terminal/ManagedTask"
import { Action, confirm, Glyph, IconButton, Tip } from "../../components/UI"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("pgvector", {
  extension: ["Extension", "扩展"],
  confirm: [
    "Build pgvector from github.com/pgvector/pgvector and install it for {bin}?",
    "从 github.com/pgvector/pgvector 构建 pgvector 并为 {bin} 安装？",
  ],
})

export function createExtension(client: ModuleClient<Installation, Operations>, current: () => boolean) {
  const task = createManagedTask("postgresql", current, () => "pgvector", "pgvector", "pgvector-terminal")
  const bin = signal("")
  const visible = signal(false)
  const installed = signal<boolean | undefined>(undefined)
  const checking = signal(false)
  const error = signal("")
  let generation = 0
  const refresh = async () => {
    const request = ++generation
    checking.set(true)
    error.set("")
    installed.set(undefined)
    try {
      const result = await client.specific("pgVectorStatus", { bin: bin() })
      if (current() && request === generation) installed.set(result)
    } catch (cause) {
      if (current() && request === generation) error.set(String(cause))
    } finally {
      if (current() && request === generation) checking.set(false)
    }
  }
  const install = async () => {
    if (installed() !== false || task.active()) return
    const row = bin(), request = generation
    if (!await confirm(t("install"), t("pgvector.confirm", { bin: row }))) return
    if (!current() || !visible() || request !== generation || row !== bin()) return
    task.start(size => client.specific("pgVectorInstall", {
      bin: row, ...size, confirmed: !size.resumeOnly,
    }), () => { void refresh() })
  }
  const close = () => visible.set(false)
  const title = () => t("pgvector.extension")
  return {
    action: (row: string) => ({
      id: "postgresql-extension", icon: "extend", label: title(),
      disabled: task.active() && bin() !== row,
      run: () => {
        if (task.active() && bin() !== row) return
        bin.set(row)
        visible.set(true)
        if (!task.active()) void refresh()
      },
    }),
    active: task.active,
    dispose: () => { ++generation; task.dispose() },
    page: () => <If when={visible()}>
      <Sheet open side="right" closeOnBackdropPress={false} accessibilityLabel={title()}
        popupStyle={{ width: Math.round(windowSize().width * .8) }}
        popupClass="bg-card" backdropClass="bg-overlay"
        onOpenChange={event => { if (!event.open) close() }}>
        <View testID="pgvector-drawer" class="flex-1 min-h-0">
          <View class="h-[55px] pl-3 pr-5 justify-center bg-form-nav">
            <Button testID="pgvector-close" class="flex-row items-center gap-3 h-8 self-start focus-visible:outline"
              accessibilityLabel={t("close")} onPress={close}>
              <Glyph name="delete" size={16} /><Text class="text-base text-foreground">{title()}</Text>
            </Button>
          </View>
          <View class="flex-1 min-h-0 border-t border-border bg-card">
            <View class="flex-row justify-end items-center h-[56px] border-b border-border px-3">
              <IconButton id="pgvector-refresh" name="icon_refresh" label={t("refresh")}
                loading={checking()} disabled={checking() || task.active()} onPress={() => void refresh()} />
            </View>
            <If when={!task.active()}>
              <View class="flex-row items-center h-[53px] border-b border-border px-3">
                <Text class="flex-1 pl-3 text-sm text-muted-foreground">{t("name")}</Text>
                <Text class="flex-1 text-center text-sm text-muted-foreground">{t("status")}</Text>
                <Text class="w-[126px] text-sm text-muted-foreground">{t("action")}</Text>
              </View>
              <View class="flex-row items-center h-[53px] border-b border-border px-3">
                <Text class="flex-1 pl-6 text-sm text-foreground">pgvector</Text>
                <View class="flex-1 items-center">
                  <If when={checking()}><Text class="text-sm text-muted-foreground">{t("loading")}</Text></If>
                  <If when={installed() === true}><Glyph name="Check" success /></If>
                </View>
                <View class="w-[126px] items-start">
                  <If when={installed() === false}>
                    <Button testID="pgvector-install" accessibilityLabel={t("install")}
                      tooltip={<Tip fileTool text={t("install")} />} class="size-8 items-center justify-center focus-visible:outline"
                      onPress={() => void install()}>
                      <Image src={Download} class="size-4 tint-primary" />
                    </Button>
                  </If>
                </View>
              </View>
              <If when={!!error()}><Text class="p-3 select-text text-sm text-destructive">{error()}</Text></If>
            </If>
            <If when={task.active()}>
              <View class="flex-1 min-h-0 p-5">{task.terminal()}</View>
              <View class="flex-row justify-end p-4 border-t border-border">
                <If when={task.finished()}><Action id="pgvector-confirm" label={t("confirm")} primary onPress={task.confirm} /></If>
                <If when={!task.finished()}><Action id="pgvector-cancel" label={t("cancel")} onPress={task.cancel} /></If>
              </View>
            </If>
          </View>
        </View>
      </Sheet>
    </If>,
  }
}

import { FlyEnv } from "flyenv-native"
import { cleanup, Scroll, signal, Text, View } from "nsh"
import { Button, Dialog, Input } from "nsh/base"
import sslIcon from "../../../assets/icons/sslmake.svg"
import { Action, button, Glyph, IconButton } from "../../components/UI"
import { fail, notice, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { ToolClient } from "./Client"
import { toolText as tr } from "./lang"

export function createSslTool(client: ToolClient) {
  const domains = signal("")
  const root = signal("")
  const save = signal("")
  const checked = signal(false)
  const running = signal(false)
  const result = signal("")
  const clear = () => result.set("")
  const generate = async () => {
    if (running() || result()) return
    const request = { domains: domains().trim(), root: root(), savePath: save() }
    checked.set(true)
    if (!request.domains || !request.savePath) return
    if (notice()?.key === "tools.sslFail") notice.set(null)
    running.set(true)
    try {
      result.set(await client.specific("sslMake", request))
    } catch {
      notify("tools.sslFail", undefined, true)
    } finally {
      running.set(false)
    }
  }

  function Header() {
    return <View class="min-w-0 flex-1 items-end">
      <Button testID="ssl-generate" accessibilityLabel={tr("sslGenerate")} disabled={running()}
        class={button + " h-8 bg-primary hover:bg-primary-hover px-4 disabled:opacity-60"} onPress={() => void generate()}>
        <Text class="text-sm text-primary-foreground">{tr("sslGenerate")}{running() ? "…" : ""}</Text>
      </Button>
    </View>
  }

  function Prompt() {
    const path = result()
    const name = path.split("/").pop()?.replace(/\.crt$/, "") ?? ""
    const reveal = () => {
      clear()
      void FlyEnv.revealSslRoot(path).catch(error => fail(error, "tools.revealFailed"))
    }
    return <Dialog testID="ssl-alert" role="dialog" accessibilityLabel={tr("sslPrompt")}
      closeOnBackdropPress={false} onOpenChange={({ open }) => { if (!open) clear() }}
      class="m-auto w-[420px] gap-3 rounded bg-form-surface p-4 shadow-lg" backdropClass="bg-black/50">
      <View class="flex-row items-center justify-between">
        <Text class="text-lg text-foreground">{tr("sslPrompt")}</Text>
        <IconButton id="ssl-close" name="close" label={t("close")} onPress={clear} />
      </View>
      <Text class="text-sm text-foreground">{t("tools.sslAlert", { name })}</Text>
      <View class="flex-row justify-end">
        <Action id="ssl-accept" primary label={tr("envOK")} onPress={reveal} />
      </View>
    </Dialog>
  }

  function PathField(p: { ca: boolean }) {
    const value = p.ca ? root : save
    const id = p.ca ? "ssl-root" : "ssl-save"
    const label = p.ca ? "Root CA certificate path, if not choose, will create new in SSL certificate save path" : "SSL certificate save path"
    let alive = true
    cleanup(() => { alive = false })
    const update = (text: string) => { value.set(text); checked.set(false) }
    const choose = async () => {
      try {
        const path = p.ca ? await FlyEnv.chooseCertificatePath(value(), "rootCA") : await FlyEnv.chooseProjectDirectory()
        if (alive && path) update(path)
      } catch (error) { fail(error) }
    }
    return <View class="h-8 flex-row">
      <Input testID={id} accessibilityLabel={label} value={value()} placeholder={label}
        autoCorrect={false} autoCapitalize="none" onChange={({ value }) => update(value)}
        class={"min-w-0 flex-1 rounded-l border bg-form-surface px-[10px] text-sm text-foreground " +
          (checked() && !p.ca && !value() ? "border-form-error" : "border-input focus:border-primary")} />
      <Button testID={id + "-choose"} accessibilityLabel={label} onPress={() => void choose()}
        class="w-[46px] items-center justify-center rounded-r border border-l-0 border-input bg-muted hover:opacity-80">
        <Glyph name="FolderOpened" size={14} />
      </Button>
    </View>
  }

  function Page() {
    cleanup(() => { domains.set(""); root.set(""); save.set(""); checked.set(false) })
    return <Scroll testID="ssl-scroll" class="min-h-0 flex-1">
      <View class="flex-col gap-7 pt-7">
        <Input testID="ssl-domains" accessibilityLabel="Domains" multiline value={domains()}
          autoCapitalize="none" autoCorrect={false} placeholder="Domains (Example: *.mydomain.tld), separated by line."
          class={"h-[136px] rounded border bg-form-surface px-[11px] py-[5px] leading-[21px] text-sm text-foreground " +
            (checked() && !domains().trim() ? "border-form-error" : "border-input focus:border-primary")}
          onChange={({ value }) => { domains.set(value); checked.set(false) }} />
        <PathField ca />
        <PathField ca={false} />
      </View>
    </Scroll>
  }

  return { id: "SSLMake", category: "development", icon: sslIcon, label: () => tr("toolSSL"),
    page: () => <Page />, Header, prompt: () => <If when={!!result()}><Prompt /></If>, running }
}

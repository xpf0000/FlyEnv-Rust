import { Scroll, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Input, Select } from "nsh/base"
import lockIcon from "../../../assets/icons/lock.svg"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Action, font, row } from "../../components/UI"
import { t } from "../../lang"
import { queryTool } from "./Client"
import type { CipherAlgorithm, Operations, TextCipherInput } from "./Wire"
import { toolText as tr } from "./lang"

const algorithms: { value: CipherAlgorithm; title: string }[] = [
  { value: "AES", title: "AES" },
  { value: "TripleDES", title: "TripleDES" },
  { value: "Rabbit", title: "Rabbit" },
  { value: "RC4", title: "RC4" },
]

function CipherSelect(p: {
  id: string
  value: CipherAlgorithm
  onChange: (value: CipherAlgorithm) => void
}) {
  return <Select testID={p.id} accessibilityLabel="Encryption algorithm:" value={p.value}
    items={algorithms} onChange={({ value }) => {
      const selected = algorithms.find(item => item.value === value)
      if (selected) p.onChange(selected.value)
    }}
    class="focus-visible:outline"
    popupClass="rounded border border-input bg-dialog py-1 shadow-md"
    itemClass="h-[34px] justify-center px-3 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
    trigger={<View class="h-8 flex-row items-center justify-between rounded border border-input bg-background px-2">
      <Text class="text-sm text-foreground">{algorithms.find(item => item.value === p.value)?.title}</Text>
      <View class="mb-1 size-[7px] rotate-45 border-b border-r border-muted-foreground" />
    </View>} />
}

function SecretInput(p: {
  id: string
  value: string
  onChange: (value: string) => void
}) {
  return <View class="h-8 min-w-0 flex-row items-center overflow-hidden rounded border border-input bg-background">
    <Input testID={p.id} accessibilityLabel="Your secret key:" value={p.value}
      class="h-full min-w-0 flex-1 border-0 bg-transparent px-2 text-sm text-foreground"
      autoCapitalize="none" autoCorrect={false} onChange={({ value }) => p.onChange(value)} />
    <Button testID={p.id + "-clear"} accessibilityLabel={tr("clearSecret")}
      disabled={!p.value} class="h-full w-8 shrink-0 items-center justify-center rounded-none hover:bg-accent"
      onPress={() => p.onChange("")}>
      <Text class="text-sm text-muted-foreground">×</Text>
    </Button>
  </View>
}

export function createEncryptDecryptTextTool(client: ModuleClient<Installation, Operations>) {
  const encryptText = signal("Lorem ipsum dolor sit amet")
  const encryptSecret = signal("my secret key")
  const encryptAlgorithm = signal<CipherAlgorithm>("AES")
  const encryptedText = signal("")
  const encryptInputHeight = signal(105)
  const encryptedOutputHeight = signal(73)
  const encryptRetry = signal(0)
  const encryptFailed = signal(false)

  const decryptText = signal("U2FsdGVkX1/EC3+6P5dbbkZ3e1kQ5o2yzuU0NHTjmrKnLBEwreV489Kr0DIB+uBs")
  const decryptSecret = signal("my secret key")
  const decryptAlgorithm = signal<CipherAlgorithm>("AES")
  const decryptedText = signal("")
  const decryptInputHeight = signal(105)
  const decryptedOutputHeight = signal(73)

  function Page() {
    queryTool(() => {
      const input: TextCipherInput = {
        algorithm: encryptAlgorithm(),
        text: encryptText(),
        secret: encryptSecret(),
      }
      encryptRetry()
      encryptedText.set("")
      encryptFailed.set(false)
      return () => client.specific("encryptText", input)
    }, (result, error) => {
      encryptedText.set(result?.text ?? "")
      encryptFailed.set(!!error)
    })

    queryTool(() => {
      const input: TextCipherInput = {
        algorithm: decryptAlgorithm(),
        text: decryptText(),
        secret: decryptSecret(),
      }
      decryptedText.set("")
      return () => client.specific("decryptText", input)
    }, result => decryptedText.set(result?.text ?? ""))

    const panel = (id: string, title: string, body: JSX.Element) =>
      <View testID={"encrypt-decrypt-text-" + id + "-card"} class="min-h-[409px] min-w-0 flex-1 shrink-0 overflow-hidden rounded border border-border bg-card">
        <View class="h-[57px] justify-center border-b border-border px-5">
          <Text class={font}>{title}</Text>
        </View>
        <View class="gap-[18px] p-5">{body}</View>
      </View>

    return <Scroll testID="encrypt-decrypt-text-scroll" class="min-h-0 flex-1">
      <View class={"min-w-0 gap-3 " + (windowSize().width >= 1280 ? "mx-auto w-full max-w-[674px] flex-row" : "flex-col")}>
        {panel("encrypt", "Encrypt", <>
          <View class="flex-row gap-3">
            <View class="min-w-0 flex-1 gap-2">
              <Text class={font + " leading-6"}>Your text:</Text>
              <Input testID="encrypt-decrypt-text-encrypt-input" accessibilityLabel="Your text:"
                value={encryptText()} placeholder="The string to cypher" multiline
                autoCapitalize="none" autoCorrect={false}
                class="min-w-0 w-full rounded border border-input bg-background p-2 text-sm text-foreground"
                style={{ height: encryptInputHeight() }}
                onChange={({ value }) => encryptText.set(value)}
                onContentSizeChange={({ size }) => encryptInputHeight.set(Math.max(105, size.height))} />
            </View>
            <View class="min-w-0 flex-1 flex-col gap-2">
              <View class="gap-2">
                <Text class={font + " leading-6"}>Your secret key:</Text>
                <SecretInput id="encrypt-decrypt-text-encrypt-secret" value={encryptSecret()}
                  onChange={value => encryptSecret.set(value)} />
              </View>
              <View class="gap-2">
                <Text class={font + " leading-6"}>Encryption algorithm:</Text>
                <CipherSelect id="encrypt-decrypt-text-encrypt-algorithm" value={encryptAlgorithm()}
                  onChange={value => encryptAlgorithm.set(value)} />
              </View>
            </View>
          </View>
          <View class="gap-2">
            <Text class={font + " leading-6"}>Your text encrypted:</Text>
            <Input testID="encrypt-decrypt-text-encrypt-output" accessibilityLabel="Your text encrypted:"
              value={encryptedText()} placeholder="Your string hash" multiline readonly
              class="w-full rounded border border-input bg-background px-[11px] py-[5px] text-sm leading-[21px] text-foreground"
              style={{ height: encryptedOutputHeight() }}
              onContentSizeChange={({ size }) => encryptedOutputHeight.set(Math.max(73, size.height + 10))} />
          </View>
          <If when={encryptFailed()}>
            <View class={row}>
              <Text class="min-w-0 flex-1 text-sm text-destructive">{tr("encryptFailed")}</Text>
              <Action id="encrypt-decrypt-text-encrypt-retry" label={t("retry")}
                onPress={() => encryptRetry.set(encryptRetry() + 1)} />
            </View>
          </If>
        </>)}
        {panel("decrypt", "Decrypt", <>
          <View class="flex-row gap-3">
            <View class="min-w-0 flex-1 gap-2">
              <Text class={font + " leading-6"}>Your encrypted text:</Text>
              <Input testID="encrypt-decrypt-text-decrypt-input" accessibilityLabel="Your encrypted text:"
                value={decryptText()} placeholder="The string to cypher" multiline
                autoCapitalize="none" autoCorrect={false}
                class="min-w-0 w-full rounded border border-input bg-background p-2 text-sm text-foreground"
                style={{ height: decryptInputHeight() }}
                onChange={({ value }) => decryptText.set(value)}
                onContentSizeChange={({ size }) => decryptInputHeight.set(Math.max(105, size.height))} />
            </View>
            <View class="min-w-0 flex-1 flex-col gap-2">
              <View class="gap-2">
                <Text class={font + " leading-6"}>Your secret key:</Text>
                <SecretInput id="encrypt-decrypt-text-decrypt-secret" value={decryptSecret()}
                  onChange={value => decryptSecret.set(value)} />
              </View>
              <View class="gap-2">
                <Text class={font + " leading-6"}>Encryption algorithm:</Text>
                <CipherSelect id="encrypt-decrypt-text-decrypt-algorithm" value={decryptAlgorithm()}
                  onChange={value => decryptAlgorithm.set(value)} />
              </View>
            </View>
          </View>
          <View class="gap-2">
            <Text class={font + " leading-6"}>Your decrypted text:</Text>
            <Input testID="encrypt-decrypt-text-decrypt-output" accessibilityLabel="Your decrypted text:"
              value={decryptedText()} placeholder="Your string hash" multiline readonly
              class="w-full rounded border border-input bg-background px-[11px] py-[5px] text-sm leading-[21px] text-foreground"
              style={{ height: decryptedOutputHeight() }}
              onContentSizeChange={({ size }) => decryptedOutputHeight.set(Math.max(73, size.height + 10))} />
          </View>
        </>)}
      </View>
    </Scroll>
  }

  return { id: "EncryptDecryptText", category: "crypto", icon: lockIcon,
    label: () => tr("encryptionTitle"), page: () => <Page /> }
}

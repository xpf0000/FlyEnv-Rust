import { Image, Scroll, signal, Text, View } from "nsh"
import { Button, Input, Select } from "nsh/base"
import DocumentCopy from "../../../assets/icons/element-plus/DocumentCopy.svg"
import hashIcon from "../../../assets/icons/tools/hash-text.svg"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { button, font, row } from "../../components/UI"
import { t } from "../../lang"
import type { Operations } from "./Wire"
import { copyValue, queryTool } from "./Client"
import type { HashDigest } from "./Wire"
import { toolText as tr } from "./lang"

const algorithms = ["MD5", "SHA1", "SHA256", "SHA224", "SHA512", "SHA384", "SHA3", "RIPEMD160"]
const encodings = [
  { value: "Bin", title: "Binary (base 2)" },
  { value: "Hex", title: "Hexadecimal (base 16)" },
  { value: "Base64", title: "Base64 (base 64)" },
  { value: "Base64url", title: "Base64url (base 64 with url safe chars)" },
]

export function createHashTextTool(client: ModuleClient<Installation, Operations>) {
  const text = signal("")
  const encoding = signal("Hex")
  const inputHeight = signal(96)
  const digests = signal<HashDigest[]>([])
  const failed = signal(false)
  const retry = signal(0)

  function Page() {
    queryTool(() => {
      const value = text()
      retry()
      digests.set([])
      failed.set(false)
      return () => client.specific("hashText", { text: value })
    }, (result, error) => {
      digests.set(result ?? [])
      failed.set(!!error || !result)
    })

    const value = (algorithm: string) => {
      const digest = digests().find(item => item.algorithm === algorithm)
      if (!digest) return ""
      const field = encoding() === "Bin" ? "binary" : encoding().toLowerCase()
      return digest[field as "binary" | "hex" | "base64" | "base64url"]
    }

    return <Scroll testID="hash-text-scroll" class="min-h-0 flex-1">
      <View class="min-w-0 rounded border border-border bg-card p-5">
        <View class="mb-4 gap-3">
          <View class="gap-1">
            <Text class={font}>Your text to hash:</Text>
            <Input testID="hash-text-input" accessibilityLabel="Your text to hash:"
              placeholder="Your string to hash..." multiline autoFocus value={text()}
              class="min-w-0 w-full rounded border border-input bg-background p-2 text-sm text-foreground"
              style={{ height: inputHeight() }} onChange={({ value }) => text.set(value)}
              onContentSizeChange={({ size }) => inputHeight.set(Math.max(96, size.height))} />
          </View>
          <View class="gap-1">
            <Text class={font}>Digest encoding</Text>
            <Select testID="hash-text-encoding" accessibilityLabel="Digest encoding" value={encoding()}
              items={encodings} onChange={({ value }) => { if (value) encoding.set(value) }}
              class="focus-visible:outline"
              popupClass="rounded border border-input bg-dialog py-1 shadow-md"
              itemClass="h-[34px] justify-center px-3 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
              trigger={<View class="h-8 flex-row items-center justify-between rounded border border-input bg-background px-2">
                <Text class="text-sm text-foreground">{encodings.find(item => item.value === encoding())?.title}</Text>
                <View class="size-[7px] rotate-45 mb-1 border-b border-r border-muted-foreground" />
              </View>} />
          </View>
        </View>
        <If when={failed()}>
          <View class={row}>
            <Text class="min-w-0 flex-1 text-sm text-destructive">{tr("hashFailed")}</Text>
            <Button testID="hash-text-retry" class={button + " h-8 shrink-0 px-3"} onPress={() => retry.set(retry() + 1)}>
              <Text class="text-sm text-foreground">{t("retry")}</Text>
            </Button>
          </View>
        </If>
        <Each of={algorithms} key={algorithm => algorithm}>
          {algorithm => <View class="my-[5px] min-w-0">
            <View class="h-8 min-w-0 flex-row items-center overflow-hidden rounded border border-input bg-background">
              <View class="h-full w-[104px] shrink-0 flex-row items-center border-r border-input px-5">
                <Text class="text-sm text-foreground">{algorithm()}</Text>
              </View>
              <Input testID={"hash-text-result-" + algorithm().toLowerCase()} accessibilityLabel={algorithm() + " digest"}
                readonly value={value(algorithm())}
                class="h-full min-w-0 flex-1 border-0 bg-transparent px-2 text-sm text-foreground" />
              <Button testID={"hash-text-copy-" + algorithm().toLowerCase()} accessibilityLabel={tr("copyHash") + " " + algorithm()}
                disabled={failed() || !digests().some(item => item.algorithm === algorithm())}
                class={button + " h-full w-8 shrink-0 rounded-none"} onPress={() => copyValue(value(algorithm()), "success")}>
                <Image src={DocumentCopy} class="size-4 tint-foreground" />
              </Button>
            </View>
          </View>}
        </Each>
      </View>
    </Scroll>
  }

  return { id: "HashText", icon: hashIcon, category: "crypto", label: () => tr("hashText"), page: () => <Page /> }
}

import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { applyAppearance } from "../../src/theme"
import { locale } from "../../src/lang"
import { createEncryptDecryptTextTool } from "../../src/modules/Tools/EncryptDecryptText"
import type { Operations } from "../../src/modules/Tools/Wire"

const encryptCalls = signal(0)

const client = {
  async specific(name: string, args: Operations["encryptText"]["args"]) {
    if (name === "encryptText") {
      encryptCalls.set(encryptCalls() + 1)
      if (args.text === "failure") throw new Error("encryption failed")
      if (args.text === "abc" && args.secret === "key" && args.algorithm === "AES") {
        return { text: "U2FsdGVkX18AAQIDBAUGB5M=" }
      }
      return { text: "encrypted-" + args.algorithm }
    }
    if (name === "decryptText") {
      if (args.text === "U2FsdGVkX18AAQIDBAUGB5M=" && args.secret === "key" && args.algorithm === "AES") {
        return { text: "abc" }
      }
      return { text: "" }
    }
    throw new Error("unexpected tools operation")
  },
} as never

const tool = createEncryptDecryptTextTool(client)

function setChineseDark() {
  applyAppearance("dark", "blue")
  locale.set("zh-CN")
}

mount(() => <Window id="main">
  <View class="flex-1 p-3">
    <Text>Encrypt Decrypt Text fixture</Text>
    <Text testID="encrypt-decrypt-text-test-encrypt-calls">{encryptCalls()}</Text>
    <Button testID="encrypt-decrypt-text-test-zh-dark" onPress={setChineseDark}><Text>中文深色</Text></Button>
    <Text testID="encrypt-decrypt-text-test-title">{tool.label()}</Text>
    <Button testID="encrypt-decrypt-text-set-example" onPress={() => {}}><Text>Example</Text></Button>
    {tool.page()}
  </View>
</Window>)

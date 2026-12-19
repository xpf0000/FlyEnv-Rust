import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { createHashTextTool } from "../../src/modules/Tools/HashText"
import type { HashDigest, Operations } from "../../src/modules/Tools/Wire"
import { notices } from "../../src/core/Notification"

const algorithms = ["MD5", "SHA1", "SHA256", "SHA224", "SHA512", "SHA384", "SHA3", "RIPEMD160"]
const failureCount = signal(0)
const slowStarted = signal(false)
const slowFinished = signal(false)
let releaseSlow: (() => void) | undefined
const client = {
  async specific(name: string, args: Operations["hashText"]["args"]) {
    if (name !== "hashText") throw new Error("unexpected tools operation")
    if (args.text === "slow") {
      slowStarted.set(true)
      await new Promise<void>(resolve => { releaseSlow = resolve })
      slowFinished.set(true)
    }
    if (args.text === "fail" && failureCount() === 0) {
      failureCount.set(1)
      throw new Error("fixture hash failure")
    }
    return algorithms.map((algorithm): HashDigest => ({
      algorithm,
      binary: args.text === "abc" && algorithm === "MD5"
        ? "10010000000000010101000010011000001111001101001001001111101100001101011010010110001111110111110100101000111000010111111101110010"
        : "01010101",
      hex: algorithm === "MD5" && args.text === ""
        ? "d41d8cd98f00b204e9800998ecf8427e"
        : args.text === "abc" && algorithm === "MD5" ? "900150983cd24fb0d6963f7d28e17f72" : `${args.text}-${algorithm}`,
      base64: args.text === "abc" && algorithm === "MD5" ? "kAFQmDzST7DWlj99KOF/cg==" : `${args.text}-${algorithm}-base64`,
      base64url: args.text === "abc" && algorithm === "MD5" ? "kAFQmDzST7DWlj99KOF_cg" : `${args.text}-${algorithm}-base64url`,
    }))
  },
} as never
const tool = createHashTextTool(client)

mount(() => <Window id="main">
  <View class="flex-1 p-3">
    <Text>Hash Text fixture</Text>
    <Text testID="hash-text-notice">{notices()[0]?.key ?? ""}</Text>
    <Button testID="hash-text-release-slow" onPress={() => releaseSlow?.()}>
      <Text>Release slow digest</Text>
    </Button>
    <Text testID="hash-text-slow-started">{slowStarted() ? "slow-started" : ""}</Text>
    <Text testID="hash-text-slow-complete">{slowFinished() ? "slow-complete" : ""}</Text>
    {tool.page()}
  </View>
</Window>)

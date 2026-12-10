import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI/index"
import { RedisFiles } from "../../src/modules/Redis/Files"
import type { Installation } from "../../src/bridge"

const version = signal(7)
const commits = signal("")
const content = new Map([["major7", "timeout 300\n"], ["major8", "timeout 300\n"]])
let release: (() => void) | undefined
let pause = true
const row = (): Installation => ({
  bin: "redis" + version(), version: version() + ".2", source: "fixture",
  installDir: "/", aliases: [], inPath: false,
})
const files = new RedisFiles({
  current: row,
  async target(bin) {
    const major = Number(bin.slice(5))
    if (pause && major === 7) {
      pause = false
      await new Promise<void>(done => { release = done })
    }
    return {major, kind:"major" + major}
  },
  read: async kind => ({path:kind, revision:kind, text:content.get(kind)!}),
  save: async (text, revision) => {
    content.set(revision, text)
    commits.set(revision + " saved")
    return {path:revision, revision, text}
  },
  tools: kind => ({
    reveal: async () => {}, defaults: async () => "# defaults for " + kind,
    exportFile: async () => false, importFile: async () => null,
    readMode: async () => true, setMode: async value => value,
  }),
  log: async () => { throw Error("fixture logs inactive") },
  clear: async () => { throw Error("fixture clear inactive") },
  reveal: async () => {},
  discard: async () => true,
  check: {disabled:()=>true,run:()=>{}},
})
const Config = files.config
mount(() => <Window id="probe" title="Redis document selection" defaultSize={{width:1200,height:800}}><View class="flex-1">
  <View class="flex-row"><Action id="seven" label="7" onPress={() => version.set(7)} />
    <Action id="eight" label="8" onPress={() => version.set(8)} />
    <Action id="release" label="Release previous selection" onPress={() => release?.()} />
    <Text>{commits()}</Text></View>
  <Config />
</View></Window>)

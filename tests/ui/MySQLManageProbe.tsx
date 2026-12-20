import { mount, signal, View } from "nsh"
import { Window } from "nsh/desktop"
import Manage from "../../src/modules/MySQL/Manage"
import type { Service } from "../../src/bridge"
import type { Database } from "../../src/modules/MySQL/Wire"

const rows: Database[] = []
const client = {
  async specific(name: string, args: { bin: string; generation: number; database: string; user: string; charset: string; collation: string }) {
    if (name === "generatePassword") return "generated"
    if (args.generation !== 42 || args.bin !== "/bin/mysql") throw new Error("wrong instance")
    if (name === "listDatabases") return { rows: [...rows], backupDir: "" }
    if (name === "savedPassword") return "only-on-explicit-request"
    if (name === "addDatabase") {
      if (args.database !== "abc" || args.user !== "abc" || args.charset !== "gbk" || args.collation !== "")
        throw new Error("wrong form")
      rows.push({ database: args.database, user: args.user, users: [args.user], mark: "", hasPassword: true })
      return true
    }
    throw new Error("unexpected operation")
  }
} as never
const item = { bin: "/bin/mysql", installDir: "/bin", version: "9.6.0", source: "", inPath: false, aliases: [] }
const list = {
  service: signal<Service | null>({ state: "running", generation: 42, pid: 1, bin: item.bin, error: null }),
  serviceBusy: signal(false), serviceAction: async () => false, refreshStatus: async () => true,
}
mount(() => <Window id="main"><View class="flex-1">
  <Manage client={client} item={item} list={list} onBusy={() => {}} close={() => {}} phpMyAdmin={() => {}} />
</View></Window>)

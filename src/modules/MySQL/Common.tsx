import { CommonFields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"
import { registerMessages, t } from "../../lang"

const defaults = {
  port: "3306", socket: "", key_buffer_size: "64M", query_cache_size: "32M",
  tmp_table_size: "64M", innodb_buffer_pool_size: "256M", innodb_log_buffer_size: "32M",
  sort_buffer_size: "1M", read_buffer_size: "1M", read_rnd_buffer_size: "256K",
  thread_cache_size: "32", table_open_cache: "256", max_connections: "500",
}
type Key = keyof typeof defaults
registerMessages("mysqlConfig", {
  port: ["TCP port (default 3306)", "TCP 端口，默认 3306"],
  socket: ["Private socket managed by FlyEnv", "由 FlyEnv 管理的私有套接字"],
  key_buffer_size: ["Index buffer size", "索引缓冲区大小"],
  query_cache_size: ["Set to 0 to disable query caching", "设为 0 关闭查询缓存"],
  tmp_table_size: ["Temporary table size", "临时表大小"],
  innodb_buffer_pool_size: ["InnoDB buffer pool size", "InnoDB 缓冲池大小"],
  innodb_log_buffer_size: ["InnoDB log buffer size", "InnoDB 日志缓冲区大小"],
  sort_buffer_size: ["Sort buffer per thread", "每个线程的排序缓冲区大小"],
  read_buffer_size: ["Read buffer size", "读缓冲区大小"],
  read_rnd_buffer_size: ["Random read buffer size", "随机读缓冲区大小"],
  thread_cache_size: ["Thread cache size", "线程缓存大小"],
  table_open_cache: ["Open table cache", "打开的表缓存"],
  max_connections: ["Maximum connections", "最大连接数"],
})

export function inspectMysql(text: string) {
  const entries = new Map<Key, { value: string; complex: boolean; index: number }>()
  let section = false, insertion = -1
  const lines = text.split(/\r?\n/)
  lines.forEach((line, index) => {
    if (line.trim().startsWith("[")) {
      section = line.trim() === "[mysqld]"
      if (section) insertion = index + 1
      return
    }
    const pair = /^\s*([a-z_-]+)\s*=\s*(.*)$/.exec(line)
    if (!section || !pair) return
    const key = pair[1].replaceAll("-", "_") as Key
    if (!Object.hasOwn(defaults, key)) return
    const value = pair[2].trim()
    entries.set(key, { index, value, complex: key === "socket" || entries.has(key) || !/^\d+[kmg]?$/i.test(value) })
  })
  return { entries, insertion }
}

export function editMysql(text: string, name: Key, value: string | null) {
  const { entries, insertion } = inspectMysql(text)
  const row = entries.get(name)
  if (insertion < 0 || name === "socket" || row?.complex) return text
  if (value !== null) {
    if (name === "port" && (!/^\d+$/.test(value) || +value < 1 || +value > 65535)) return text
    const integer = ["thread_cache_size", "table_open_cache", "max_connections"].includes(name)
    if (!(integer ? /^\d+$/ : /^\d+[kmg]?$/i).test(value)) return text
  }
  const lines = text.split("\n"), cr = text.includes("\r\n") ? "\r" : ""
  const line = name + " = " + value + cr
  if (row) lines.splice(row.index, 1, ...(value === null ? [] : [line]))
  else if (value !== null) lines.splice(insertion, 0, line)
  return lines.join("\n")
}

export function MysqlCommon(p: {document: DocumentController; setValid(value: boolean): void; version: string}) {
  const names = (Object.keys(defaults) as Key[]).filter(key => key !== "query_cache_size" || p.version.startsWith("5."))
  return <CommonFields document={p.document} setValid={p.setValid} names={names} defaults={defaults}
    inspect={inspectMysql} edit={editMysql} hint={key => t("mysqlConfig." + key)} />
}

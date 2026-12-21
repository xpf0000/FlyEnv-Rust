import { CommonFields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"
import { registerMessages, t } from "../../lang"

const defaults = {
  port: "3306", socket: "/tmp/mysql.sock", key_buffer_size: "64M", query_cache_size: "32M",
  tmp_table_size: "64M", innodb_buffer_pool_size: "256M", innodb_log_buffer_size: "32M",
  sort_buffer_size: "1M", read_buffer_size: "1M", read_rnd_buffer_size: "256K",
  thread_cache_size: "32", table_open_cache: "256", max_connections: "500",
}
type Key = keyof typeof defaults
registerMessages("mysqlConfig", {
  port: ["TCP port (default 3306)", "TCP 端口，默认 3306"],
  socket: ["Unix socket path (default /tmp/mysql.sock)", "Unix 套接字路径，默认 /tmp/mysql.sock"],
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

function socketPath(value: string) {
  return value.startsWith("/") && !value.endsWith("/") && value.trim() === value &&
    !/[\\'"#;\x00-\x1f\x7f]/.test(value) && !value.split("/").some(part => part === ".." || part === ".")
}

export function inspectMysql(text: string, maria = false) {
  const entries = new Map<Key, { value: string; complex: boolean; index: number }>()
  let section = false, insertion = -1
  const lines = text.split(/\r?\n/)
  lines.forEach((line, index) => {
    if (line.trim().startsWith("[")) {
      section = line.trim() === "[mysqld]" || maria && line.trim() === "[mariadbd]"
      if (section) insertion = index + 1
      return
    }
    const pair = /^\s*([a-z_-]+)\s*=\s*(.*)$/.exec(line)
    if (!section || !pair) return
    const key = pair[1].replaceAll("-", "_") as Key
    if (!Object.hasOwn(defaults, key)) return
    const raw = pair[2].trim()
    const value = key === "socket" ? raw.replace(/^(["'])(.*)\1$/, "$2").trim() || defaults.socket : raw
    const simple = key === "socket" ? socketPath(value) : /^\d+[kmg]?$/i.test(value)
    entries.set(key, { index, value, complex: entries.has(key) || !simple })
  })
  return { entries, insertion }
}

export function editMysql(text: string, name: Key, value: string | null, maria = false) {
  const { entries, insertion } = inspectMysql(text, maria)
  const row = entries.get(name)
  if (insertion < 0 || row?.complex) return text
  if (value !== null && name === "socket") {
    if (!socketPath(value)) return text
    if (value.includes(" ")) value = '"' + value + '"'
  } else if (value !== null) {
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

export function MysqlCommon(p: {family?: "mysql" | "mariadb"; document: DocumentController; setValid(value: boolean): void; version: string}) {
  const maria = p.family === "mariadb"
  const names = (Object.keys(defaults) as Key[]).filter(key => maria || key !== "query_cache_size" || p.version.startsWith("5."))
  return <CommonFields userFile document={p.document} setValid={p.setValid} names={names} defaults={defaults}
    inspect={text => inspectMysql(text, maria)} edit={(text, key, value) => editMysql(text, key, value, maria)} hint={key => t("mysqlConfig." + key)} />
}

// MeiliSearch/Config.vue orders groups by the first field of each type.
interface Field {
  group: string
  value: string
  quoted?: boolean
  options?: string[]
  picker?: "file" | "directory"
}
const booleans = ["false", "true"]
export const fields: Record<string, Field> = {
  db_path: { group: "General", value: "./data.ms", quoted: true, picker: "directory" },
  env: { group: "General", value: "development", quoted: true, options: ["development", "production"] },
  http_addr: { group: "Network", value: "localhost:7700", quoted: true },
  master_key: { group: "Security", value: "", quoted: true },
  no_analytics: { group: "General", value: "false", options: booleans },
  http_payload_size_limit: { group: "Network", value: "100 MB", quoted: true },
  log_level: { group: "General", value: "INFO", quoted: true, options: ["OFF", "ERROR", "WARN", "INFO", "DEBUG", "TRACE"] },
  max_indexing_memory: { group: "Performance", value: "2 GiB", quoted: true },
  max_indexing_threads: { group: "Performance", value: "4" },
  dump_dir: { group: "Backup", value: "dumps/", quoted: true, picker: "directory" },
  import_dump: { group: "Backup", value: "", quoted: true, picker: "file" },
  ignore_missing_dump: { group: "Backup", value: "false", options: booleans },
  ignore_dump_if_db_exists: { group: "Backup", value: "false", options: booleans },
  schedule_snapshot: { group: "Backup", value: "false", options: booleans },
  snapshot_dir: { group: "Backup", value: "snapshots/", quoted: true, picker: "directory" },
  import_snapshot: { group: "Backup", value: "", quoted: true, picker: "file" },
  ignore_missing_snapshot: { group: "Backup", value: "false", options: booleans },
  ignore_snapshot_if_db_exists: { group: "Backup", value: "false", options: booleans },
  ssl_cert_path: { group: "Security", value: "", quoted: true, picker: "file" },
  ssl_key_path: { group: "Security", value: "", quoted: true, picker: "file" },
  ssl_auth_path: { group: "Security", value: "", quoted: true, picker: "directory" },
  ssl_ocsp_path: { group: "Security", value: "", quoted: true, picker: "file" },
  ssl_require_auth: { group: "Security", value: "false", options: booleans },
  ssl_resumption: { group: "Security", value: "false", options: booleans },
  ssl_tickets: { group: "Security", value: "false", options: booleans },
  experimental_enable_metrics: { group: "Experimental", value: "false", options: booleans },
  experimental_reduce_indexing_memory_usage: { group: "Experimental", value: "false", options: booleans },
  experimental_max_number_of_batched_tasks: { group: "Experimental", value: "100" },
}
export const names = Object.keys(fields)
export const defaults = Object.fromEntries(names.map(name => [name, fields[name]!.value]))
export const groups = [...new Set(names.map(name => fields[name]!.group))].map(title =>
  ({ title, names: names.filter(name => fields[name]!.group === title) }))
export const choices = Object.fromEntries(names.filter(name => fields[name]!.options)
  .map(name => [name, fields[name]!.options!.map(value => ({ title: value, value }))]))
export const paths = new Set(names.filter(name => fields[name]!.picker))

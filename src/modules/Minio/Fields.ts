interface Field {
  group: string
  value: string
  quoted?: boolean
  options?: string[]
}

export const fields: Record<string, Field> = {
  MINIO_ADDRESS: { group: "Network", value: ":9000", quoted: true },
  MINIO_CONSOLE_ADDRESS: { group: "Network", value: "", quoted: true },
  MINIO_CERTS_DIR: { group: "Security", value: "${HOME}/.minio/certs", quoted: true },
  MINIO_ROOT_USER: { group: "Security", value: "minioadmin", quoted: true },
  MINIO_ROOT_PASSWORD: { group: "Security", value: "minioadmin", quoted: true },
  MINIO_SITE_NAME: { group: "General", value: "cal-rack0", quoted: true },
  MINIO_SITE_REGION: { group: "General", value: "us-west-1", quoted: true },
  MINIO_SITE_COMMENT: { group: "General", value: "", quoted: true },
  MINIO_STORAGE_CLASS_STANDARD: { group: "Storage", value: "EC:4", quoted: true },
  MINIO_STORAGE_CLASS_RRS: { group: "Storage", value: "EC:2", quoted: true },
  MINIO_BROWSER: { group: "General", value: "on", options: ["on", "off"] },
  MINIO_DOMAIN: { group: "Network", value: "", quoted: true },
  MINIO_ETCD_ENDPOINTS: { group: "Cluster", value: "http://localhost:2379", quoted: true },
  MINIO_ETCD_PATH_PREFIX: { group: "Cluster", value: "", quoted: true },
  MINIO_API_REQUESTS_MAX: { group: "Performance", value: "auto", quoted: true },
  MINIO_API_CLUSTER_DEADLINE: { group: "Performance", value: "10s", quoted: true },
  MINIO_API_CORS_ALLOW_ORIGIN: { group: "Network", value: "*", quoted: true },
  MINIO_API_REMOTE_TRANSPORT_DEADLINE: { group: "Network", value: "2h", quoted: true },
  MINIO_API_LIST_QUORUM: { group: "Performance", value: "strict", options: ["optimal", "reduced", "disk", "strict", "auto"] },
  MINIO_API_REPLICATION_PRIORITY: { group: "Performance", value: "auto", quoted: true },
  MINIO_API_REPLICATION_MAX_WORKERS: { group: "Performance", value: "500" },
  MINIO_API_TRANSITION_WORKERS: { group: "Performance", value: "100" },
  MINIO_API_STALE_UPLOADS_EXPIRY: { group: "Storage", value: "24h", quoted: true },
  MINIO_API_STALE_UPLOADS_CLEANUP_INTERVAL: { group: "Storage", value: "6h", quoted: true },
  MINIO_API_DELETE_CLEANUP_INTERVAL: { group: "Storage", value: "5m", quoted: true },
  MINIO_API_ODIRECT: { group: "Performance", value: "on", options: ["on", "off"] },
  MINIO_API_ROOT_ACCESS: { group: "Security", value: "on", options: ["on", "off"] },
  MINIO_API_SYNC_EVENTS: { group: "Performance", value: "off", options: ["on", "off"] },
  MINIO_API_OBJECT_MAX_VERSIONS: { group: "Storage", value: "9223372036854775807" },
}

export const names = Object.keys(fields)
export const groups = [...new Set(names.map(name => fields[name].group))].map(title => ({
  title,
  names: names.filter(name => fields[name].group === title),
}))
export const defaults = Object.fromEntries(names.map(name => [name, fields[name].value]))
export const choices = Object.fromEntries(names.filter(name => fields[name].options).map(name => [
  name, fields[name].options!.map(value => ({ value, title: value })),
]))

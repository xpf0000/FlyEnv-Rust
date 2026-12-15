export const groups = ["Network", "Security", "General", "Advanced", "Performance"] as const

interface Field {
  key: `RUSTFS_${string}`
  group: typeof groups[number]
  value: string
  options?: readonly string[]
  browse?: "file" | "directory"
}

const booleanOptions = ["true", "false"]

// The two-column and three-column layouts preserve the group and field order of Rustfs/Config.vue.
export const fields: readonly Field[] = [
  { key: "RUSTFS_ADDRESS", group: "Network", value: ":9000" },
  { key: "RUSTFS_CONSOLE_ADDRESS", group: "Network", value: ":9001" },
  { key: "RUSTFS_SERVER_DOMAINS", group: "Network", value: "" },
  { key: "RUSTFS_ACCESS_KEY", group: "Security", value: "" },
  { key: "RUSTFS_ACCESS_KEY_FILE", group: "Security", value: "", browse: "file" },
  { key: "RUSTFS_SECRET_KEY", group: "Security", value: "" },
  { key: "RUSTFS_SECRET_KEY_FILE", group: "Security", value: "", browse: "file" },
  { key: "RUSTFS_TLS_PATH", group: "Security", value: "", browse: "directory" },
  { key: "RUSTFS_KMS_ENABLE", group: "Security", value: "false", options: booleanOptions },
  { key: "RUSTFS_KMS_BACKEND", group: "Security", value: "local", options: ["local", "vault"] },
  { key: "RUSTFS_KMS_KEY_DIR", group: "Security", value: "", browse: "directory" },
  { key: "RUSTFS_KMS_VAULT_ADDRESS", group: "Security", value: "" },
  { key: "RUSTFS_KMS_VAULT_TOKEN", group: "Security", value: "" },
  { key: "RUSTFS_KMS_DEFAULT_KEY_ID", group: "Security", value: "" },
  { key: "RUSTFS_CONSOLE_ENABLE", group: "General", value: "true", options: booleanOptions },
  { key: "RUSTFS_REGION", group: "General", value: "" },
  { key: "RUSTFS_LICENSE", group: "General", value: "" },
  { key: "RUSTFS_OBS_ENDPOINT", group: "Advanced", value: "" },
  { key: "RUSTFS_BUFFER_PROFILE_DISABLE", group: "Performance", value: "false", options: booleanOptions },
  { key: "RUSTFS_BUFFER_PROFILE", group: "Performance", value: "GeneralPurpose", options: [
    "GeneralPurpose", "AiTraining", "DataAnalytics", "WebWorkload", "IndustrialIoT", "SecureStorage",
  ] },
]

const known = new Set<string>(fields.map(field => field.key))
const assignment = /^([\t ]*)(RUSTFS_[A-Z0-9_]+)([\t ]*=[\t ]*)(.*)$/

export function inspectFields(text: string) {
  const values = new Map<string, string>()
  for (const line of text.split(/\r?\n/)) {
    const match = assignment.exec(line)
    if (match && known.has(match[2])) values.set(match[2], match[4].trimEnd())
  }
  return values
}

export function editField(text: string, key: string, value: string | null) {
  if (!known.has(key) || (value !== null && /[\0\r\n]/.test(value))) return text
  const parts = text.split(/(\r?\n)/)
  const matches: number[] = []
  for (let index = 0; index < parts.length; index += 2) {
    if (assignment.exec(parts[index])?.[2] === key) matches.push(index)
  }
  if (value === null) {
    for (const index of matches) {
      parts[index] = ""
      if (index + 1 < parts.length) parts[index + 1] = ""
    }
    return parts.join("")
  }
  const last = matches.at(-1)
  if (last !== undefined) {
    const match = assignment.exec(parts[last])!
    parts[last] = match[1] + key + match[3] + value
    return parts.join("")
  }
  const ending = /\r?\n/.exec(text)?.[0] ?? "\n"
  return `${key}=${value}${ending}${text}`
}

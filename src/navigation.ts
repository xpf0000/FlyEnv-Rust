// Built-in registry from FlyEnv src/render/components/*/Module.ts and core/type.ts.
export interface ModuleEntry {
  id: string
  en: string
  zh: string
  group: string
  icon: string
  asideIndex?: number
  service: boolean
  platforms?: string[]
}
export const groups = [
  { id: "console", en: "Console", zh: "控制台" },
  { id: "site", en: "Site", zh: "站点" },
  { id: "aiCoding", en: "AI Coding", zh: "AI 编码" },
  { id: "ai", en: "AI", zh: "AI" },
  { id: "containerRuntime", en: "Container Runtime", zh: "容器运行时" },
  { id: "networkTunnel", en: "Network Tunnel", zh: "网络隧道" },
  { id: "webServer", en: "Web Server", zh: "Web服务器" },
  { id: "language", en: "Language & Runtime", zh: "语言&运行时" },
  { id: "dataBaseServer", en: "Database Server", zh: "数据库服务器" },
  { id: "cacheAndQueue", en: "Cache & Message Queue", zh: "缓存&消息队列" },
  { id: "serviceGovernance", en: "Service Governance", zh: "服务治理" },
  { id: "emailServer", en: "Email Server", zh: "邮件服务器" },
  { id: "dnsServer", en: "DNS Server", zh: "DNS服务器" },
  { id: "ftpServer", en: "FTP Server", zh: "FTP服务器" },
  { id: "searchEngine", en: "Search Engine", zh: "搜索引擎" },
  { id: "objectStorage", en: "Object Storage", zh: "对象存储" },
  { id: "other", en: "Other", zh: "其他" },
]
export const modules: ModuleEntry[] = [
  { id: "mkcert", en: "MkCert", zh: "MkCert", group: "site", icon: "sslmake", service: false },
  {
    id: "antigravity",
    en: "Antigravity CLI",
    zh: "Antigravity CLI",
    group: "aiCoding",
    icon: "antigravity",
    service: false,
  },
  {
    id: "claudeCode",
    en: "Claude Code",
    zh: "Claude Code",
    group: "aiCoding",
    icon: "claude_code",
    service: false,
  },
  { id: "codex", en: "Codex", zh: "Codex", group: "aiCoding", icon: "codex", service: false },
  {
    id: "copilotCli",
    en: "GitHub Copilot CLI",
    zh: "GitHub Copilot CLI",
    group: "aiCoding",
    icon: "github",
    service: false,
  },
  { id: "kimi", en: "Kimi", zh: "Kimi", group: "aiCoding", icon: "kimi", service: false },
  {
    id: "openCode",
    en: "OpenCode",
    zh: "OpenCode",
    group: "aiCoding",
    icon: "opencode",
    service: false,
  },
  {
    id: "cliproxyapi",
    en: "CLIProxyAPI",
    zh: "CLIProxyAPI",
    group: "ai",
    icon: "cliproxyapi",
    service: true,
  },
  { id: "hermes", en: "Hermes", zh: "Hermes", group: "ai", icon: "hermes", service: false },
  {
    id: "mcp",
    en: "FlyEnv MCP Server",
    zh: "FlyEnv MCP Server",
    group: "ai",
    icon: "mcp",
    service: true,
  },
  { id: "n8n", en: "n8n", zh: "n8n", group: "ai", icon: "n8n", service: true },
  { id: "ollama", en: "Ollama", zh: "Ollama", group: "ai", icon: "ollama", service: true },
  { id: "openclaw", en: "OpenClaw", zh: "OpenClaw", group: "ai", icon: "openclaw", service: false },
  {
    id: "podman",
    en: "Podman",
    zh: "Podman",
    group: "containerRuntime",
    icon: "podman",
    service: false,
  },
  {
    id: "cloudflare-tunnel",
    en: "Cloudflare Tunnel",
    zh: "Cloudflare Tunnel",
    group: "networkTunnel",
    icon: "cloudflare",
    service: true,
  },
  {
    id: "cloudflared",
    en: "Cloudflared",
    zh: "Cloudflared",
    group: "networkTunnel",
    icon: "cloudflare",
    service: false,
  },
  {
    id: "flutter",
    en: "Flutter",
    zh: "Flutter",
    group: "language",
    icon: "code_library",
    service: true,
  },
  {
    id: "dns",
    en: "DNS Server",
    zh: "DNS Server",
    group: "dnsServer",
    icon: "dns2",
    service: false,
  },
  { id: "numa", en: "Numa", zh: "Numa", group: "dnsServer", icon: "numa", service: true },
  { id: "ftp-srv", en: "ftp-srv", zh: "ftp-srv", group: "ftpServer", icon: "ftp", service: true },
  {
    id: "pure-ftpd",
    en: "Pure-FTPd",
    zh: "Pure-FTPd",
    group: "ftpServer",
    icon: "ftp",
    service: true,
    platforms: ["macOS", "Linux"],
  },
]

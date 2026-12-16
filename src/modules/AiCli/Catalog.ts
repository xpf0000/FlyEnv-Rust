// macOS service metadata from Module.ts, Service.vue, setup.ts and command.json.
// Clicking a command copies its label, including commands marked needInput in Vue.
export type Command = { label: string; descriptionKey: string }
export type Category = { nameKey: string; commands: Command[] }
type ServiceEntry = {
  label: string
  title: string
  icon: string
  asideIndex: number
  iconSize: number
  home: string
  docs: string
  installCommand: string
  categories: Category[]
}

export const catalog = {
  kimi: {
    label: "Kimi", title: "Kimi Code CLI", icon: "kimi", asideIndex: 102, iconSize: 28,
    home: "https://github.com/MoonshotAI/kimi-code",
    docs: "https://www.kimi.com/code/docs/en/",
    installCommand: "curl -fsSL https://code.kimi.com/kimi-code/install.sh | bash",
    categories: [
      { nameKey: "common.category.basic", commands: [
        { label: "kimi --help", descriptionKey: "common.cli.help" },
        { label: "kimi --version", descriptionKey: "common.cli.version" },
        { label: "kimi upgrade", descriptionKey: "kimi.cmd.upgrade" },
      ] },
      { nameKey: "common.session.list", commands: [
        { label: "kimi", descriptionKey: "common.cli.start" },
        { label: "kimi --continue", descriptionKey: "kimi.cmd.continue" },
        { label: "kimi --session", descriptionKey: "kimi.cmd.sessionSelect" },
        { label: "kimi --plan", descriptionKey: "kimi.cmd.plan" },
        { label: "kimi --yolo", descriptionKey: "kimi.cmd.yolo" },
        { label: "kimi export", descriptionKey: "kimi.cmd.export" },
        { label: "kimi vis", descriptionKey: "kimi.cmd.vis" },
      ] },
      { nameKey: "common.category.configuration", commands: [
        { label: "kimi provider list", descriptionKey: "kimi.cmd.providerList" },
        { label: "kimi provider add", descriptionKey: "kimi.cmd.providerAdd" },
        { label: "kimi provider remove", descriptionKey: "kimi.cmd.providerRemove" },
      ] },
    ],
  },
  claudeCode: {
    label: "Claude Code", title: "Claude Code CLI", icon: "claude_code", asideIndex: 103, iconSize: 20,
    home: "https://github.com/anthropics/claude-code",
    docs: "https://docs.claude.com/en/docs/claude-code/overview",
    installCommand: "curl -fsSL https://claude.ai/install.sh | bash",
    categories: [
      { nameKey: "common.category.basic", commands: [
        { label: "claude --help", descriptionKey: "common.cli.help" },
        { label: "claude --version", descriptionKey: "common.cli.version" },
        { label: "claude update", descriptionKey: "claudeCode.cmd.update" },
        { label: "claude doctor", descriptionKey: "claudeCode.cmd.doctor" },
      ] },
      { nameKey: "common.session.list", commands: [
        { label: "claude", descriptionKey: "common.cli.start" },
        { label: "claude --continue", descriptionKey: "claudeCode.cmd.continue" },
        { label: "claude --resume", descriptionKey: "claudeCode.cmd.resume" },
        { label: "claude -p", descriptionKey: "claudeCode.cmd.print" },
      ] },
      { nameKey: "common.category.configuration", commands: [
        { label: "claude mcp list", descriptionKey: "common.cli.mcpList" },
        { label: "claude plugin list", descriptionKey: "claudeCode.cmd.pluginList" },
        { label: "claude setup-token", descriptionKey: "claudeCode.cmd.setupToken" },
      ] },
    ],
  },
  codex: {
    label: "Codex", title: "Codex CLI", icon: "codex", asideIndex: 104, iconSize: 20,
    home: "https://github.com/openai/codex",
    docs: "https://developers.openai.com/codex/cli/",
    installCommand: "curl -fsSL https://chatgpt.com/codex/install.sh | sh",
    categories: [
      { nameKey: "common.category.basic", commands: [
        { label: "codex --help", descriptionKey: "common.cli.help" },
        { label: "codex --version", descriptionKey: "common.cli.version" },
        { label: "codex update", descriptionKey: "codex.cmd.update" },
        { label: "codex doctor", descriptionKey: "common.cli.doctor" },
      ] },
      { nameKey: "common.session.list", commands: [
        { label: "codex", descriptionKey: "common.cli.start" },
        { label: "codex resume --last", descriptionKey: "codex.cmd.continue" },
        { label: "codex resume", descriptionKey: "codex.cmd.resume" },
        { label: "codex exec", descriptionKey: "codex.cmd.exec" },
        { label: "codex review", descriptionKey: "codex.cmd.review" },
      ] },
      { nameKey: "common.category.configuration", commands: [
        { label: "codex mcp list", descriptionKey: "common.cli.mcpList" },
        { label: "codex plugin list", descriptionKey: "codex.cmd.pluginList" },
        { label: "codex login", descriptionKey: "codex.cmd.login" },
      ] },
    ],
  },
  openCode: {
    label: "OpenCode", title: "OpenCode CLI", icon: "opencode", asideIndex: 105, iconSize: 28,
    home: "https://github.com/sst/opencode",
    docs: "https://opencode.ai/docs/",
    installCommand: "npm install -g opencode-ai",
    categories: [
      { nameKey: "common.category.basic", commands: [
        { label: "opencode --help", descriptionKey: "common.cli.help" },
        { label: "opencode --version", descriptionKey: "common.cli.version" },
        { label: "opencode upgrade", descriptionKey: "openCode.cmd.upgrade" },
        { label: "opencode models", descriptionKey: "openCode.cmd.models" },
      ] },
      { nameKey: "common.session.list", commands: [
        { label: "opencode", descriptionKey: "openCode.cmd.start" },
        { label: "opencode --continue", descriptionKey: "openCode.cmd.continue" },
        { label: "opencode --session", descriptionKey: "openCode.cmd.resume" },
        { label: "opencode run", descriptionKey: "openCode.cmd.run" },
      ] },
      { nameKey: "common.category.configuration", commands: [
        { label: "opencode mcp list", descriptionKey: "openCode.cmd.mcpList" },
        { label: "opencode stats", descriptionKey: "openCode.cmd.stats" },
        { label: "opencode providers list", descriptionKey: "openCode.cmd.providersList" },
        { label: "opencode agent list", descriptionKey: "openCode.cmd.agentList" },
      ] },
    ],
  },
  antigravity: {
    label: "Antigravity CLI", title: "Antigravity CLI", icon: "antigravity", asideIndex: 106, iconSize: 20,
    home: "https://antigravity.google/product/antigravity-cli",
    docs: "https://antigravity.google/docs/cli-using",
    installCommand: "curl -fsSL https://antigravity.google/cli/install.sh | bash",
    categories: [
      { nameKey: "common.category.basic", commands: [
        { label: "agy --help", descriptionKey: "common.cli.help" },
        { label: "agy --version", descriptionKey: "common.cli.version" },
        { label: "agy update", descriptionKey: "antigravity.cmd.update" },
        { label: "agy models", descriptionKey: "antigravity.cmd.models" },
      ] },
      { nameKey: "common.session.list", commands: [
        { label: "agy", descriptionKey: "common.cli.start" },
        { label: "agy --continue", descriptionKey: "antigravity.cmd.continue" },
        { label: "agy --conversation", descriptionKey: "antigravity.cmd.resume" },
        { label: "agy -p", descriptionKey: "antigravity.cmd.prompt" },
      ] },
      { nameKey: "common.category.configuration", commands: [
        { label: "agy plugin list", descriptionKey: "antigravity.cmd.pluginList" },
        { label: "agy plugin import", descriptionKey: "antigravity.cmd.pluginImport" },
        { label: "agy install", descriptionKey: "antigravity.cmd.install" },
      ] },
    ],
  },
  copilotCli: {
    label: "GitHub Copilot CLI", title: "GitHub Copilot CLI", icon: "github", asideIndex: 107, iconSize: 20,
    home: "https://github.com/github/copilot-cli",
    docs: "https://docs.github.com/en/copilot/how-tos/copilot-cli/cli-getting-started",
    installCommand: "npm install -g @github/copilot",
    categories: [
      { nameKey: "common.category.basic", commands: [
        { label: "copilot --help", descriptionKey: "common.cli.help" },
        { label: "copilot --version", descriptionKey: "common.cli.version" },
        { label: "copilot update", descriptionKey: "copilotCli.cmd.update" },
      ] },
      { nameKey: "common.session.list", commands: [
        { label: "copilot", descriptionKey: "common.cli.start" },
        { label: "copilot --continue", descriptionKey: "copilotCli.cmd.continue" },
        { label: "copilot --resume", descriptionKey: "copilotCli.cmd.resume" },
        { label: "copilot -p", descriptionKey: "copilotCli.cmd.prompt" },
      ] },
      { nameKey: "common.category.configuration", commands: [
        { label: "copilot mcp list", descriptionKey: "common.cli.mcpList" },
        { label: "copilot skill list", descriptionKey: "common.cli.skillsList" },
        { label: "copilot login", descriptionKey: "copilotCli.cmd.login" },
        { label: "copilot init", descriptionKey: "copilotCli.cmd.init" },
      ] },
    ],
  },
} satisfies Record<string, ServiceEntry>

export type AiCliId = keyof typeof catalog

# FlyEnv Native PoC — Native Shell + Rust 原生化迁移验证任务

## 1. 项目背景

FlyEnv 是一个成熟的跨平台本地开发环境管理工具，目前采用 Electron + Vue + TypeScript + Node.js 技术栈，支持 macOS、Windows 和 Linux。

现计划评估使用 Rust 和 Native Shell 对 FlyEnv 进行原生化重构的可行性，逐步摆脱 Electron、Chromium 和 Node.js 应用运行时。

本次任务不是正式重构整个 FlyEnv，而是开发一个具有真实业务能力的 PoC（Proof of Concept）验证版本。

通过完整复刻 FlyEnv 的基础 UI 和 Nginx 模块，验证 Native Shell 是否具备支撑整个 FlyEnv 原生化迁移的能力。

### 参考项目

- FlyEnv 现有本地源码：优先使用当前工作环境中的 FlyEnv 项目源码。
- FlyEnv GitHub：https://github.com/xpf0000/FlyEnv
- FlyEnv 官网：https://flyenv.com
- Native Shell：https://nsh.dev
- Native Shell 源码：https://github.com/longbridge/nsh
- Native Shell 文档：https://nsh.dev/docs/
- Native Shell AI 文档：https://nsh.dev/llms-full.txt
- ohmyrust：https://github.com/agnogad/ohmyrust

## 2. 核心任务原则

### 2.1 这不是一个 UI Demo

所有本次任务范围内的功能必须真实可用。

禁止使用静态假数据、模拟下载进度、模拟服务状态、伪终端、伪编辑器等方式代替实际功能。

允许尚未纳入本次迁移范围的模块仅保留导航入口，但必须明确标识为尚未迁移。

### 2.2 现有 FlyEnv 是唯一的业务及视觉参考标准

在开始开发之前，必须充分阅读现有 FlyEnv 源码。

包括但不限于：

- 应用整体布局。
- 窗口及标题栏。
- 左侧导航栏。
- 模块公共布局。
- Nginx 模块前端及后台实现。
- 公共 UI 组件。
- 主题系统。
- 国际化系统。
- 下载管理。
- 终端管理。
- 服务进程管理。
- 配置文件管理。
- 日志管理。
- 系统权限及 Helper 机制。

不要凭借对 Nginx 管理工具的理解重新设计一个应用。

本次任务是迁移和复刻，而不是产品重新设计。

### 2.3 独立项目

创建独立的验证项目，建议命名为：

`FlyEnv-Native-PoC`

不得直接修改现有 FlyEnv 的业务源码。

不得影响现有 FlyEnv 的运行、配置、许可证、数据及已安装的服务。

如当前工作环境已有指定的目标项目目录，则使用该目录。

### 2.4 真正的原生渲染

必须使用 Native Shell 的原生桌面渲染能力。

禁止使用以下方案规避原生渲染要求：

- Electron。
- WebView。
- 浏览器页面。
- HTML 模拟原生桌面 UI。
- 将原有 Vue 页面整体嵌入 WebView。
- 使用 Monaco Editor 或 XTerm.js 的 WebView 包装作为最终实现。

TSX 可以使用，但必须由 Native Shell 原生运行时渲染。

如果某项核心能力无法通过 Native Shell 实现，应明确记录为技术阻塞，而不是偷偷使用 WebView 替代。

## 3. 开发工具与 AI Skill

### 3.1 Native Shell 官方 Skill

开始开发前，检查并安装 Native Shell 官方提供的 Coding Guide 和 Design Guide。

参考官方命令：

```bash
npx skills add longbridge/nsh
```

阅读相关 Skill 和 Native Shell 官方文档。

所有框架相关实现必须基于当前实际安装版本的 API。

不得凭空编造 Native Shell 组件、属性、事件或者 Rust 扩展接口。

如果官方文档不完整，直接阅读 Native Shell 源码及官方示例。

### 3.2 必须使用 ohmyrust

本项目必须使用 ohmyrust 辅助 Rust 项目开发和质量管理。

首先检查：

- ohmyrust CLI 是否已经安装。
- Codex 是否已经安装 ohmyrust Skill。
- Rust 工具链状态。
- Cargo 构建缓存及 RUSTC_WRAPPER 配置。

如果尚未安装，参考 ohmyrust 当前官方文档安装。

```bash
cargo install --git https://github.com/agnogad/ohmyrust
ohmyrust install --project /path/to/FlyEnv-Native-PoC
```

将示例路径替换为实际目标项目路径。

读取并遵守 ohmyrust 的 SKILL.md 及相关 reference 文件。

在开发过程中实际使用以下能力：

```bash
# 分析原有 FlyEnv 项目
ohmyrust port --cwd /path/to/FlyEnv --json

# 检查新项目 Rust 工具链
ohmyrust doctor --cwd /path/to/FlyEnv-Native-PoC --json

# 检查项目初始化配置
ohmyrust init --cwd /path/to/FlyEnv-Native-PoC --dry-run

# 执行 Rust 代码静态审计
ohmyrust audit --cwd /path/to/FlyEnv-Native-PoC --json

# 执行完整质量验证
ohmyrust gate --cwd /path/to/FlyEnv-Native-PoC --strict --json
```

上述命令以实际安装版本的 CLI 帮助信息为准。

根据实际 Cargo workspace 结构调整执行目录。

注意：

- 使用 Native Shell 官方项目模板创建项目，不使用 ohmyrust 的 Rune GUI 模板。
- ohmyrust 用于 Rust 工程质量、迁移辅助、构建优化和测试，不得因此将 UI 框架替换为 Rune。
- 修改 Cargo 配置前先检查现有配置。
- 不允许重复叠加多个 RUSTC_WRAPPER。
- 不允许无条件覆盖用户全局 Cargo 配置。
- 不允许未经分析直接批量执行自动修复。
- 不允许通过关闭 Clippy 检查掩盖代码问题。
- 不允许将缺失工具导致的 degraded 状态报告为通过。
- 将 ohmyrust 的执行结果记录到项目交付报告中。

## 4. 技术架构

优先采用 Native Shell 官方支持的 mixed 模式：

- UI：Native Shell TSX。
- UI Runtime：Native Shell 原生运行时。
- Backend：Rust。
- Native Bridge：Native Shell 官方 nshm 扩展机制。
- 状态管理：Native Shell 原生响应式机制。
- 网络请求：Rust 异步网络库。
- 进程管理：Rust。
- PTY：Rust 原生 PTY 方案。
- 终端模拟：原生 Terminal Emulator。
- 代码编辑器：Native Shell Editor。
- 国际化：独立 i18n 模块。
- 主题：集中式 Design Tokens。

Rust crate 的具体选择必须根据 Native Shell 当前版本的兼容情况决定，不要盲目引入大量依赖。

### 4.1 架构要求

UI 不应直接承担系统操作和业务逻辑。

Rust 后端负责：

- 软件版本查询。
- 二进制文件下载。
- 下载任务管理。
- 解压和安装。
- 文件读写。
- 配置文件管理。
- 进程生命周期管理。
- 服务状态检测。
- 日志读取与监听。
- PTY 生命周期管理。
- 系统信息获取。
- 权限处理。

TSX 前端负责：

- 界面渲染。
- 用户交互。
- 应用状态展示。
- 主题与语言切换。
- 调用 Rust 业务接口。
- 接收 Rust 事件和进度更新。

所有耗时操作必须异步执行，不允许阻塞 UI 主线程。

### 4.2 建议的逻辑目录结构

以下为逻辑结构示例，实际目录以 Native Shell 官方模板为准：

```text
FlyEnv-Native-PoC/
├── App.tsx
├── src/
│   ├── app/
│   ├── layout/
│   ├── components/
│   ├── modules/
│   │   └── nginx/
│   ├── stores/
│   ├── theme/
│   ├── i18n/
│   └── bridge/
├── ext/
│   └── flyenv-native/
│       ├── Cargo.toml
│       └── src/
│           ├── platform/
│           ├── service/
│           ├── download/
│           ├── package_manager/
│           ├── filesystem/
│           ├── terminal/
│           ├── config/
│           ├── logging/
│           └── modules/
│               └── nginx/
├── docs/
├── tests/
├── AGENTS.md
└── README.md
```

不要求为了满足目录结构而进行过度工程化。

但必须保证 UI、业务逻辑、系统平台适配之间的边界清晰。

## 5. Gate 0 — 源码分析与技术可行性验证

在正式开发之前，完成以下工作。

### 5.1 原项目分析

阅读 FlyEnv 当前源码，建立迁移功能清单。

明确：

- 原 UI 组件所在文件。
- Nginx 模块相关文件。
- Node.js 后端实现入口。
- IPC 通信方式。
- Nginx 版本数据来源。
- 二进制下载地址及规则。
- Homebrew 安装及卸载流程。
- Nginx 启动参数及停止方式。
- 配置文件生成和存储方式。
- 日志文件定位及查看方式。
- 现有权限处理方式。
- 现有数据格式。

记录旧项目对应源码路径和新项目的实现位置。

不要遗漏隐藏在公共模块中的业务逻辑。

### 5.2 Native Shell 能力验证

使用最小可运行程序验证：

- Native Shell 桌面窗口。
- TSX 与 Rust 双向通信。
- Rust 异步事件传递。
- Switch 组件。
- Table/List 组件。
- Editor 组件。
- 自定义原生绘制组件。
- 键盘及鼠标事件。
- 主题 Token 动态更新。
- 内嵌终端所需的原生扩展能力。

### 5.3 终端技术预研

内置终端是本项目的硬性需求，也是本次技术验证中优先级最高的风险项。

不要将 Native Shell 的 TUI Backend 误认为桌面应用内嵌终端组件。

需要确认当前 Native Shell 是否已经提供真正的终端模拟器。

如果没有，调研：

- portable-pty。
- alacritty_terminal。
- libghostty-vt。
- 现有 Rust 原生终端组件。
- Native Shell 的自定义 native component。
- Native Shell Canvas 或其他自定义绘制能力。
- Native Shell GPUI Backend 与现有 GPUI Terminal 的集成可能性。

优先复用成熟实现，不要从零编写 ANSI/VT 终端协议解析器。

必须尽早验证以下完整链路：

```text
Native Shell UI
    ↕
Terminal Renderer
    ↕
Terminal Emulator
    ↕
PTY
    ↕
Shell / Homebrew
```

如果无法实现真正可用的原生终端，必须将其记录为选型阻塞项。

可以继续验证其他功能，但不得宣称本次 PoC 已完整通过。

### 5.4 输出

生成：

- `docs/SOURCE-ANALYSIS.md`
- `docs/TECHNICAL-DESIGN.md`
- `docs/FEATURE-MAPPING.md`
- `docs/GATE-0.md`

完成后继续实际开发，不需要等待人工审批。

## 6. Gate 1 — FlyEnv 基础 UI 一比一复刻

### 6.1 总体要求

尽可能一比一复刻当前 FlyEnv 的实际界面。

包括：

- 窗口大小及默认比例。
- 标题栏。
- 左侧导航区域。
- FlyEnv Logo。
- 模块图标。
- 导航分类。
- 导航选中状态。
- 主内容区域。
- 底部或顶部功能区域。
- 字体及字号。
- 边框及圆角。
- 背景颜色。
- 内外边距。
- 滚动条。
- Hover 状态。
- Loading 状态。
- Disabled 状态。
- 深色和浅色模式。

优先使用现有 FlyEnv 项目中的图标、SVG、Logo 以及视觉资源。

不要采用 Native Shell 示例应用的默认视觉风格。

不要擅自重新设计 FlyEnv。

### 6.2 导航栏

根据原项目恢复完整的基础导航结构。

本次只需要实际实现：

- Nginx 模块。
- 与主题及语言切换相关的设置功能。

其他模块可以保留导航入口，但无需实现业务。

### 6.3 公共 UI 组件

提取并实现 FlyEnv 常用组件：

- Button。
- IconButton。
- Switch。
- Checkbox。
- Select。
- Input。
- SearchInput。
- Tabs。
- Table。
- Badge。
- Tooltip。
- Dropdown。
- Dialog。
- ConfirmDialog。
- Popover。
- Progress。
- Loading。
- EmptyState。
- Toast。
- ScrollArea。
- ModuleHeader。
- ServiceStatus。
- TerminalPanel。
- CodeEditor。

优先基于 Native Shell 官方组件进行样式定制。

尤其是 Switch，需要尽可能还原当前 FlyEnv 中的视觉表现和交互行为。

### 6.4 视觉对比

运行现有 FlyEnv 和新项目，使用相同窗口尺寸、主题及语言进行截图。

对比：

- 布局。
- 控件尺寸。
- 字号。
- 间距。
- 颜色。
- 图标。
- 选中状态。
- 弹窗。
- 表格。
- 窗口缩放后的表现。

如果环境无法运行原 FlyEnv，基于现有源码和资源进行还原，并明确说明视觉验证限制。

### 6.5 验收标准

- 能够正常启动原生桌面窗口。
- 基础框架与现有 FlyEnv 高度一致。
- 导航、弹窗、Switch 等组件具有真实交互能力。
- 窗口缩放后布局正常。
- 不存在 WebView。
- 不存在明显的视觉错位、文字截断或者组件重叠。

输出 `docs/GATE-1.md` 及对比截图。

## 7. Gate 2 — Nginx 模块：服务管理

完整复刻现有 FlyEnv Nginx 模块的主界面及服务管理能力。

以当前 FlyEnv 源码实际支持的功能为准，不要自行缩减业务功能。

### 7.1 已安装版本扫描

实现：

- 检测 FlyEnv 管理的 Nginx 版本。
- 检测 Homebrew 安装的 Nginx。
- 检测原项目支持的其他安装来源。
- 获取版本号。
- 获取可执行文件路径。
- 获取安装目录。
- 获取配置文件路径。
- 获取日志路径。
- 刷新版本列表。
- 版本选择。

需要兼容当前平台的实际安装路径，不允许硬编码 Apple Silicon 或 Intel Mac 的特定路径。

### 7.2 服务启停

实现真实的：

- Start。
- Stop。
- Restart。
- Running 状态检测。
- Starting 状态。
- Stopping 状态。
- Error 状态。
- 进程 PID 查询。
- 端口冲突检测。
- 启动失败处理。

尽可能复用现有 FlyEnv 的 Nginx 启停业务规则和参数逻辑。

服务状态必须来自实际进程及服务检测结果，不能仅根据用户点击 Switch 修改 UI 状态。

### 7.3 配置检查

启动或重启 Nginx 之前，执行实际配置检查。

错误信息需要真实展示给用户。

必须处理：

- 配置文件不存在。
- 配置文件语法错误。
- 端口被占用。
- 权限不足。
- 可执行文件不存在。
- 进程异常退出。

### 7.4 权限及安全

分析现有 FlyEnv 的 Helper 和特权操作方式。

PoC 不要求完整重构整个 Helper 系统，但必须明确 Nginx 启停涉及的权限问题。

禁止：

- 以 root 身份运行整个 UI 应用。
- 无条件执行 sudo。
- 修改用户系统安全策略。
- 使用 killall nginx 等方式误停止其他项目的 Nginx。
- 未经用户确认覆盖已有配置文件。

需要管理员权限的场景应明确提示用户。

自动化测试优先使用独立测试目录、独立 PID 文件和非特权端口。

### 7.5 验收标准

- 能扫描到真实 Nginx 安装版本。
- 可以通过 UI 启动和停止真实 Nginx 服务。
- 可以通过 HTTP 请求验证服务运行。
- 外部终止 Nginx 后，UI 状态可以正确刷新。
- 启动失败时能够展示实际原因。
- 不影响现有 FlyEnv 管理的其他服务。

输出 `docs/GATE-2.md`。

## 8. Gate 3 — Nginx 模块：版本下载与安装

完整复刻原有 Nginx 版本管理页面。

本阶段验证两种不同的软件安装方式：

1. 二进制文件下载和安装。
2. 通过内置终端执行 Homebrew 安装和卸载。

### 8.1 版本列表

参考现有 FlyEnv 的实现，获取真实的版本信息。

实现原项目具有的：

- 版本查询。
- 安装状态。
- 下载地址获取。
- 版本列表刷新。
- 下载。
- 安装。
- 卸载。
- 操作状态显示。

不得使用静态伪造版本列表代替真实数据源。

### 8.2 二进制文件下载

使用 Rust 实现公共下载管理能力。

必须支持：

- 流式下载。
- 实时下载字节数。
- 总文件大小（服务器提供时）。
- 下载百分比。
- 实时下载速度。
- 下载任务状态。
- 取消下载。
- 下载失败处理。
- 重试下载。
- 下载完成后的文件校验。
- 压缩包解压。
- 安装结果检测。

如果下载源提供校验和或签名，必须进行验证。

服务器未提供文件总大小时，应展示不确定进度，不得伪造百分比。

下载进度必须由实际网络传输数据驱动。

需要考虑：

- 网络中断。
- HTTP 错误。
- 磁盘空间不足。
- 文件写入失败。
- 解压失败。
- 压缩包路径穿越。
- 安装失败。
- 取消后的临时文件清理。

下载及解压过程中不得阻塞 UI。

### 8.3 Homebrew 安装与卸载

通过真正的内置终端执行 Homebrew 安装、卸载相关命令。

必须使用 PTY 和终端模拟器，而不是仅将 stdout/stderr 文本展示到普通 TextArea。

终端至少需要支持：

- 真实 Shell 进程。
- 工作目录设置。
- 环境变量设置。
- ANSI 颜色。
- UTF-8。
- 光标控制。
- Carriage Return。
- 终端内容滚动。
- 历史回滚。
- 文本选择。
- 复制粘贴。
- 键盘输入。
- Ctrl+C。
- 终端 Resize。
- 进程退出检测。
- 命令退出码。
- 安装和卸载操作结果判断。

需要确保 Homebrew 命令执行环境与用户的实际 Shell 环境兼容。

不要假设 GUI 应用可以直接继承用户 Terminal 的 PATH。

正确识别 Intel Mac 和 Apple Silicon 的 Homebrew 安装位置。

Homebrew 安装、卸载等会修改系统的操作，应由用户明确触发。

自动化测试不应擅自卸载用户已经安装的 Homebrew 软件。

### 8.4 终端组件复用

终端必须实现为独立的公共组件及后端服务，而不是 Nginx 专用功能。

未来应能够复用于：

- PHP。
- Node.js。
- Python。
- MySQL。
- Redis。
- 其他软件安装流程。
- FlyEnv 内置终端。
- 插件模块。

终端视图生命周期与 PTY 会话生命周期应明确分离。

页面切换、Dialog 关闭等行为是否结束进程，需要按照原 FlyEnv 的交互规则处理。

禁止出现隐藏终端继续运行但用户无法找回的失控任务。

### 8.5 验收标准

- 可以从实际下载源下载 Nginx 二进制文件。
- 下载过程中显示真实进度。
- 下载完成后可以正确解压及安装。
- 可以取消下载并处理失败。
- 能通过内置终端运行真实 Homebrew 命令。
- Homebrew 输出和交互表现正常。
- 安装结束后可以自动刷新版本列表。
- 卸载操作具备确认及错误处理。
- 终端不依赖 XTerm.js、WebView 或 Electron。

输出 `docs/GATE-3.md`。

## 9. Gate 4 — Nginx 模块：配置文件编辑与日志查看

### 9.1 原生代码编辑器

使用 Native Shell 官方 Editor 组件替代 Monaco Editor。

尽可能还原现有 FlyEnv 的配置文件编辑界面。

必须支持：

- 读取真实配置文件。
- 显示文件路径。
- Nginx 配置文件语法高亮。
- 行号。
- 当前行高亮。
- 文本选择。
- 复制粘贴。
- 撤销与重做。
- Tab 缩进。
- 搜索。
- 搜索替换。
- 保存。
- Ctrl+S / Cmd+S。
- 未保存状态。
- 重新加载文件。
- 外部修改冲突处理。
- 深色和浅色编辑器主题。

如果 Native Shell Editor 没有内置 Nginx 语法，调研自定义语言或语法高亮扩展接口。

优先使用框架现有能力。

不要因为缺少 Nginx 高亮就替换为 WebView + Monaco Editor。

如果确实无法实现，应明确记录为功能差距。

### 9.2 文件安全

保存配置文件时需要：

- 处理文件不存在。
- 处理权限不足。
- 尽量保持原文件编码。
- 保持 LF / CRLF 换行风格。
- 避免保存失败造成原文件损坏。
- 尽可能保留文件权限。
- 对符号链接进行正确处理。
- 处理编辑期间文件被外部修改的情况。

配置保存和 Nginx 配置检查是两个独立的操作，具体交互与原项目保持一致。

### 9.3 日志查看

完整复刻现有 Nginx 日志查看功能。

包括原项目支持的：

- Access Log。
- Error Log。
- 日志文件路径。
- 日志加载。
- 刷新。
- 实时或增量日志更新。
- 搜索。
- 清空日志。
- 复制日志。
- 自动滚动到底部。

需要正确处理：

- 日志文件不存在。
- 空日志。
- 文件持续增长。
- 日志轮转。
- 日志被截断。
- 文件权限不足。
- 大日志文件。

不要每次刷新都将整个大型日志文件重新读取到内存。

对大文件使用增量读取、分块读取或有界缓冲。

### 9.4 验收标准

- 使用真实配置文件进行编辑。
- 配置修改保存后，磁盘文件内容正确。
- Nginx 可以读取保存后的配置。
- 编辑器支持必要的快捷键和搜索。
- 中文输入法正常。
- 日志内容来自真实文件。
- Nginx 产生新日志后界面可以更新。
- 大量日志输出不影响 UI 响应。

输出 `docs/GATE-4.md`。

## 10. Gate 5 — 主题系统与国际化

### 10.1 主题系统

分析现有 FlyEnv 的主题系统并尽可能复刻。

包括：

- 浅色模式。
- 深色模式。
- 跟随系统主题（如果原项目支持）。
- 原有主题色切换功能。
- 原有主题配置持久化。

建立统一的 Design Tokens。

至少包括：

- Background。
- Surface。
- Sidebar。
- Primary。
- PrimaryHover。
- TextPrimary。
- TextSecondary。
- Border。
- Success。
- Warning。
- Danger。
- Selected。
- Hover。
- Disabled。
- FontSize。
- Radius。
- Spacing。

所有公共组件应使用统一的主题 Token。

禁止在各个业务组件中大量硬编码颜色。

主题变化后需要同步更新：

- 导航栏。
- 主内容区域。
- Switch。
- Button。
- Table。
- Dialog。
- Tooltip。
- Dropdown。
- 代码编辑器。
- 日志查看器。
- 内置终端。

如果原项目允许独立设置终端配色，则保留相应行为。

切换主题和主题色不应重启应用。

### 10.2 国际化

本次只实现：

- 简体中文：zh-CN。
- 英文：en。

尽可能复用现有 FlyEnv 的语言文件和翻译文案。

需要实现：

- 全局语言切换。
- 响应式语言更新。
- 参数插值。
- 默认语言。
- 缺失翻译回退。
- 语言设置持久化。

禁止在业务 UI 中直接硬编码中英文文案。

Rust 后端应优先返回结构化错误码及参数，由前端完成业务提示的国际化。

第三方程序的真实终端输出、日志内容和原始错误信息不需要强行翻译。

### 10.3 验收标准

- 深浅色主题正常切换。
- 主题色正常切换。
- 所有已实现页面能够响应主题变化。
- 中英文可以即时切换。
- Dialog、Tooltip、Toast、错误提示等均已国际化。
- 重启应用后主题及语言保持正确。
- 中英文切换后无明显布局异常。

输出 `docs/GATE-5.md`。

## 11. Gate 6 — 综合验证及技术选型报告

### 11.1 功能链路验证

使用新项目完成一次真实 Nginx 工作流程：

1. 启动 FlyEnv Native PoC。
2. 进入 Nginx 模块。
3. 获取可用版本。
4. 下载 Nginx 二进制文件。
5. 查看真实下载进度。
6. 完成安装。
7. 选择已安装版本。
8. 编辑配置文件。
9. 保存配置。
10. 检查 Nginx 配置。
11. 启动 Nginx。
12. 通过 HTTP 请求访问 Nginx。
13. 查看真实 Access Log。
14. 查看 Error Log。
15. 停止 Nginx。
16. 验证 Homebrew 内置终端工作流程。
17. 切换主题及语言。
18. 重启应用，验证设置持久化。

对不能安全自动执行的系统安装或卸载操作，提供明确的手动验收步骤，并标注为待人工验证。

不得将未实际执行的步骤标记为通过。

### 11.2 Rust 工程质量验证

执行适用于当前项目的：

```bash
cargo fmt --check
cargo check
cargo clippy
cargo test
```

同时执行 Native Shell 官方检查及构建命令。

例如：

```bash
nsh check
nsh run
nsh package
```

命令及参数以实际框架版本为准。

最后执行：

```bash
ohmyrust doctor --json
ohmyrust audit --json
ohmyrust gate --strict --json
ohmyrust deps --json
```

所有未通过的检查都需要分析原因。

如果是第三方依赖或框架限制，需要明确记录，不得伪造通过结果。

### 11.3 性能测试

尽可能使用同一台机器，对原 FlyEnv 和 Native PoC 进行对比测试。

测试指标：

| 指标 | 原 FlyEnv | Native PoC |
|---|---|---|
| Release 应用体积 | 实测 | 实测 |
| 冷启动耗时 | 实测 | 实测 |
| 空闲内存 | 实测 | 实测 |
| 空闲 CPU | 实测 | 实测 |
| Nginx 页面内存 | 实测 | 实测 |
| 打开编辑器后的内存 | 实测 | 实测 |
| 单个终端内存增量 | 实测 | 实测 |
| 五个终端内存增量 | 实测 | 实测 |
| 下载时 CPU | 实测 | 实测 |
| 大日志文件加载耗时 | 实测 | 实测 |
| UI 响应流畅度 | 实测 | 实测 |

性能测试应优先使用 Release 构建。

统一统计应用自身进程及其相关子进程，不包含被管理的 Nginx 服务本身。

需要注明：

- 测试设备。
- 操作系统。
- CPU 架构。
- 内存大小。
- 构建模式。
- 测试方法。
- 测试样本数量。

注意当前 PoC 只实现了 Nginx 模块，因此不能直接将完整 FlyEnv 与 PoC 的内存差异全部归因于框架差异。

没有实际测量的数据留空并说明原因，不允许估算后标记为实测。

### 11.4 跨平台验证

本次以当前开发设备为主要实际验证平台。

优先完成 macOS 实际运行验证。

Rust 后端应通过 platform adapter 区分：

- macOS。
- Windows。
- Linux。

不得将 macOS 专用实现无条件用于其他平台。

针对 Windows 和 Linux：

- 能够实际测试时进行测试。
- 无法实际测试时记录构建状态。
- 明确当前系统依赖。
- 记录需要额外实现的平台能力。

重点分析：

- Windows ConPTY。
- Windows UAC。
- Windows 进程管理。
- Linux GTK 版本依赖。
- Linux Wayland/X11。
- macOS 最低系统要求。
- 三平台终端及编辑器兼容性。

编译通过不代表功能已经实际验证。

### 11.5 动态插件机制预研

本阶段不要求完整实现 FlyEnv Plugin Marketplace。

但是需要研究 Native Shell 的：

- TSX Runtime Loading。
- 动态 Bundle。
- 签名模块。
- Native Module。
- Rust Host API。
- 插件 UI 注册方式。
- 运行时模块更新。
- Sandbox。
- Permissions。

重点回答：

1. 能否在不重新编译 FlyEnv 主应用的情况下安装新的 TSX 插件？
2. 动态插件能否创建原生 UI 页面？
3. 插件能否复用 FlyEnv 公共组件？
4. 插件能否调用 Rust Host API？
5. 插件能否使用公共终端、下载器和代码编辑器？
6. 插件能否拥有独立的后台业务逻辑？
7. Rust 原生扩展是否必须在宿主构建时编译进去？
8. 如何实现独立安装、更新、卸载及权限隔离？

不要将运行时加载 TSX 与动态加载任意 Rust 原生模块混为一谈。

根据验证结果给出后续 FlyEnv 插件架构建议。

输出 `docs/PLUGIN-FEASIBILITY.md`。

## 12. 代码质量要求

遵循 Native Shell 官方开发约定和 ohmyrust 的工程规范。

Rust 代码要求：

- 清晰的模块边界。
- 类型安全。
- 结构化错误处理。
- 不在生产路径随意使用 unwrap 或 expect。
- 不静默忽略错误。
- 不阻塞异步执行器。
- 不在持有同步锁时执行 await。
- unsafe 必须有明确的安全说明。
- Clippy 豁免必须说明原因。
- 依赖版本固定并提交 Cargo.lock。
- 第三方依赖检查许可证兼容性。
- 对外部命令使用结构化参数。
- 不将未经验证的用户输入直接拼接为 Shell 命令。

TSX 代码要求：

- 使用 Native Shell 官方响应式机制。
- 不引入不必要的 Web 前端运行时。
- 不假设浏览器 DOM API 存在。
- 组件尽可能复用。
- UI 与业务逻辑分离。
- 所有文案统一国际化。
- 所有视觉颜色统一 Token 化。
- 正确处理组件卸载及事件订阅清理。

避免为了 PoC 建立过度复杂的抽象体系。

优先保证功能真实、架构清晰、代码可维护。

## 13. 最终交付物

必须交付：

1. 完整可运行的 FlyEnv Native PoC 源码。
2. Rust 后端实现。
3. Native Shell 原生 UI。
4. 完整 Nginx 模块。
5. 原生内置终端。
6. 原生代码编辑器。
7. 主题系统。
8. 中英文国际化。
9. 自动化测试及手动测试说明。
10. 可构建的 Release 版本及适用平台的安装包或发布产物。
11. 现有 FlyEnv 与 PoC 的对比截图。
12. 技术选型分析报告。

文档至少包括：

```text
docs/
├── SOURCE-ANALYSIS.md
├── TECHNICAL-DESIGN.md
├── FEATURE-MAPPING.md
├── GATE-0.md
├── GATE-1.md
├── GATE-2.md
├── GATE-3.md
├── GATE-4.md
├── GATE-5.md
├── GATE-6.md
├── TERMINAL-FEASIBILITY.md
├── PLUGIN-FEASIBILITY.md
├── PERFORMANCE-REPORT.md
├── PLATFORM-COMPATIBILITY.md
└── FINAL-REPORT.md
```

每个 Gate 报告必须包含：

- 实现内容。
- 对应源码位置。
- 实际执行的测试。
- 测试结果。
- 已知问题。
- 技术限制。
- 与原 FlyEnv 的差异。
- 是否满足验收标准。

README 需要提供完整的：

- 环境依赖。
- 开发环境配置。
- 启动命令。
- 构建命令。
- 测试命令。
- ohmyrust 使用方式。
- 已知限制。
- 数据目录说明。

## 14. 最终技术选型结论

FINAL-REPORT.md 必须明确回答以下问题：

1. Native Shell 能否一比一还原现有 FlyEnv UI？
2. Native Shell 常用组件是否足够完善？
3. 原生终端能否真正替代 Node-PTY + XTerm.js？
4. 原生 Editor 能否替代 FlyEnv 当前使用的 Monaco Editor？
5. TSX 与 Rust 的通信是否足够稳定和高效？
6. Rust 是否适合承载 FlyEnv 现有业务逻辑？
7. 现有 FlyEnv 的插件机制是否具备迁移可行性？
8. 与 Electron 相比，实际性能收益如何？
9. macOS、Windows、Linux 分别存在什么风险？
10. 完整迁移 FlyEnv 的主要工作量和技术难点是什么？

最终给出明确的选型判断：

- GO：可以作为 FlyEnv 正式迁移方案。
- CONDITIONAL GO：解决指定阻塞项后可以采用。
- NO-GO：当前不适合作为 FlyEnv 的正式迁移方案。

结论必须基于源码、实际运行、实际测试和可复现的证据，而不是框架宣传材料。

## 15. 执行方式

按照 Gate 0 至 Gate 6 的顺序持续执行。

每完成一个 Gate：

- 执行对应检查。
- 修复发现的问题。
- 更新相关文档。
- 保存实际验证证据。
- 在条件允许时进行独立 Git Commit。
- 继续下一阶段。

不需要每完成一个阶段就暂停等待人工确认。

如果遇到技术阻塞：

1. 优先阅读官方文档。
2. 阅读框架源码。
3. 查找成熟的原生实现。
4. 创建最小复现程序。
5. 尝试合理解决方案。
6. 记录无法解决的阻塞及原因。
7. 在不掩盖阻塞的前提下继续其他独立任务。

涉及用户现有软件卸载、已有配置覆盖、管理员权限、系统安全配置修改等操作时，仍然必须取得相应授权。

**本任务的最终目标不是证明 Native Shell 一定可行，而是通过真实工程实践，判断 Native Shell 究竟是否适合作为下一代 FlyEnv 的技术底座。**

现在开始分析当前 FlyEnv 项目源码、检查 Native Shell 和 ohmyrust 环境，并执行 Gate 0，随后持续完成整个 PoC。

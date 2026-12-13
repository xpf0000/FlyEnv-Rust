# Zig

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c macOS arm64。对照 [Vue 项目列表](../evidence/macos/original/runtime-pages/original-zh-zig-list.png)、[原版下载页](../evidence/macos/original/runtime-pages/original-en-zig-static.png)、[测量和中英菜单](../evidence/macos/original/runtime-pages/README.md)。以 Zig 组件、fork/module/Zig/index.ts、Base/index.ts、util/Version.ts、module/Version/index.ts 为准。

| 编号 | 行为及去向 |
|---|---|
| ZIG1 | Module.ts、aside.vue、Index.vue 的 language 19，29 图标含 5 内边距，项目侧栏、托盘、多实例。直接映射三个标签 Zig Projects / Zig项目、服务、版本。沿用 LanguageProjects、ServiceManager 和 VersionManager，无创建页、专属编辑器或模块配置日志。 |
| ZIG2 | 用户目录、AppDir、PATH、包管理器扫描 zig，工作目录为 bin 父目录，执行 zig version，成功 stdout 保留 dev 序号及 +hash。按路径去重，版本排序，损坏行可见，失败不缓存，路径、规则与指纹失效，绑定重验。沿用 A8.6 的目录批次和环境缓存。 |
| ZIG3 | 七列、13 项菜单、双版本项目选择和独立前台运行、组和侧栏、重开、配置与日志。版本表六列、目录、选择、备注、PATH 和别名，无额外变量。运行中禁止删绑定，退出清理。MCP 仅允许版本与安装能力，工具链本身无服务启停，随 MCP 包联验。 |
| ZIG4 | Static 首项，官网 https://ziglang.org/download/。原版请求 api.one-env.com/api/version/fetch，app zig、os mac、arch arm。正式和开发版可见，缓存 zig-版本.tar.xz，降一层取 zig 和 lib，保留原执行位。沿用 managed_zip 的受管根、原子发布和校验，按官方 download/index.json 核对同版本、架构、URL 与 SHA-256，禁止目录逃逸，原版 binXattrFix 容错按原生受管提取结果核实。验证下载、取消、失败、缓存复用、安装后即时扫描、卸载和重启。 |
| ZIG5 | Homebrew zig 和 @数字点，MacPorts 仅 ^zig$、Zig programming language、/opt/local/bin/zig。安装勾选、命令和受管 PTY 沿用原版来源。PortQuery 新增精确名称约束，避免 zigNN 并回归 Perl 与 Erlang。系统安装不直接删，不接管第三方软件构建。 |

82e3603d、9c877902 添加 Zig，36e08db5 引入公共语言项目，5cd69a6d 调整 Helper，c9264299 明确空配置日志。沿用 043533fa^ 已删 bin-version-cache-test、version-manager-online-cache-test、version-manager-static-installed-sync-test 适用断言。原版未见单独 Zig 测试。版本下载归模块 transfer，终态成功、失败或取消后释放临时目录和锁。项目命令归项目 ID，包管理器任务归管理器终端，互不代替。旧 AppDir 和新版私有目录的兼容验收独立记账。

Version.ts 对段取 parseInt，例如 0.18.0-dev.1708+99ab0934a 排序键为 0.18.0.1708，显示、缓存和项目绑定保留原值。来源 POST、30 秒、沿用代理，下载 GET。名称 Zig-版本。损坏包缓存不能阻断重新下载，缓存命中重查实际 bin，失败不清空其他行。额外摘要校验为新版增强，官方只作校验，目录严格取原版服务。

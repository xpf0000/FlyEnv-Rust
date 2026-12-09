# 工程架构验收报告

**架构结论为 CONDITIONAL。Native Shell + Rust 全产品选型维持 CONDITIONAL GO。** 已交付可运行的 macOS arm64 工程，Nginx 完整切片与 Redis 最小切片均走同一个 Shell、领域控制器和 Rust 应用运行时。ohmyrust 全树 strict 对生成 runner 仍返回 2。跨平台、特权服务与不可信插件的产品化条件保留。[回归与证据](REGRESSION-REPORT.md)

## 1. 继承的设计

以原版的 AppModules、Module.ts、ServiceManager、VersionManager、Conf、Log、后台 Base 和长任务 Controller 为蓝本。模块持有领域状态和私有策略，视图绑定命令与状态，真实的进程/任务由后台裁决。NSH 响应式 TSX、Native Editor/Terminal 和 Rust worker 承担原 Vue、Electron IPC、NodePTY 和 fork 的对应职责。QuickJS 应用使用显式注册，与原版自动发现机制获得相同的模块隔离。[原版文件与六条真实业务链](LEGACY-MAPPING.md)

## 2. 实际目录与依赖

```text
App.tsx → app/Composition → modules/{Nginx,Setup}
           app/layout + Router → core/AppModules
modules/* → components/{ServiceManager,VersionManager,Conf,Log,Terminal}
          → core/Module + bridge/ModuleClient

ext/flyenv-native → application → modules/{nginx,redis}
                                → core / module-api / platform / shared / terminal
modules/{nginx,redis} → core / module-api / platform / shared
core → module-api / terminal / platform / shared
module-api → shared
```

正式 TSX registry 保留 Redis 导航占位，独立验收窗口注册真实 Redis。Rust 组合根在显式设置 `FLYENV_ARCH_REDIS=1` 时才注册该 provider。module-api 的文件/进度 DTO 在 A4 已被公共业务层消费。PTY 与平台进程分别管理交互会话和服务子进程。通用配置与日志合在 core/files，沿用同一套路径校验。[依赖门禁](../../scripts/check-architecture.py)

## 3. Nginx 职责与源码迁移

| 原 PoC | 现在的业务所有者 | 公共实现 |
|---|---|---|
| src/FlyEnv.tsx | modules/Nginx/{Module,Index}、modules/Setup | app 的 Bootstrap/Router/Lifecycle/layout、core/AppModules |
| src/NginxService.tsx、store.ts | Nginx/{Store,ServiceProvider,Api} | ServiceManager、ModuleInstalledItem |
| src/Versions.tsx | Nginx/{VersionProvider,Terminal} | VersionManager、ModuleStaticItem、HomebrewController |
| src/Files.tsx | Nginx/{CommonFields,Files} 持有 http 指令表和 access/error 选择 | Conf、Log、DocumentController |
| src/Terminal.tsx | 模块注册任务标题与操作 | Terminal 的 Provider、Session、Sessions 和原生 Terminal 视图 |
| crates/nginx/{archive,download,github} | modules/nginx 选择发布源、校验策略、布局和可执行文件身份 | shared/archive、core/download 负责传输、校验、进度、取消及暂存发布 |
| crates/nginx/{scan,service,files} | modules/nginx 选择目录、识别版本、配置检查、参数与就绪 | platform/process、core/service、core/files |
| ext/flyenv-native/{lib,settings} | application 的组装/路由/设置、Nginx 自有版本偏好 | shared 的持久化、平台路径、extension 的回调与高亮 |

## 4. 第二个服务的接入成本

新增 Rust Redis provider、前端模块及验收入口，改动 Cargo 成员/依赖锁和唯一的 Rust 组装位置。两个实际服务在一个窗口并行，彼此使用独立配置、日志、版本选择、PID 和会话。验收暴露出原 shell provider 的可选参数缺少模块作用域，A6 在既有 shell 请求中透传可选 module，使两种模块可安全复用相同会话键。PTY 打开/关闭期间的锁也作了收窄，并有独立并发测试。以上改动适用于任意模块。AppShell、Sidebar、Router、公共服务控件没有 Redis 分支。真实 Redis 没有重新实现下载、解包、文件读写或 PTY。[Redis 接入清单与实测](SECOND-MODULE-VALIDATION.md)

## 5. 操作与资源生命周期

模块的 InstalledController 防止重叠启停、校验过期状态查询。静态版本 controller 保留跨页的进度订阅，终态后释放。Homebrew controller 持有确认、任务身份、退出码、刷新结果与重试。DocumentController 持有按 revision 保存的快照和草稿。Rust 的 AppContext 按数据根协调众模块关停；服务子进程由监督管道、传输 worker 由取消通道、PTY 由 TerminalManager 管理。取消退出发生在停止之前，停止失败可重试。[操作契约与边界测试](GATE-A3.md)

## 6. 实测范围

macOS 上已验证真实 Nginx、Redis 并行服务、包发布与卸载、动态设置、原生编辑和 PTY，记录新旧截图及运行时结果。Homebrew 对系统安装状态的修改未执行。真实输入法文本与字符拖选有证据，候选窗口定位和系统剪贴板往返仍未验收。[回归矩阵](REGRESSION-REPORT.md)

## 7. 数据兼容与安全

继续使用原应用 ID、版本、数据根、settings.json、nginx-preferences.json 和 Nginx 的实例/包目录。保留原路由并支持旧空参数与过期日志游标。原下载必须通过发布源策略与内容校验，压缩包/暂存/原子发布、符号链接和进程所有权限制仍有回归断言。新注册操作增加 unknown_module、unsupported_capability、closed 等明确错误。Redis 验收根内只允许受限配置和非特权回环端口，不读写用户的 Redis 数据。[后台兼容性回归](evidence/A5/nginx/application-workflow.txt)

## 8. 工具与质量门

NSH 0.8.1、Rust stable 1.100.1、ohmyrust 0.2.1，实际执行 Cargo fmt/check/Clippy/test、NSH check/AppKit 套件、真实包查询、架构门禁及其负例。门禁检查生产 Cargo/TS 依赖和注册能力，生产清单还通过实际 bridge 比对。ohmyrust strict 的生成代码警告独立于手写源和 Cargo 检查。[最终执行清单](evidence/A6/commands.jsonl)

## 9. 同功能切片性能

基线与结果按构建模式分别比较。Release 使用同机同应用标识测量首窗、RSS/CPU、编辑与空闲/大日志。AppKit 开发宿主另测 0/1/5 个 PTY 和页面切换。表格、原始数据与限制见[回归报告](REGRESSION-REPORT.md)。

## 10. 后续范围

Windows ConPTY、进程树/UAC、文件占用与 Linux GTK/glibc、Wayland/X11 需要实机验证。macOS 的 Helper、Developer ID、公证和可信第三方插件尚需独立的身份、权限、签名和资源回收方案。未迁移模块继续按原映射显示；下一模块从实际原版源码和操作契约开始。[新增模块手册](ADDING-A-MODULE.md) · [Helper 与插件边界](HELPER-AND-PLUGINS.md)

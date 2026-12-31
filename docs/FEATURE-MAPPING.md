# FlyEnv 原生迁移对照

对照本机 FlyEnv 提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。原项目路径均相对于该仓库。下列「入口」指本项目源码。验证结果由各 Gate 报告记录。

## 当前源码入口

### 服务治理

原版页面来自 `src/render/components/` 下的同名目录。五项通过[原生注册表](../src/core/AppModules.ts)进入[版本和服务页](../src/components/VersionManager/ManagedService.tsx)。[独立前审](v1/reviews/governance-pre.md)与[验收记录](v1/evidence/macos/service-governance/README.md)覆盖服务、版本、文件、日志及启动组、托盘和 MCP。

| 原版 fork 目录 | 新版页面 | Rust 实现 | 关键行为 |
|---|---|---|---|
| `Consul` | [Consul](../src/modules/Consul/Module.tsx) | [consul](../crates/modules/consul/src/) | [主版本 JSON 和成员数据、共享日志、Web、三种安装来源](v1/modules/consul.md) |
| `ETCD` | [Etcd](../src/modules/Etcd/Module.tsx) | [etcd](../crates/modules/etcd/src/) | [共享 YAML、单独的输出与错误页、成员身份和 KV](v1/modules/etcd.md) |
| `Rnacos` | [R-Nacos](../src/modules/Rnacos/Module.tsx) | [rnacos](../crates/modules/rnacos/src/) | [env 启动、旧 conf 控制台端口、三组监听和分版日志](v1/modules/rnacos.md) |
| `Temporal` | [Temporal](../src/modules/Temporal/Module.tsx) | [temporal](../crates/modules/temporal/src/) | [Server 与 UI 配置、四路日志、双库、命名空间和独立 UI](v1/modules/temporal.md) |
| `TemporalCli` | [Temporal CLI](../src/modules/TemporalCli/Module.tsx) | [开发服务器参数](../crates/modules/temporal/src/runtime_config.rs) | [分版 conf、start-dev、CLI 私有库和内置 Web](v1/modules/temporal.md) |

原版目录位于 `src/fork/module/`。两个 Temporal 入口可同时运行，各自保存所选程序。共用代码按发行类型分派。各平台的执行范围见 [macOS](v1/evidence/macos/service-governance/README.md)、[Linux](v1/evidence/linux/service-governance.md) 和 [Windows](v1/evidence/windows/service-governance.md)。

### 其他入口

[语言和运行时](v1/modules/language-runtime.md)按原版 language 组对照 16 个正式入口，PHP 与 PHP-FPM 由原工作包负责。共用 [LanguageProjects](../src/components/LanguageProjects/Module.tsx) 和 [Rust 项目实现](../crates/core/src/language_projects/mod.rs)，独立行为由各模块提供。Java 的 Maven 仍在第四页，Gradle 只有服务和版本。见[原版清单与补审](v1/reviews/language-runtime-parity-pre.md)及[实机复现](v1/evidence/macos/language-runtime/README.md)。

原版 `src/render/components/Setup/{Index,Common}.vue` 对应 [通用设置](../src/modules/Setup/General/Index.tsx)、[页签布局](../src/modules/Setup/Layout.tsx)、[语言与偏好](../src/store/Preferences.ts)和 [Rust 设置](../crates/application/src/settings.rs)。启动自动检查见 [AutoUpdate](../src/app/AutoUpdate.ts)，启动隐藏与托盘见 [Tray](../src/app/Tray.ts)，工具、助手见[浮动按钮](../src/app/FloatingActions.tsx)。[18 个正反验收项](v1/modules/settings-base.md) 记录了发布源、平台和原生旧入口差异。

原版 `src/render/App.vue`、`src/fork/module/Host/index.ts` 的启动写入对应 [桌面初始化](../src/app/Composition.ts) 和 [站点发布](../crates/modules/hosts/src/split_dns.rs)。`src/render/components/Host/Hosts.vue` 对应 [系统 Hosts](../src/modules/Hosts/SystemHosts.tsx)。站点 [FlyEnv DNS](../src/modules/Hosts/SiteDns.tsx) 的定位操作经 [Rust 校验规则](../crates/modules/hosts/src/split_dns/resolver.rs) 后在访达选中实际文件。见[用户指定差异和回归](v1/modules/hosts-startup-editor-dns.md)。

原版 `src/render/components/Setup/FlyEnvHelper`、`WindowsElevationMethod`、`components/FlyEnvHelper` 与 `src/render/store/helper.ts` 对应[设置、授权和终端](../src/components/FlyEnvHelper/)。原版 `src/main/core/AppHelper.ts`、`src/shared/Sudo.ts` 和 `src/helper-go` 对应 [Unix 安装与检查](../crates/application/src/helper.rs)、[Windows 权限选择](../crates/application/src/windows_privilege.rs)、[平台适配](../crates/platform/src/)和[常驻程序](../helper-go/)。各模块在各自的操作入口申请权限。见[逐项迁移与未验范围](v1/modules/helper.md)及 [macOS](v1/evidence/macos/helper.md)、[Linux](v1/evidence/linux/helper.md)、[Windows](v1/evidence/windows/helper.md) 记录。

原版 `src/render/components/Tools/SSLMake/Index.vue` 对应 [SSL证书工具](../src/modules/Tools/SSLMake.tsx) 和 [本地签发](../crates/modules/tools/src/ssl.rs)。[macOS 验收](v1/modules/sslmake.md)

| 第一轮 PoC 位置 | 当前实现 |
|---|---|
| `src/FlyEnv.tsx`、`src/navigation.ts` | [应用组合根](../src/app/Composition.ts)、[壳层和布局](../src/app/AppShell.tsx)、[模块注册](../src/core/AppModules.ts) |
| `src/NginxService.tsx`、`src/store.ts` | [公共服务表](../src/components/ServiceManager/Index.tsx)、[Nginx provider](../src/modules/Nginx/ServiceProvider.ts)、[Nginx Store](../src/modules/Nginx/Store.ts)、[通知](../src/core/Notification.ts) |
| `src/Versions.tsx`、`src/Terminal.tsx` | [版本页](../src/components/VersionManager/Index.tsx)、[模块版本 provider](../src/modules/Nginx/VersionProvider.ts)、[终端会话](../src/components/Terminal/Sessions.ts) |
| `src/Files.tsx` | [公共 Conf](../src/components/Conf/index.tsx)、[公共 Log](../src/components/Log/index.tsx)、[Nginx 文件和标签](../src/modules/Nginx/Files.tsx) |
| `src/ui.tsx`、`src/icons.ts`、`src/theme.json`、`src/i18n.ts` | [公共控件](../src/components/UI/index.ts)、[图标](../src/components/UI/icons.ts)、[主题](../src/theme/index.ts)、[词典](../src/lang/index.ts) |
| `src/bridge.ts` 和 native extension 的软件路由 | [模块 client](../src/bridge/ModuleClient.ts)、[宿主适配](../ext/flyenv-native/src/lib.rs)、[应用协议](../crates/application/src/routes.rs) |
| `crates/nginx/src/` 中的进程、下载、归档和文件逻辑 | [软件策略](../crates/modules/nginx/src/module.rs)、[公共服务](../crates/core/src/service.rs)、[下载](../crates/core/src/download/mod.rs)、[归档](../crates/shared/src/archive.rs)、[文件](../crates/core/src/files.rs) |
| `ext/flyenv-native/src/settings.rs` | [应用设置](../crates/application/src/settings.rs)、[Nginx 偏好](../crates/modules/nginx/src/preferences.rs)、[原子持久化](../crates/shared/src/preferences.rs) |

## 第一轮 PoC 对照

下表中的 PoC 路径与行为说明记录第一轮验收时的实现。当前复测使用[开发手册](DEVELOPMENT.md)中的命令。

| 用户操作 | 原 FlyEnv | PoC 入口与边界 |
| --- | --- | --- |
| 窗口、侧栏、折叠、分类及设置 | `src/render/App.vue`、`components/Native/TitleBar.vue`、`components/Aside/Index.vue`、`core/type.ts`、`core/AppModules.ts` | `App.tsx`、`src/FlyEnv.tsx`、`src/navigation.ts`。71 个内置模块按平台筛选和原分组排序，17 个分类，低于 960 pt 时折叠。其他模块在点击后显示未迁移说明。原用户的自定义分组、插件、模块显隐设置均未导入。 |
| 模块和程序图标 | `src/render/svg/`、`build/icons/` | `assets/icons/`、`assets/flyenv.png`、`src/icons.ts`。由原生 Image 读取打包资源。 |
| Nginx 五个页面 | `src/render/components/Nginx/Index.vue`、`Module.ts`、`aside.vue` | `src/FlyEnv.tsx`、`src/ui.tsx`。依次为服务、版本、配置、错误日志、日志。最后一项读取 access.log。 |
| 已安装版本、目录、备注、当前版本 | `components/ServiceManager/index.vue`、`components/ServiceManager/EXT/`、`src/fork/module/Nginx/index.ts` | `src/NginxService.tsx`、`src/store.ts`、`crates/nginx/src/scan.rs`。用户自选目录、版本备注和当前二进制路径保存在验证版目录。详情可查看二进制文件、安装目录、配置和日志路径。 |
| Nginx 启动、停止、重启、配置检查 | `components/ServiceManager/setup.ts`、`core/ASide.ts`、`components/Aside/ServiceSwitch.vue`、`src/fork/module/Nginx/index.ts` | `src/store.ts`、`src/ui.tsx`、`crates/nginx/src/service.rs`。侧栏和表格使用同一状态；只控制独立前缀下的进程。保留 PID 和程序诊断。 |
| 版本查询、二进制下载与卸载 | `components/VersionManager/index.vue`、`static/index.vue`、`static/setup.ts`、`src/fork/module/Nginx/index.ts` | `src/Versions.tsx`、`ext/flyenv-native/src/lib.rs`、`crates/nginx/src/download.rs`、`archive.rs`。源于真实目录 API；下载、取消、重试、安装结果和卸载经 Rust。Rust 通过 watchDownload 推送有变化的传输快照。 |
| Homebrew 操作及交互终端 | `components/VersionManager/brew/PackageTerminal.vue`、`Controller.ts`、`src/fork/module/Nginx/index.ts` | `src/Versions.tsx`、`src/Terminal.tsx`、`crates/terminal/`。用户确认后在可见终端执行受限的软件包动作，支持隐藏及重新连接。MacPorts 的独立安装/卸载页面未迁移。 |
| 源码与常用配置 | `components/Nginx/Config.vue`、`components/Conf/index.vue`、`common.vue` | `src/Files.tsx`、`ext/flyenv-native/src/highlight.rs`、`crates/nginx/src/files.rs`。Editor 的受控草稿独立于已保存版本；原文件修订号用于冲突检查。常用设置为原九种指令的 http 块直接子项，其余内容使用源码编辑。 |
| 错误日志和访问日志 | `components/Nginx/Logs.vue`、`components/Log/index.vue`、`tool.vue` | `src/Files.tsx`、`crates/nginx/src/files.rs`。显示文件路径；按游标增量读取，支持跟随、搜索、复制、刷新、确认清空；只读 Editor 负责显示和选择。 |
| 主题、语言、活动记录 | `src/render/util/Theme.ts`、`components/Setup/{Theme,LangSet}/`、`src/render/style/`、`src/lang/{en,zh}/` | `src/theme.json`、`src/preferences.ts`、`src/i18n.ts`、`src/FlyEnv.tsx`、`ext/flyenv-native/src/settings.rs`。系统、亮色、暗色和中英文即时更新；后端错误码本地化并附带程序诊断。 |
| UI 通信 | `src/render/util/IPC.ts`、Electron main、fork 消息处理 | `src/bridge.ts` → `flyenv-native` → Rust worker / subscriber。渲染侧不启动系统进程。 |

除显式的 `src/` 路径外，表中 `components/` 及 `core/` 均位于原项目 `src/render/`。当前 PoC 仅复刻内置模块注册表，原运行实例中可见的第三方模块（例如 frp）需经后续插件架构单独集成。

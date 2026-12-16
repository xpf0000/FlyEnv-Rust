# CLIProxyAPI macOS 源码迁移清单

原版 c39c72d 的 src/render/components/CliProxyAPI 与 src/fork/module/CliProxyAPI/index.ts。按 Vue 层级转写，共享控件沿用公共入口，截图核验同态。

- Module.ts、aside.vue。ai 排序 1，28px 内距 3，隐藏、路由、运行色和独立服务开关、组与托盘。Index.vue 中 mt-3 分段后 main-block，服务、版本管理、配置文件、环境变量、日志，checkVersion 和页签记忆。对应 043533fa ai-coding-group-test。
- ServiceManager 版本表、目录和版本行操作。macOS 扫描 cli-proxy-api 与 cliproxyapi，去重，--help 的 Version: 后 2–5 段数字，保留失败、排序与指纹缓存。任一运行时工具区左距 10 的绿色 20px http 图标，点击从 YAML 顶层 port 读值，缺省 8317，固定 http://127.0.0.1:端口/management.html。
- VersionManager 只接 Static 与 Homebrew cliproxyapi，GitHub router-for-me/CLIProxyAPI/releases。原列表 CLIProxyAPI-版本，缓存 cliproxyapi-版本.tgz，app/cliproxyapi/版本/cli-proxy-api，安装状态与解包后 macOS 属性处理。无额外构建。
- Config.vue、Env.vue 共用 Conf，源码模式，YAML 和 INI，basic.html 与 storage/git.html。各自文件缺失才 initConfig。启动也初始化，缺 config.yaml 时以当前语言模板同时写 config.default.yaml，已有时不补默认。恢复取当前语言静态模板。独立补 cliproxyapi.env，按原注释默认内容。衔接保存、冲突、导入导出和运行重启。
- 启动逐行 trim 后跳过空行及 #，首个等号切分，键值不再 trim，保留引号、后续等号，末项覆盖，同步环境。-config 配置绝对路径，500ms 检查，现监管器处理停止、退出及日志。043533fa service-spawn-smoke 用 6.9.45，隔离实测只用已有可执行文件、回环和临时目录。
- Logs.vue 默认 out 与 error 切换、工具栏，当前版本去空格，缺版本空。c9264299 两日志和 config/config.default/env 枚举，494c7bfa 运行语言。区分 MCP 声明和公共业务待验。

## 实现和证据

CPA1–11 按[独立源码清单](../reviews/cliproxyapi-pre.md)和[发行包核验](../reviews/cliproxyapi-static-pre.md)执行。src/modules/CliProxyAPI 直接按五个页签转写。Rust provider 使用现有 macOS 搜索布局、验证安装身份、登录环境、公共包管理器、受管发布与服务监管。版本名和可执行名分别绑定，官方包在临时目录验证摘要、成员、架构及版本再发布。当前平台下载校验和受管目录沿用现有机制，未执行全局属性清除。下载由模块拥有，卸载前复验安装收据，退出关闭传输并回收进程。配置和环境按目标绑定 revision，分别维护草稿。

见[后审](../reviews/cliproxyapi-post.md)和[实测](../evidence/macos/cliproxyapi.md)。未把 MCP 消费端或真实 Homebrew 变更计入通过。

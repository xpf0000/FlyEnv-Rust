# 本地插件清单只读复核

macOS arm64，以用户临时数据根验证 `plugins.catalog`。原版源码固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。整个包没有安装 Marketplace 依赖或启动插件、系统服务。

- `python3 tests/parity/verify-original-plugin-catalog.py /absolute/path/to/FlyEnv` 从固定提交逐字节提取 13 个插件清单，并核对两种入口路径确实存在于该提交。测试数据根的入口使用哨兵文本，显式用私有安装记录读正式 AppContext 路由。13 个全部按本机平台、架构或能力状态报告，所有条目的 executable 均为 false。固定原版另外的 mailpit-example 只有目录记录，没有对应源码包清单。
- `cargo test --locked -p flyenv-application --test plugin_catalog` 覆盖新根保持空、原版两套目录、激活版本与旧版本、缺失和加密身份、同内容多路径、原始字节变化、缺少许可的 v1 升级、不可信调用参数、宿主保留名、文件与父目录别名、损坏的安装表、错误根及冲突的 MCP 路由。三个私有流程通过；上条专用夹具另行通过。
- 原版的 `plugins/tests/plugin-startup.test.ts` 与 `plugins/tests/plugin-mcp-manifest.test.ts` 按名称选取冷启迁移许可、v2 重开、坏库/缺库、API 1/2、错误工具声明及无法解析的 JSON Schema 引用，七项通过。用例只读项目的既有测试依赖；写入位于原版测试创建的临时根。新版对任何专属执行能力均不发放运行权限。
- `cargo clippy --locked -p flyenv-application --test plugin_catalog -- -D warnings`、Wire 与架构门禁验证应用集成。原版两种安装状态、密钥绑定与文件名均保留，但只读路径不会迁移旧版记录、解密系统凭据或读取插件入口源码。真实账号许可、系统密钥链、Windows、Linux 实机与正常设置页不在本次 macOS 证据内。

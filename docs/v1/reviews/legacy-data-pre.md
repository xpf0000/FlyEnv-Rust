# 旧版设置与服务数据的目录边界

以固定原版 `c39c72d` 的 `src/main/index.ts`、`src/main/utils/RunPath.ts`、`src/main/core/ConfigManager.ts` 和 `src/main/utils/ServerPath.ts` 为准。设置与服务根由不同函数决定。历史 `05a55a2f` 增加了 `FLYENV_DATA_ROOT`，固定实现中它覆盖服务运行根。`96a8f0bf` 的 Helper 硬化以及目录恢复分支另有明确的权限、签名和可用性错误。

| 数据 | 原版身份及兼容入口 |
| --- | --- |
| 应用偏好 | `ConfigManager` 从 Electron `userData` 读写 `user.json`。默认包含各服务当前发行、扫描目录、显示设置及引导状态。生产 macOS 和 Windows 安装版在应用数据下存在旧 `PhpWebStudy` 时设置 `userData`、`sessionData` 到旧位置。Windows 便携版将这两个路径设到便携根的 `FlyEnv-Data`。 |
| 服务与站点 | 服务运行根有 `server` 和 `app`。前者含模块目录及 `server/host.json`，后者是已安装包候选。macOS 按 `userData` 上两级寻找 `PhpWebStudy`，否则选择 `FlyEnv`。Windows 便携版可优先使用 `PhpWebStudy-Data`，此时偏好与服务数据来自不同目录。Windows 安装版还检查上一级旧布局，Linux 从 `userData` 的父目录选择 `FlyEnv`。 |
| 生成物及权限 | `server/cache` 是缓存，站点的 `vhost/*.conf` 与日志从站点登记生成。原版 `MakeServerDir` 在选定运行根生成模块目录，Windows 在权限不足时可能向 Helper 请求恢复。副本检查需确认路径、文件身份和现有服务归属，保留旧版的普通用户目录、特权资源及凭证边界。 |

在 macOS 用临时目录执行原版入口和运行根函数。全新目录、只有旧设置根、旧与新运行根并存、`FLYENV_DATA_ROOT` 显式覆盖均通过，设置文件的测试内容逐字不变。Windows 便携和两个安装目录层级使用 Windows 路径语义及隔离的文件存在条件复放。Linux 分支同样验证默认和显式运行根。这次执行覆盖固定源码的路径选择，Windows 和 Linux 启动仍待实机。

```sh
node tests/parity/verify-original-data-roots.cjs ../FlyEnv
```

固定原版 Helper 源码另通过 3 项测试。macOS 用临时目录核对 0755、0775、0777 及附加 ACL 的目录可访问，普通文件和不存在的目录被拒绝。Go 的 Windows 夹具验证目录和 SID 以编码参数传入，恢复脚本置入可继承的权限。Linux 的原版 `scripts/linux-helper-directory-test.ts` 在 macOS 用模拟 Linux `stat` 跑过 10 个分支，保留已存在目录的模式和所有者，并验证新目录模式与链接拒绝。三组测试均在普通用户的临时目录执行，系统 Helper 的安装与真实授权继续验收。

新版在 `crates/platform/src/paths.rs` 使用独立的 `FlyEnv-Native-PoC` 数据目录和绝对 `FLYENV_POC_HOME`。`crates/platform/src/discovery.rs` 将 `FLYENV_DATA_ROOT` 与各系统的旧位置用于发现已安装程序。普通 Site 页已复跑固定旧格式的 PHP 站点，解析真实 PHP-FPM 8.3.32，核对 FrankenPHP 对 Caddy 端口的继承、取消后的字节、单次保存及显式清除旧 PHP 字段。独立许可证入口只处理用户选定的旧配置文件。[站点兼容证据](caddy-franken-sites-post.md) · [许可证迁移证据](../evidence/macos/license-legacy-import.md)

完整副本迁移继续验收设置与服务根分别选择、导入预览、字段合并、目录并存、重复执行、部分失败和显式回滚。数据库与站点的用户文件、证书私钥、运行锁、缓存和失效安装需要各自确认所有权及用途。迁移前置独立审查待进行。

# macOS 原版插件目录与已有搜索安装

2026-12-31，macOS arm64。FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `5ec12a2dc5c313ba37e784bd0a81e39db5c18389`。核对[前审](../../reviews/plugin-desktop-pre.md)与[独立后审](../../reviews/plugin-desktop-post.md)中的 E1 至 E4。此项验证正常启动和已有安装的读取，服务启动另验。

## 复现和结果

初次预览同时指定了临时的 `FLYENV_POC_HOME` 和 `FLYENV_DATA_ROOT`。空根里没有旧安装。撤掉这两项测试覆盖后，原有扫描器找到了六个内置版本。旧 Electron 仍占用浏览器数据库时两个来源均为 busy。用户同意后正常退出旧版并重开，两个来源变为 complete。临时 HOME 的反例同样在起点通过内置六行，但等待 `nav-opensearch` 超时。

|检查项|实际结果|
|---|---|
|E1、E2 正式入口|默认用户目录和全局根各自优先已有 PhpWebStudy。安装列表看到 Elasticsearch 9.4.4、Meilisearch 1.51.0、Typesense 30.2 和 29.1、ZincSearch 0.4.10 和 0.4.5。|
|E3 工作目录|Meilisearch 显示原 `server/meilisearch/1.51`。保留已有目录选择和原版存储占用保护。|
|E4 原插件|用户授权后由应用按正常流程校验 v2 安装，原 OpenSearch 0.1.1 恢复到搜索分类，服务页找到 Homebrew 3.9.0。未通过脚本提取钥匙串内容。|
|数据观察|复查安装文件、主配置、插件登记、清单、安装身份的文件元数据及 hosts。抽查项未变。首启状态写入 desktop-storage，另观察到 user.json 在预览期间有更新。未把用户文件、凭据、日志或实际窗口截图纳入仓库。|

`Catalog` 在正式桌面实例的生命周期内选定一个根。原版安装包、状态、身份和专用 worker 数据同属 RunPath。仅旧 Rust 用户配置中存在安装材料时沿用该处。空的 plugins 子目录不能改变选择。已绑定目录被替换或离线、状态无法读取、凭据损坏或系统拒绝时不覆盖、不重签、不回退拼接。服务模块、版本偏好和原有数据库仍由各自的用户配置或 server 路径管理。第一次显式安装或添加源才可准备不存在的插件根。过期的停用和卸载动作在停服前重新检查登记，磁盘提交前再次核实。

兼容性按 [Electron safeStorage](https://www.electronjs.org/docs/latest/api/safe-storage)、[Electron 39.8.10 的应用身份](https://github.com/electron/electron/blob/v39.8.10/shell/browser/electron_browser_main_parts.cc#L499-L502)和 [Chromium macOS 实现](https://github.com/chromium/chromium/blob/142.0.7444.235/components/os_crypt/sync/os_crypt_mac.mm)核对。[系统查询](https://developer.apple.com/documentation/security/secitemcopymatching%28_%3A_%3A%29)限当前账户的正常默认根，按需读取 FlyEnv 原有身份，拒绝则保持不可用。未增加网络服务或授权回退。测试覆盖合成值、缓存失效、拒绝、目录替换和原始清单字节变化。

## 可重跑检查

先构建开发 worker，按[开发手册](../../../DEVELOPMENT.md)设置临时配置与数据根。以下操作中的正式默认路径用临时 HOME 模拟。两个发布包和原始清单来自相邻固定检出。

```sh
export FLYENV_TEST_WORKER_BIN="$PWD/target/debug/flyenv-plugin-worker"
export FLYENV_PLUGIN_WORKER_BIN="$FLYENV_TEST_WORKER_BIN"
export FLYENV_TEST_MEMORY_ARCHIVE="$PWD/../FlyEnv/dist/plugins-release/ai-memory-0.1.5.flyenv-plugin"
export FLYENV_TEST_SHORTCUTS_ARCHIVE="$PWD/../FlyEnv/dist/plugins-release/command-shortcuts-0.1.3.flyenv-plugin"
cargo test --locked --offline -p flyenv-application --lib -- --test-threads=2 --include-ignored plugins:: licensing::market_flow::marketplace_install_reinstall_upgrade_and_uninstall
cargo test --locked --offline -p flyenv-application --test node_npmrc --test plugin_catalog --test desktop_data --test runtime_cache --test search_engines -- --test-threads=2
cargo test --locked --offline -p flyenv-application --lib -- --include-ignored --test-threads=1 licensing::market_flow::approved_memory_package_and_host_lifecycle licensing::market_flow::approved_shortcuts_package_and_host_lifecycle
python3 -B tests/parity/verify-original-plugin-catalog.py ../FlyEnv
python3 -B tests/ui/verify-existing-search.py --screenshots-dir "$(mktemp -d)"
python3 -B scripts/check-architecture.py --runtime
nsh check
```

本轮插件及市场 73 项通过，五个集成套件通过，两个真实包隔离生命周期通过，13 份原版清单通过。集成套件中的原版清单另跑，未在此批重跑完整 Electron 项目夹具、在线目录和四份发行包。UI 两次正常启动各七行，另两次分别模拟凭据无法读取及丢失登记，两种失败均保留旧文件与内置模块。架构运行检查及 NSH 通过。临时安装只用版本探针和受控清单，正式开发宿主另测原账户。未验证签名发行版、Intel、Windows、Linux、v1 许可补录或自选根的系统保护身份。

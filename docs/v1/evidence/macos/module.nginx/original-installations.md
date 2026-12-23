# 原版静态安装兼容性 · macOS arm64 · 2026-12-24

本轮从 Rust `acbbfddc` 开始，兼容改动见 `9b6fae8d`。用户明确新版直接替换原版，原版下载的模块沿用原有管理入口。本结论取代 alignment.md 里无收据就显示 Unmanaged 的旧约定。用户也明确不要求专门模拟确认后替换文件，卸载沿用现有确认和删除流程。

## 原版依据

FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `src/fork/module/Nginx/index.ts` 第 336–338 行用 AppDir 下的版本目录和 sbin/nginx 判断安装。原版 `src/render/components/VersionManager/static/index.vue` 经 ModuleStaticItem、staticVersionDel、delDialog 进入定位目录或强制删除流程。原版安装不生成 Rust 安装收据。

同类路径见 `src/fork/module/Node/index.ts` 第 92、186 行、`plugins/frp-shared/service.ts` 和 `plugins/kafka/fork/Kafka/index.ts` 第 392–429 行。

## 实现与范围

- 正常窗口使用原版全局路径选择结果。版本页识别 `app/nginx-版本/sbin/nginx`，显示卸载，取消保留目录，输入 Force Delete 并确认后刷新为安装。扫描不会给原版安装补写收据。
- Node.js 识别 `app/nodejs/v版本/bin/node`。若原版 `env/node` 仍指向此版本，保留绑定保护。切换新版内部选择不会改写该链接。
- FRPC、FRPS 识别 `app/组件名/版本/组件名`。Kafka 同时识别 `app/kafka/版本` 和 `app/static-kafka-版本`。模块声明自身目录结构，卸载使用当前扫描到的对应目录。
- 私有测试目录保留原有收据要求。外部 PATH、Homebrew 及其他根下的同版本不因此获得静态包删除权限。没有修改实际安装、用户环境链接或系统服务。

## 本轮验证

- `python3 -B tests/ui/verify-nginx-legacy.py <临时截图目录> --catalog` 通过。临时 HOME 同时有 PhpWebStudy 和 FlyEnv，测试在选中根放入真实 Nginx 二进制副本。[静态列表](original-static.png)显示卸载，取消保留文件且未写入收据，确认后恢复安装按钮，另一根、隔离副本和配置保留。默认配置、编辑草稿、服务启停和两种实时日志一并通过。
- 已连接正常调试窗口执行只读断言，Nginx 1.28.0、1.27.4 两行均有可用的 Uninstall 按钮。实际版本未执行卸载。
- `cargo test --locked -p flyenv-application --test flyenv_versions` 通过。临时目录验证 Node.js 原版 bin 绑定与解绑、FRPC、FRPS、Kafka 两套布局及新目录为空时回退。使用测试可执行文件和本地目录缓存，未执行其他模块的在线安装。`cargo test --locked -p flyenv-application --test node_versions offline_inventory_and_preferences` 通过。
- `cargo test --locked -p flyenv-nginx -p flyenv-core -p flyenv-frp -p flyenv-kafka -p flyenv-node --lib` 通过 178 项，按原设置忽略 3 项。同范围 Clippy 的 lib 和 tests 使用 -D warnings 通过。ohmyrust doctor、deps、audit 成功，audit 全仓 0 错误、212 警告。
- `nsh check`、`python3 scripts/check-architecture.py`、`nsh test tests/ui/StaticVersions.test.tsx --target macos` 通过。Windows、Linux 与发行包未在本轮验证。

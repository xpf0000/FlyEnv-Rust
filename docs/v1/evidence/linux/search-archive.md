# Linux arm64 的搜索引擎归档与桥接

2026-12-31。对照原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，本次补丁起点为 `f5d163d0f1827661e7b18fb748efb83af014d992`。范围见[前审](../../reviews/search-linux-archive-pre.md)和[Elasticsearch 后审](../../reviews/search-elasticsearch-post.md)。macOS 旧版数据、插件和界面另见[桌面实测](../macos/search-preview.md)。

## 复现与修复

起点的 Linux arm64 构建在 `flyenv-elasticsearch` 报 E0432。模块按 Unix 注册，带有 JDK 许可链接的解包函数却只在 macOS 导出。现在共享层按 Unix 编译该函数。发行地址、缓存、下载所有权及取消条件保持原样。归档测试用临时目录构造包，经过正式提取、验证、发布与回收流程。检查安装入口、JDK 相对许可链接和可执行位。错误目标、缺少源文件、硬链接三种包都不能留下安装或暂存树。

修复首次编译错误后还暴露了几个跨平台问题。插件进程比较文件修改状态时，无损容纳 Linux arm64 的无符号纳秒和 macOS 的有符号纳秒。磁盘格式不变。跨平台命令环境测试继续验证 Windows 离线路径，PHP 的 serde_json 仅补作测试依赖。桥接样本按正式模块的平台条件创建。Linux 仍不注册 macOS 专用工厂。

## 执行环境与结果

在 macOS arm64 用 Rust 1.100.1、独立目标目录和本地交叉编译工具构建。采用 Linux arm64 的头文件和库。以下检查从本仓根目录运行并通过。

```sh
cargo check --offline --locked --target aarch64-unknown-linux-gnu --workspace --all-targets --keep-going
```

用 `cargo test --no-run` 为同一目标生成测试程序。通过仓库的 `tests/parity/verify-helper-linux.py` 内存盘和 vfkit 启动 Debian 13 arm64，内核 `6.12.117+deb13-cloud-arm64`。来宾没有共享磁盘和外部网络。UID 1000，独立 HOME 和临时数据根。下表为最终一轮实跑，共通过 101 项。可在有本地依赖的原生 Linux arm64 环境执行下方对应命令。

| 测试 | 通过 | 说明 |
| --- | ---: | --- |
| 共享层 | 11 | 另有 1 项需要已校验的 Go 官方包 |
| Elasticsearch | 5 | 含上述归档正反例 |
| Meilisearch | 6 | 含版本和工作目录 |
| Typesense | 16 | 另有 1 项需要提供原版索引 |
| 搜索桥接 | 1 | 直接调用公开入口，独立于站点等模块 |
| 命令环境和 Windows 离线路径 | 8 | 仅运行指定测试 |
| PHP | 5 | Linux 编译到的库测试 |
| 插件进程 | 49 | 含记录和文件身份检查 |

```sh
export FLYENV_POC_HOME="$(mktemp -d)"
export FLYENV_DATA_ROOT="$(mktemp -d)"
cargo test --locked --offline -p flyenv-shared -p flyenv-elasticsearch -p flyenv-meilisearch -p flyenv-typesense -p flyenv-php --lib
cargo test --locked --offline -p flyenv-application --test wire -- search::registered_search_routes --exact
cargo test --locked --offline -p flyenv-application --lib -- command_env:: existing_and_offline_windows_path_choices_are_display_only
cargo test --locked --offline -p flyenv-plugin-worker --bins
```

独立搜索测试与完整合约共用同一套样本，使用临时可执行文件和正式 `AppContext`。核对 Elasticsearch 的扫描、选择和开发配置，Meilisearch 的目录与日志目标，Typesense 的标志读取和写回。三者均校验本地版本、下载状态、取消和无效参数。macOS 还检查 ZincSearch 的配置和面板入口。未在 Linux 验证线上下载、真实 JVM、用户索引或桌面。

Linux 不筛选的 `cargo test --locked -p flyenv-application --test wire` 另有失败。搜索用例通过，`serialize_bridge_contracts` 在 `wire/hosts.rs` 请求 `hosts.ext.siteQr` 时返回 `method`。该路由只注册于 macOS 和 Windows。后续应按平台核对站点样本和各模块实际提供的能力，保留现有断言。

## macOS 回归

在隔离数据目录执行应用库测试，204 项通过，16 项默认跳过。搜索集成测试、完整桥接和独立搜索请求通过。`python3 -B scripts/check-wire.py --self-test` 匹配 104 个类型和 666 个方法。`nsh check`、架构自检与运行时检查通过。五个搜索目标、Node、Go、Java 分别运行 `python3 -B scripts/check-migration.py --target <ID> --self-test`，每个目标均通过 56 项自检及行为检查。全库仍有[起点已有的验收缺项](../macos/search-preview.md)。

整理归档测试夹具的文件错误处理后，Linux 与 macOS 再跑 Elasticsearch 库测试，分别通过 5 和 6 项。`cargo clippy --locked -p flyenv-elasticsearch --all-targets --no-deps -- -D warnings` 通过。应用桥接测试仍有既有的 `wire/ai_cli.rs` 借用警告。对比起点的 374 条双向记录，失败名单保持原有的 130 条。`ohmyrust audit` 仍报告 87 个错误、271 个警告。与首次预览前比较，新增 42 条警告均来自 `.nsh/` 生成内容。

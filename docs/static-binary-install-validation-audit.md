# 模块静态二进制下载安装校验差异

本次对照基于 FlyEnv-Rust `57b69a1f` 和原版 FlyEnv `c39c72df`。原版公共安装流程尝试解包已有缓存，随后可按版本条目的 URL 下载并解包，以目标程序是否存在更新安装状态。Node.js 默认安装、PHP 双包安装和部分插件各有专用入口。本文记录生产下载、缓存复用和安装发布路径的源码差异。本次仅核对源码，未执行下载安装。 [原版公共安装入口](../../FlyEnv/src/fork/module/Base/index.ts#L755) · [原版 Node.js](../../FlyEnv/src/fork/module/Node/index.ts#L178) · [原版 PHP](../../FlyEnv/src/fork/module/Php/index.ts#L515)

## 公共代码

| 文件 | 原版公共流程之外的校验 |
| --- | --- |
| [crates/core/src/download/managed_zip.rs](../crates/core/src/download/managed_zip.rs#L388) | 下载和缓存命中时比对发行摘要或验证签名。解包后调用模块自己的 `verify`，随后生成安装凭据。 |
| [crates/core/src/download/http.rs](../crates/core/src/download/http.rs#L120) | 检查空响应、下载大小上限和长度一致性。有预期摘要时比对 SHA-256 或 SHA-512。 |
| [crates/core/src/download/github_release.rs](../crates/core/src/download/github_release.rs#L231) | 核对 GitHub 发行标签、资产名和下载地址，读取资产摘要或发行方的校验清单。 |

## 模块源码

| 模块 | 新增校验 | 文件 |
| --- | --- | --- |
| Bun、Deno | 核对 GitHub 发布资产的 SHA-256。 | [js-runtime/src/releases.rs](../crates/modules/js-runtime/src/releases.rs#L60) |
| Caddy | 读取发行校验清单并核对 SHA-512。 | [caddy/src/releases.rs](../crates/modules/caddy/src/releases.rs#L63) |
| ClickHouse | 核对 GitHub 发布资产的 SHA-256。 | [clickhouse/src/releases.rs](../crates/modules/clickhouse/src/releases.rs#L55) |
| CLIProxyAPI | 核对 GitHub 发布资产的 SHA-256。 | [cliproxyapi/src/releases.rs](../crates/modules/cliproxyapi/src/releases.rs#L72) |
| Cloudflared | 核对 GitHub 发布资产的 SHA-256。 | [cloudflared/src/releases.rs](../crates/modules/cloudflared/src/releases.rs#L61) |
| Composer | 获取 PHAR 的 `.sig`，使用内置公钥验证 RSA/SHA-384 签名。 | [composer/src/releases.rs](../crates/modules/composer/src/releases.rs#L77) · `composer/src/releases/tags.der.b64` |
| Consul | 读取官方 `SHA256SUMS` 并检查匹配 ZIP 的摘要。 | [consul/src/packages.rs](../crates/modules/consul/src/packages.rs#L213) |
| etcd | 读取发行 `SHA256SUMS`，并和 GitHub 资产上声明的摘要交叉核对。 | [etcd/src/releases.rs](../crates/modules/etcd/src/releases.rs#L209) |
| Flutter | 从官方 SDK 发行元数据取得对应归档的 SHA-256。 | [interpreters/src/flutter_release.rs](../crates/modules/interpreters/src/flutter_release.rs#L215) |
| Go | 从官方目录取得归档 SHA-256，并在下载时比对。 | [golang/src/releases.rs](../crates/modules/golang/src/releases.rs#L18) · [golang/src/static_packages.rs](../crates/modules/golang/src/static_packages.rs#L245) |
| Gradle | 获取发行包同名 `.sha256` 文件并比对。 | [gradle/src/distributions.rs](../crates/modules/gradle/src/distributions.rs#L42) |
| Kafka | 读取 Apache 发布的 `.tgz.sha512`。解包后检查脚本和 JAR，并对受管发行目录记录文件身份。 | [kafka/src/releases.rs](../crates/modules/kafka/src/releases.rs#L113) · [kafka/src/releases/tree.rs](../crates/modules/kafka/src/releases/tree.rs#L8) |
| Mailpit | 核对 GitHub 发布资产的 SHA-256。 | [mailpit/src/releases.rs](../crates/modules/mailpit/src/releases.rs#L61) |
| MinIO | 核对 PGSTY GitHub 发布资产的 SHA-256。 | [minio/src/releases.rs](../crates/modules/minio/src/releases.rs#L61) |
| MkCert | 使用内置历史摘要或 GitHub 资产摘要核对下载字节。 | [mkcert/src/releases.rs](../crates/modules/mkcert/src/releases.rs#L75) |
| Neo4j | 获取发行包同名 `.sha256` 文件并比对。 | [neo4j/src/releases.rs](../crates/modules/neo4j/src/releases.rs#L46) |
| .NET | 从微软发行元数据按 SDK 版本和目标平台取得 SHA-512。 | [interpreters/src/dotnet_release.rs](../crates/modules/interpreters/src/dotnet_release.rs#L193) |
| Nginx | 检查发行来源、GitHub 资产摘要和解包后二进制报告的版本。Windows ZIP 分支另验 `.asc` 签名。 | [nginx/src/download.rs](../crates/modules/nginx/src/download.rs#L244) · `nginx/src/github.rs` · `nginx/src/legacy-release-sha256.txt` |
| Node.js | FlyEnv 默认安装分支读取 `SHASUMS256.txt` 并核对对应归档。 | [node/src/versions/dist.rs](../crates/modules/node/src/versions/dist.rs#L156) |
| Numa | 核对 GitHub 发布资产的 SHA-256。 | [numa/src/releases.rs](../crates/modules/numa/src/releases.rs#L55) |
| Ollama | 核对 GitHub 发布资产的 SHA-256。 | [ollama/src/releases.rs](../crates/modules/ollama/src/releases.rs#L55) |
| PHP | 分别为 FPM 和 CLI 归档生成本地 `.sha256`，复用缓存时重算比对，并把摘要写入安装凭据。 | [php/src/releases/install.rs](../crates/modules/php/src/releases/install.rs#L24) · [php/src/releases/ownership.rs](../crates/modules/php/src/releases/ownership.rs#L22) |
| Qdrant | 核对 GitHub 发布资产的 SHA-256。 | [qdrant/src/releases.rs](../crates/modules/qdrant/src/releases.rs#L43) |
| r-nacos | 核对 GitHub 发布资产的 SHA-256。 | [rnacos/src/releases.rs](../crates/modules/rnacos/src/releases.rs#L47) |
| RoadRunner | 使用内置历史摘要或 GitHub 资产摘要。 | [interpreters/src/roadrunner_release.rs](../crates/modules/interpreters/src/roadrunner_release.rs#L68) |
| Rust | 获取官方发行包同名 `.sha256` 文件并比对。 | [interpreters/src/rust_release.rs](../crates/modules/interpreters/src/rust_release.rs#L109) |
| RustFS | 核对 GitHub 发布资产的 SHA-256。 | [rustfs/src/releases.rs](../crates/modules/rustfs/src/releases.rs#L59) |
| Swoole CLI | 使用内置历史摘要或 GitHub 资产摘要。 | [interpreters/src/swoole_release.rs](../crates/modules/interpreters/src/swoole_release.rs#L178) · `interpreters/src/swoole-sha256.txt` |
| Temporal Server、Temporal CLI | 两条下载安装路径均核对 GitHub 发布资产的 SHA-256。 | [temporal/src/releases.rs](../crates/modules/temporal/src/releases.rs#L109) |
| Zig | 从官方下载索引取得对应版本、平台和归档的 SHA-256。 | [interpreters/src/zig_release.rs](../crates/modules/interpreters/src/zig_release.rs#L142) |
| ZincSearch | 核对 GitHub 资产摘要，部分版本读取 `checksums.txt`。 | [zincsearch/src/releases.rs](../crates/modules/zincsearch/src/releases.rs#L74) |

## 随模块下载的面板

| 资产 | 新增校验 | 文件 |
| --- | --- | --- |
| ClickHouse Web UI | 核对 GitHub 资产摘要。 | [clickhouse/src/panel_release.rs](../crates/modules/clickhouse/src/panel_release.rs#L91) |
| Temporal UI | 核对 GitHub 资产摘要。 | [temporal/src/panel_release.rs](../crates/modules/temporal/src/panel_release.rs#L104) |
| Qdrant Dashboard | 比对内置 SHA-256，覆盖新下载和已有缓存。 | [qdrant/src/web_ui.rs](../crates/modules/qdrant/src/web_ui.rs#L15) |

## 原版已有发行包校验的模块

| 模块 | 原版行为 | 新增差异与文件 |
| --- | --- | --- |
| FRP | 发行元数据提供大小或 SHA-256 时，下载后比对。 [原版 frp-shared/service.ts](../../FlyEnv/plugins/frp-shared/service.ts#L246) | 重验 FRPC、FRPS 共用的归档缓存。发行元数据缺失摘要时，按同一发行已观测的摘要检查后续下载一致性。 [frp/src/releases/archive.rs](../crates/modules/frp/src/releases/archive.rs#L188) |
| NTP Server | 复用缓存和新下载时均比对 GitHub 发行包 SHA-256。 [原版 ntp-server/fork/index.ts](../../FlyEnv/plugins/ntp-server/fork/index.ts#L198) | 记录并复核安装后随包资源的指纹。 [ntp-server/src/releases.rs](../crates/modules/ntp-server/src/releases.rs#L156) |
| llama.cpp | 发布资产带 SHA-256 时校验运行时归档。 [原版 llamacpp/fork/runtime.ts](../../FlyEnv/plugins/llamacpp/fork/runtime.ts#L192) | 校验稳定版 `nightly-tag.txt` 指针并要求对应构建提供摘要，复用持久归档缓存时核对大小和摘要。 `runtime/github/promotion.rs` · [runtime/archive.rs](../plugins/llama-cpp/fork/src/runtime/archive.rs#L58) |

## 处理结果

- 普通静态包直接复用缓存或从版本条目 URL 下载，不再获取发行摘要、校验清单或签名，也不强制空响应、下载大小和声明长度检查。缓存经过解包和模块原有安装检查，失败时删除同一缓存项并重下一次。
- 普通模块不再在安装后执行新增的版本、Mach-O 架构、次要脚本或 JAR 检查。ClickHouse、Temporal Server 和 Temporal CLI 保留原版已有的强制版本探测；Temporal UI 保留探测但忽略失败。MinIO 和 RustFS 保留原版 `--version` 成功执行要求，但不额外要求报告字符串等于所选版本。Flutter 的 Git 初始化、Swoole 的运行时文件生成及 etcd 的辅助命令权限设置继续执行。Kafka 保留 CDN 优先、网络失败后切换归档站的下载顺序。
- Node.js 不再读取 `SHASUMS256.txt`，PHP 双包不再生成或检查 `.sha256`，Nginx 不再读取 GitHub/历史摘要或校验 `.asc`，Go 不再使用官方目录摘要。安装凭据不再保存普通归档摘要，既有含摘要凭据仍可读取。
- ClickHouse Web UI、Temporal UI 和 Qdrant Dashboard 不再比对资产摘要。Qdrant 面板安装失败仍不撤销服务器安装。
- FRP 保留新下载的大小和已有 SHA-256 校验，但 FRPC/FRPS 各自下载，不共享持久缓存或观测摘要。NTP Server 保留缓存和新下载的 SHA-256、大小限制及随包资源卸载保护。llama.cpp 保留新下载的大小和可选 SHA-256，移除稳定版到 nightly 的提升流程及持久归档缓存。
- 安装凭据中的 URL、目录身份和可执行文件指纹，Kafka/NTP 的卸载变更保护，普通文件/链接检查，安全解包和私有暂存发布均保留。

### 验证

- macOS arm64、Rust 1.100.1：`cargo check --workspace --all-targets --locked` 通过；本次修改的 70 个 Rust 文件通过 rustfmt 检查。受影响的 30 个模块包通过 Clippy `-D warnings`；llama.cpp 单独检查时对既有的 `int_plus_one`、`collapsible_if`、`filter_map_bool_then`、`manual_unwrap_or` 四类 lint 作了豁免。
- `python3 scripts/check-architecture.py`、`python3 scripts/check-architecture.py --self-test` 通过；`python3 scripts/check-migration.py --self-test` 的 27 项检查通过；`git diff --check` 通过。
- 使用 Rust 1.100.1 的 `rustc` 和 `rustdoc` 运行 `cargo test --workspace --locked`，全部测试结果均为 `0 failed`，包括 doctest。测试明确跳过 `node_manager_sessions` 和 `nginx_and_redis_package_rows_share_the_mutation_gate_and_keep_exact_targets`：前者会从系统 nvm 加载需要 `tr`、`sed`、`awk` 的脚本，后者会读取系统 Homebrew 而非测试夹具，均属于系统工具泄漏。
- 未执行各模块的真实联网下载安装，也未执行其他平台的实机验收。

# 搜索服务启动与单次错误提示

2026-12-31，macOS arm64。[前审](../../reviews/search-compat-pre.md)基线为原版 c39c72df 和 Rust 5ec12a2d 加[旧目录兼容改动](plugin-desktop.md)。由用户图 6 的 Typesense 30.2 及图 7 的 Homebrew OpenSearch 3.9.0 复现。真实桌面只核对路径、安装行和已有索引证据。实启、异常、清空、写配置、建索引和文档查询均使用可丢弃目录。

## S1 · Typesense

原先以非空目录必须带 .flyenv-release 为条件，旧版从未写过这份文件。导致正式原目录虽已识别安装，在端口检查前就报 Existing index has no verified release ownership。真实旧目录用安装证据测试只读核对，本机 30.2 可以通过且测试前后均无标记。保留原 INI、API 密钥、数据和日志位置。

1. 仅在 macOS 原版 server/typesense 的私有根内，对缺少标记的非空索引核实引擎自身最后一次完整启动和退出。版本、同一主线程打开 db 和 meta 的完整路径、开始监听及退出必须一致。较新的残缺启动不得回退到旧记录。已有标记优先，拒绝跨发行版、外部硬链接、软链和冲突。
2. 核对两个 RocksDB 的 CURRENT、有效 MANIFEST、IDENTITY 和 Raft 的 log、meta、snapshot，拒绝空状态目录。MANIFEST 结束时仍可能被刷写，比较创建时刻。启动会从状态重建 db，因此只在交接前固定原 db 身份，启动后继续验证索引目录、meta/IDENTITY 和状态目录。
3. 两款实测发行版会从 Raft URI 中去掉空格。若仅最后一段带空格，例如 nested/custom index，db 和 meta 仍在原处，state 在同级 customindex 里。要求同次会话的后台线程重开原 db，按次序记录三条 storage.h 路径变换和 raft_meta.cpp 实际加载目录。两根须为唯一配对，旁目录只含 state。存在同名冲突、需变换祖先或旁目录身份不明时保留保护。空目录不可取得已有旁目录，已有版本标记也不能跳过私有树和唯一性检查。
4. 检查、占端口、启动退出、取消、版本不符、认证失败或缺少任一监听均不预写旧索引标记。启动时确认受管 PID 拥有两路监听、健康及认证版本正确，并再次核对目录。只在成功交接时于原数据目录独占建立标准发行标记，同版可以清空日志后重开。标记只保存版本，不持久化 inode。用户的旧库未做真实启动和写入。
5. 首次接续和已标记的分离布局在运行期间持有目录、状态目录及 meta/IDENTITY 句柄。同路径的检查、停旧服务前、下一次启动与恢复前都重新比对。隔离实测两版各两次，服务运行中把同级目录替换为结构和权限合规、含同一 state 的同名目录，重启被拒，原 PID 继续持有 API 和 peering 监听，原文档仍能查询。显式停止不需要目录复核。停止并放弃恢复方案后释放句柄。单元测试另覆盖只换 state 或以相同字节重建 meta/IDENTITY。

```sh
OUT="$(mktemp -d)"
export FLYENV_POC_HOME="$OUT/home" FLYENV_DATA_ROOT="$OUT/root"
APP="$HOME/Library/PhpWebStudy/app"
A="$APP/typesense/30.2/typesense-server"
B="$APP/typesense/29.1/typesense-server"
cargo test --locked --offline -p flyenv-typesense -p flyenv-opensearch
FLYENV_TEST_TYPESENSE_BINS="$A:$B" cargo test --locked --offline -p flyenv-application --test typesense_service -- --include-ignored --test-threads=1
python3 -B tests/ui/verify-typesense-legacy.py --server "$A" "$B" --screenshots-dir "$OUT/typesense"
```

隔离窗口中，30.2、29.1 各按默认目录和带空格的分离布局测试。每种组合分别从服务行、侧栏接续，共 8 次通过原文档读回。服务行另测清空日志后保存配置，4 次均成功重启且能读回文档。分离布局另做上面的 4 次运行中目录替换反例。

只读复核原版默认布局时，将 DATA 设为 server/typesense 的直属数据子目录、VERSION 设为最后写入的发行版。此专用测试从上一级查找 log/typesense.log，不会启停服务，不接受已有标记。嵌套目录由上面的隔离窗口测试覆盖，正式入口按原版服务根定位日志。

```sh
FLYENV_TEST_TYPESENSE_LEGACY_DATA="$DATA" FLYENV_TEST_TYPESENSE_LEGACY_VERSION="$VERSION" cargo test --offline --locked -p flyenv-typesense --lib -- --exact --ignored plan::legacy::tests::installed_legacy_index_evidence
```

## S2 · OpenSearch

在带 Application Support 的隔离目录复现与图 7 相同的 Java 类名错误。系统发行包的 bin/opensearch 把 JvmOptionsParser 的输出按空白展开，导致 java.io.tmpdir 后半段成了类名。保留原 wrapper、HOME、数据、配置和 PID 路径，只在存在分词或通配风险时为版本探测和启动创建独立 0700 临时目录，核实上级权限。探测结束、失败、正常停止时由持有者回收。原版 no-jdk 的弃用警告不决定启动结果。

使用原版 0.1.1 本地插件包和已安装的 3.9.0 引擎、配套 Dashboards。隔离宿主验证实际响应、同版面板、PID 所属和停止，临时目录数为 0 → 1 → 0。系统 Homebrew node@22 缺 libsimdjson.34.dylib，面板联调用本机 fnm 的 v22.23.2 作为夹具输入，未修改系统依赖。这个限制影响面板验证环境，与图 7 JVM 报错分开。

```sh
export FLYENV_TEST_OPENSEARCH_ARCHIVE="$(cd ../FlyEnv && pwd)/dist/plugins-release/opensearch-0.1.1.flyenv-plugin"
export FLYENV_TEST_WORKER_BIN="$PWD/target/debug/flyenv-plugin-worker"
export FLYENV_TEST_OPENSEARCH_NODE22="$HOME/Library/Application Support/fnm/node-versions/v22.23.2/installation/bin/node"
cargo test --offline --locked -p flyenv-application --lib -- --ignored --exact licensing::market_flow::opensearch_flow::approved_opensearch_package_and_host_lifecycle --nocapture
```

## S3 · 错误提示

服务表的轮询先拿到退出状态，命令稍后才携带完整诊断返回。两条路径各自显示了同一次错误。现在由窗口负责的生命周期请求等待终态，将已提示错误和当次服务代次关联。旧轮询迟到时重新查询。保留原始诊断、后续独立退出、同文案新一代故障、没有窗口处理器的错误和失去安装行后的停止入口。OpenSearch 开发模式确认重启沿用专属消息形式。

```sh
node --experimental-transform-types tests/ui/verify-version-preference-selection.mjs
node --experimental-transform-types --test tests/architecture/config-restarts.mjs
node --test tests/architecture/opensearch.cjs
python3 -B tests/ui/verify-opensearch-plugin.py --startup-error --screenshots-dir "$OUT/error"
```

隔离的 OpenSearch 启动器分别从服务行、侧栏返回同一段测试诊断。两次均验证[顶部错误提示](search-controls/opensearch-failure.png)完整显示，悬停 3.2 秒经过轮询后仍然只有一条，服务表底部无第二份错误，启动按钮已恢复。延迟轮询和下一代服务退出由状态测试单独覆盖。OpenSearch 的 14 个独立断言另核对启停与设置保存的契约。

## S4 · 其他引擎

Elasticsearch 9.4.4 的隔离测试程序先用 cargo test --no-run 编译，再以带空格的 TMPDIR 运行，验证 HTTPS、认证、写入、停止及重开后查询，无需改动它的 JVM 逻辑。Meilisearch 和 ZincSearch 的临时端口和实启见[面板检查](file-tools-and-panels.md)。

```sh
bin="$(cargo test --locked --offline -p flyenv-application --test elasticsearch_service --no-run --message-format=json | python3 -c 'import sys,json; print([v["executable"] for v in map(json.loads,sys.stdin) if v.get("executable") and v["target"]["name"]=="elasticsearch_service"][-1])')"
mkdir -p "$OUT/Application Support/PhpWebStudy"
FLYENV_TEST_ELASTICSEARCH_BINS="$APP/elasticsearch/v9.4.4/bin/elasticsearch" TMPDIR="$OUT/Application Support/PhpWebStudy" "$bin" --exact --ignored selected_distributions_keep_their_tls_realm_and_reopen_their_own_indexes
```

未验收 Intel、Linux、Windows、签名发行版或无法核实最后写入者的索引。未对用户的现有服务做端口、密钥或依赖修改。

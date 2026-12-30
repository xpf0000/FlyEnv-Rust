# 桌面旧目录与浏览器数据验证

2026-12-30，macOS 15.0.1 arm64，原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加起始工作区。见[逐文件摘要](changes.tsv)、[原版调用点与取舍](../../../modules/desktop-storage.md)和[独立前审](../../../reviews/desktop-storage-pre.md)。所有写入验证均针对临时数据。原版安装和真实用户数据库保持原状。

## desktop.G01 和 desktop.G05

以原版 RunPath、ServerPath、HostFile 及窗口生产入口作为依据。运行以下流程。测试通过子进程更改 HOME，在应用构造前设置环境并核对两次打开。原站点编码测试用固定提交的真实读写器生成测试站点。

```sh
work="$(mktemp -d)"
mkdir -p "$work/old-sites"
NODE_PATH="$PWD/../FlyEnv/node_modules" node tests/parity/legacy-sites/OriginalHostFile.mjs "$PWD/../FlyEnv" "$work/old-sites"
FLYENV_LEGACY_SITE_ENCRYPTED="$work/old-sites/generated-host.json" FLYENV_DATA_ROOT="$work/unused" cargo test --locked --offline -p flyenv-application --test desktop_data -- --nocapture
```

- 46 个目录和站点场景通过。U 与 R 独立选择，覆盖两代名称共存、各自仅旧名、全新目录、覆盖参数、显式隔离、损坏和链接。核对主题、侧栏、语言、搜索目录、当前版本、Node 工具和 MCP 记录。保存后未识别字段仍在，其他 profile 未产生文件。
- 站点覆盖禁用、空、损坏、链接或硬链接、重复、超限、并行替换、已存在原生站点、旧版编码、绑定后的来源替换。旧版 Nginx 配置按 ID 与名称查找。覆盖活动 include、同名歧义、跨站混合、端口及地址、独立 rewrite、共享主重写、手写配置、park、重定向、外部证书、编辑和失败回滚。先复现重复生成和误改风险，再验证原件和冲突文件保持不变。未写系统 hosts，未切换本机 DNS。
- 访达场景复测时先确保测试应用无法连接真实 Helper、读取其密钥或写入系统 hosts 和 resolver。此次仅对 NSH 应用进程使用上述沙盒限制，再在隔离环境中执行 `python3 -B tests/ui/verify-site-startup-helper.py --screenshots-dir "$work/site" --finder`。测试脚本只检查访达是否选中指定的现有文件。启用、默认、禁用、空、忽略、隐藏、未初始化 7 组通过。真实规则选中与缺失规则报错分开核对。系统 hosts 和 resolver 测试文件的身份、修改时间与内容未变化。没有接受安装或修改授权。
- 测试输入与产物由 `crates/application/tests/desktop_data.rs` 和子目录定义。加密站点由旧版实现产生，原版读回对照通过。没有从用户文件生成测试材料。

## desktop.G02、desktop.G03 和 desktop.G04

[逐键来源](keys.tsv)列出 53 个固定键和 1 个按模块生成的键。行号均对应固定原版提交，可用 `git -C ../FlyEnv show c39c72df:src/render/util/Storage.ts` 与表中的定义文件交叉核对。Direct 为 localForage 原始值，Async 经 StorageGetAsync 解包。旧 localStorage 分 Text、Json、Timed 三类，分别按字符串、调用方 JSON 和带过期时间的 StorageGet 读取。备用 localForage 驱动使用同一套键及 `localforage/` 前缀。旧版读取与工具缓存的覆盖边界见[首启规则](../../../modules/desktop-storage.md)。

```sh
python3 -B tests/parity/desktop-storage/run.py
python3 -B tests/ui/verify-runtime-appdir.py --desktop-storage --locked-storage --screenshots-dir "$work/upgrade"
node --experimental-transform-types --test tests/architecture/helper-messages.mjs
nsh check
nsh test tests/core/DesktopNotes.test.tsx --target macos
```

`Fixture.cjs` 在独立 HOME 运行 Electron 39.8.10 的本地文档，加载旧版 Storage.ts 和 localForage 1.10.0 等真实写入逻辑。输入的路径、服务和配置由测试构造。测试逐文件比较两套浏览器存储的内容和身份。读取前后快照一致。使用真实 Electron 是生成验收数据的开发步骤，发行程序不依赖它。

| 通过的 25 个场景 | 验证项 |
| --- | --- |
| inventory | 逐行核对固定原版的键名、文件和行号。用 Electron 写入 53 个固定键及动态项目键，正式启动后验证全部分项终态，抽查 JSON、字符串、整数、异步封装的解码及文件权限。 |
| log、table | 同一组数据经写入日志或压缩表读取。含多字节键值、结构化对象、外置大值、其他库、对象仓库、删除和覆盖。 |
| corrupt、redirect、redirect-root、locked、manifest-cut、missing-wal、oversize | 损坏、截断、丢失、跳转、占用和超限。禁止修复或改写源。独立来源仍能处理，依赖项延后，下一次成功后再记录。 |
| fallback、fallback-db、fallback-locked、empty | 验证确实缺失库、仅其他库、先占用后释放、存在但空的主仓库。有效删除不能被旧 localStorage 备用值复活。 |
| existing、partial、partial-note、bad-shapes | 已有列表包括空值优先。损坏单项不能抹去已成功写入的不同模块。单独重试失败目标，保留重启前用户的修改。 |
| directories、defaults | 核对服务路径显示、现存默认目录、数据库与目录身份、固定配置、来源替换、已有 Native 选择、目录重新确认与 SQL 保护。不得向未确认旧数据写新数据库。 |
| llama、llama-invalid、llama-expired、llama-v1、llama-unknown | 校验 V1、V2、过期、未知或无效设置，模型真实文件与插件启用条件。首启不得批准模型或代替用户开启插件。 |

Tomcat 对应[专项决定](../../../approvals/module.tomcat-discovery.json)与[预览导入用例](../tomcat-discovery.md)。初次反例能复现旧 `startup.sh` 选中同路径和版本的 `catalina.sh`，并覆盖精确备注。修正后，`log` 和 `table` 均只保留精确备注，旧键原样保存在私有文件里。启动组仍按安装路径找到对应安装。`directories` 扫描前后均无旧首选。`defaults` 另放一套相同版本并预存为本地首选，两套有效时仍保留本地首选、旧目录和原始 user.json。两例显式选择后，保存及重开都使用 `catalina.sh`。另在 JDK 21 和 Tomcat 10.1.63 下运行 `cargo test --offline --locked -p flyenv-application --test tomcat_import -- --ignored --nocapture`，1 项通过。

另用两次 `FLYENV_IDB_FIXTURE` 和 `cargo test --offline --locked -p flyenv-application --lib desktop_storage:: -- --include-ignored` 分别读取日志和表，每次 8 项通过。覆盖 origin 与记录删除边界，含直接业务值碰巧自带 data 属性的情况。原测试目录有专用前缀，临时数据由测试调用者创建。

用单独进程锁住合成资料的 IndexedDB。修改前[中文页显示英文](before-bun-locked.png)，修改后[启动组首屏](startup-locked.png)与 [Bun 项目](bun-locked.png)均提示退出占用数据的 FlyEnv 并重新打开新版。检查启动组新增不可用、原选择未变、没有创建空表、状态为 busy。释放锁后再次启动，新增按钮恢复可用，占用提示消失。36 项桥接消息测试通过，含两种语言、同码不同文、异码同文、无需安装 Helper 与 134 诊断保留。

解锁后真实窗口从合成的旧资料首次成功读取，三个 Bun 安装、[迁移项目](bun-projects.png)、[版本备注](bun-note.png)、站点项目类型和 [Node 配置](../language-runtime/app-dir/native-node-npmrc.png)可见。1.2.23 选中、1.3.14 未选中由无障碍属性断言复核，截图只用于核对备注与列表。同一目录再打开，保留原生文件的后续修改，状态与源文件哈希符合预期。安装行与原版对照另见[语言与运行时](../language-runtime/app-dir/checks.md)。NSH 单元检查另覆盖别名、Java 短版本、Windows 路径及跨安装反例。旧版环境勾和命令绑定的复测见[同状态对照](../language-runtime/app-dir/checks.md)。

## 发行包与窗口复测

用同一份工作区的独立副本、独立构建目录、Python 3.12.12 和本机工具链运行 `sh scripts/package-macos-compact.sh "$out"`。比对工作区与打包输入的 3,416 个文件，含应用入口、Rust、TSX、插件、合约、打包脚本、测试和 Cargo 锁文件，内容一致。系统 Python 3.9 在首次打包时不支持原脚本的一处参数写法。重试仅为该构建选用 3.12，没有改系统 Python。

本机 arm64 ZIP 的 SHA-256 为 `80e48b3bf5efbb760c7c119148f1db848f22f4feeeb8580cd1fd718e6fbe82cf`。解压后 `codesign --verify --deep --strict` 通过，签名为 ad hoc。用 `otool -L` 检查主程序，未引用 Homebrew、MacPorts、/usr/local 或构建用户目录下的动态库。未做公证或替换已安装的程序。

用 `tests/parity/desktop-storage/Fixture.cjs` 的 `window` 场景生成三套临时 HOME。分别设置 HOME、CFFIXED_USER_HOME 和 ZDOTDIR，清除 FLYENV_POC_HOME 及 FLYENV_DATA_ROOT。测试进程限制访问真实配置、服务目录和 Helper，禁写系统文件和包管理目录。由独立子进程直接运行解压后应用的主程序，按 PID 核对 1200 × 800 可见窗口。以下九次启动通过。

| 用户目录与运行目录 | 启动顺序和检查 |
| --- | --- |
| PhpWebStudy、PhpWebStudy | 首启得到项目、版本备注、当前安装和站点页签。修改项目后再次启动，新内容和完成标记均未改写。 |
| PhpWebStudy、PhpWebStudy | 用 fcntl 独占 IndexedDB 的 LOCK，启动后项目延后，localStorage 独立完成。释放后启动补读项目，第三次启动保留编辑。 |
| FlyEnv、PhpWebStudy | 两个库同时上锁时不创建项目和页签。先释放 IndexedDB 重开，只生成项目。在等待期间编辑项目。再释放 localStorage 重开，恢复页签并保留编辑。第四次启动再核对新的修改。 |

每套资料均核对 10 个原库文件的文件号、修改时间和 SHA-256，结果不变。没有在 Application Support 下新建另一套 FlyEnv 目录。用户配置的无关字段、已选择安装保持不变。先前导入完毕的状态文件在重开后未重写。

以[运行时复测步骤](../language-runtime/app-dir/checks.md)再次核对 16 个模块的 [98 个窗口状态](../language-runtime/app-dir/window-checks-final.tsv)。补齐旧环境标记后，与上轮 Native 对照的归一化平均绝对误差为 0.000190908 至 0.000998579，与固定 Vue 输入的误差为 0.00307749 至 0.0303552。两侧图像尺寸均一致，原生控件、实际安装行与测试路径存在差别。另在本次打包源码上复跑 `--desktop-storage --locked-storage`，两次启动及原库校验通过。

## 应用层回归

对正式路由所在的 `flyenv-application` 按测试文件分批执行 `cargo test --locked --offline --no-fail-fast -p flyenv-application --test <名称>`。包含有默认运行用例且不属于 PHP、PHP-FPM 专项的 68 个集成测试目标。使用临时主目录，限制真实资料、提权代理和包管理目录访问。外层沙盒阻止个别测试建立自己的子沙盒或用 `ps` 验证后代进程退出。去掉重复限制后，在独立的临时主目录复跑 `discovery_environment`、`installed_budget`、`runtime` 均通过。

按每个测试程序最后一次汇总统计，129 通过、55 个标为忽略、4 失败。四处失败在修改前的完整工作区副本与当前树中逐一复现，位置和结果相同。模拟包管理器收到操作，测试期望打开终端前拒绝。未安装、卸载或修改实际 Homebrew 及 MacPorts 软件。此次未更改包管理策略或放宽测试。

| 可复现的测试文件 | 失败位置及情形 |
| --- | --- |
| `apache_packages`、`franken_catalog` | Apache 第 106 行、FrankenPHP 第 124 行。重复请求已安装的模拟 formula。 |
| `mongodb_packages` | 第 141 行。对受限 formula 的安装请求。 |
| `server_package_rows` | 第 99 行。模拟 Nginx 的 Homebrew 会话进行时打开 Redis 的 MacPorts 安装。 |

16 个语言目标的独立验收全部通过。全库 `python3 -B scripts/check-migration.py --self-test` 在 Apache 的 `apache.foreground-service` 停止。以原校验器逐项复核，剩余 130 个已有问题的目标和行为 ID 与本轮起点相同，无新增。部分过期记录的预期文件摘要随源码变动。未重新签核无关目标。

## Rust 工作区复核

本次在不含 PHP 专项的范围内，用 `--locked --offline --no-fail-fast` 执行工作区测试。多个套件会再次调用测试进程，每个测试程序只统计外层结果。以下数字与前述分项有重叠。

- `cargo test --workspace --exclude flyenv-php --lib` 的 65 个库最终 1,210 项通过，56 项按声明忽略。
- `cargo test --workspace --exclude flyenv-php --exclude flyenv-application --tests` 除重跑库测试外，覆盖 47 个集成测试程序的 79 项通过、55 项忽略，另有一个二进制测试程序 49 项通过。
- 两次库测试中的 `flyenv-tools` 均在检查进程退出的 `rsa_host_exit` 第 222 行被外层沙盒拒绝执行 `/bin/ps`。解除重复限制，仍使用单独的空 HOME。两次构建各自的原测试二进制均通过该项，另以 `cargo test -p flyenv-tools --lib -- rsa::tests::rsa_host_exit --exact` 复测通过。
- `cargo test --workspace --exclude flyenv-php --doc` 成功，65 个文档测试目标均没有可执行的文档示例。
- 134 个有改动的 Rust 文件均通过 rustfmt。全库 `cargo fmt --all --check` 仍报插件清单 schema、caddy_service 测试、ai-cli 和 php 扩展审批文件，均为未改动文件。
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` 报 flyenv-tools 的 json_converter 4 项、flyenv-llama-cpp 的 profiles 和 operations 4 项。在起点副本运行 `cargo clippy -p flyenv-llama-cpp -p flyenv-tools --lib --no-deps --locked --offline --keep-going -- -D warnings`，8 项的文件、行号和原因完全一致。
- `ohmyrust audit --cwd "$PWD" --json` 与起点相比，错误均为 87 个，告警由 270 个增至 271 个。新增一条 RAW_BOOL_PARAM，位于 OpenSearch 的 `desktop::record`。该参数传递从配置读出的布尔值，仅写入界面缓存。服务配置写入和运行权限均不由该参数控制。

## 组合检查和限制

- `cargo test --locked --offline -p flyenv-core --lib desktop_update_rejects` 通过。同一路径替换为字节相同的另一文件时拒绝保存，正常修改保留换行并返回新文件标识，无变动的第二次保存保持该标识。Windows 测试另有私有 DACL 断言，仅编译通过。
- 17 个 Rust 库共 655 项通过、22 项按条件忽略（按每个套件的最终结果统计），另有[运行时专项](../language-runtime/app-dir/checks.md)。包括 core、platform、application、hosts、nginx、mcp、mysql-family、opensearch、consul、meilisearch、minio、postgresql、rustfs、tomcat、cloudflare-tunnel、podman 和 startup-group。
- `cargo test --locked --offline --no-fail-fast -p flyenv-application --test command_env --test minio_cache --test rustfs_cache --test startup_groups --test system_hosts_preview --test tomcat_sites --test mysql_sources` 各套件最终结果合计 10 项通过，6 项依赖外部条件而忽略。
- `python3 -B tests/ui/verify-opensearch-plugin.py --language zh --screenshots-dir "$work/opensearch"` 在隔离数据下核对 16 个真实窗口状态，覆盖配置、TLS 校验、服务和日志。未安装证书或启动实际的外部服务。
- `python3 scripts/check-architecture.py --self-test`、`--runtime` 和 `python3 scripts/check-wire.py --write --self-test` 通过。协议校验覆盖 102 个类型和 653 个模块方法。第一次加入旧环境标记时，运行时架构检查发现公共层包含 Python 专用判断。将解释器名留在 Python 模块，旧环境目录读取移到 macOS 组合层，复测通过。
- 不对用户真实资料做升级试验。已绑定的系统服务、外部目录、提权代理、真实账号以及原版仍在运行时的全量用户资料接管，没有作为实机写入测试。原生尚未实现的消费入口仅可确认私有保留文件存在。其他平台见 [Linux](../../linux/desktop-storage/checks.md) 与 [Windows](../../windows/desktop-storage/checks.md)。

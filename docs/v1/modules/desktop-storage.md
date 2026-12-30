# 旧版配置与首次启动

FlyEnv 原版基线为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust 起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加当时工作区。用户要求用原版数据目录替换安装，并在新版首次启动时自动转换浏览器存储。业务规则取自固定提交的主进程、渲染进程和插件调用点。见[独立前审](../reviews/desktop-storage-pre.md)、[macOS 验证](../evidence/macos/desktop-storage/checks.md)及[行为清单](../migration/desktop-storage.json)。

## desktop.G01 选择原目录

`src/main/index.ts` 同时指定 userData 和 sessionData。`RunPath.ts`、`ServerPath.ts` 独立决定安装和服务文件的位置。以下用 U 表示原用户目录，R 表示 RunPath。应用先选定目录，随后才会创建文件。

| 平台 | U | R |
| --- | --- | --- |
| macOS | `~/Library/Application Support` 下已存在的 PhpWebStudy 优先，否则 FlyEnv | `~/Library` 下独立判断 PhpWebStudy、FlyEnv |
| Linux | `$XDG_CONFIG_HOME/FlyEnv`，缺省为 `~/.config/FlyEnv` | U |
| Windows 安装版 | `%APPDATA%` 下已有的 PhpWebStudy 优先，否则 FlyEnv | 从可执行文件上两级及再上一级查找 PhpWebStudy-Data，缺省在前者下用 FlyEnv-Data |
| Windows 便携版 | `PORTABLE_EXECUTABLE_DIR/FlyEnv-Data` | 同目录已有 PhpWebStudy-Data 优先，否则 FlyEnv-Data |

非空 `FLYENV_DATA_ROOT` 只覆盖 R。便携路径允许卷根和共享根，相对值不能借用安装版资料。Windows 普通安装的原生文件继续放在现有提权代理核对的 `%LOCALAPPDATA%/FlyEnv-Native-PoC`，不会更改代理的受信范围。下文所称 P 指原生存储根，其他正式场景下 P 就是 U。

- `user.json` 原地使用。由各消费者读取设置、语言、主题、侧栏显示、搜索目录、当前安装、Node 版本工具和 Hosts 选项。局部保存核对旧修订并保留无关字段。已有 `mcp.json` 保留独立字段及凭据。不会自动把设置转换为系统授权。
- `R/app`、`R/server` 继续作为原版安装和服务的来源。选中项只在已扫描的安装内匹配，优先采用准确的 bin，再核对安装目录与版本。扫描前缺少可执行文件时，扫描成功后重新读取选择。扫描不会改写可通过目录和版本恢复的选择。详见[语言与运行时](language-runtime.md)。
- macOS 的语言安装表从 R/env 只读解析原链接，标记与继承 PATH、选中版本各自独立。原版标记仅用于显示，不能作为可写绑定、卸载依据或终端写入授权。旧版未经标记的链接和 shell 导出仍然保留。细节见[环境变量对照](../evidence/macos/language-runtime/app-dir/checks.md)。
- 显式 `FLYENV_POC_HOME`、嵌入式临时 profile 跳过自动转换。macOS 单独的安装发现可以只读查找 R，完全隔离测试同时重定向 HOME 和 R。PHP、PHP-FPM 功能不在本包更改范围内。

## desktop.G02 读旧窗口实际使用的库

原版窗口的生产来源为 `file:`。`src/render/util/Storage.ts` 和直接调用 localForage、localStorage 的组件有不同的编码及过期规则。读取端只在正式应用启动期间同步执行，不运行 Electron、网页脚本、服务或外部工具。

1. 在 U 下检查 `IndexedDB/file__0.indexeddb.leveldb`、`Local Storage/leveldb` 和相关外置值。锁或文件身份有变化时放弃该库本次读取。读端不建立、不修复也不压缩原库。
2. 按 CURRENT、MANIFEST 中生效的日志和表恢复记录，校验长度、校验和、分片和删除序列。不同 origin 名分开应用删除标记。解析 localforage 下的 keyvaluepairs，只接收登记的业务键。跳过其他数据库、对象仓库、网页来源与开发窗口。
3. 支持常用 V8 结构化值、Snappy、Blink 封装的外置值，以及 localStorage 的两种字符串编码。读入上限为每库 512 MiB 有效表与日志、128 MiB 选中值预算、单值 32 MiB。写入还遵守各消费者的独立上限。无法解析的值留在源库并记录失败。
4. 直接存入的对象即使有 data 字段也照原形读取。StorageGet 使用四舍五入的秒时间戳，过期边界相等即失效。StorageGetAsync 无有效期时按旧实现判断数据的真值。只有缺失目标库或对象仓库时才允许 localForage 的 `localforage/` 备用项。主仓库确实为空、已删除、损坏、占用的情况分开处理。
5. [逐键来源及行号](../evidence/macos/desktop-storage/keys.tsv)与 [keys.rs](../../../crates/application/src/desktop_storage/keys.rs) 记录每个业务键的实际调用点及解码方式。Brew、Node 版本、Ollama 模型、pgvector 标签、Podman 镜像版本等可重取的临时查询缓存不写入安装记录。未知键原样留在旧库。

格式资料只用于二进制解码，参见 [Chromium 索引编码](https://chromium.googlesource.com/chromium/src/+/HEAD/content/browser/indexed_db/docs/leveldb_coding_scheme.md)和 [Blink 值封装](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/modules/indexeddb/idb_value_wrapping.cc)。产品范围由原版源码确定。

## desktop.G03 写入实际消费者

路径相对 P。表中尖括号内的字段由受信模块定义确定。文件名不能来自任意站点或任意浏览器键。

| 旧调用点与键 | 新位置和行为 |
| --- | --- |
| LanguageProjects/Project.ts 的 `flyenv-<flag>-projects` | `<flag>/projects.json`。保留项目标识、顺序、目录、命令、备注和附加字段。兼容无 ID 历史记录。移除伪造的文件选择授权，项目不自动运行。只有声明项目能力的消费者才激活。 |
| InstalledVersionNote.ts 的 `flyenv-installed-version-notes` | `<flag>/preferences.json` 的 notes，Nginx 使用 `nginx-preferences.json`。匹配模块、版本、bin 和安装路径。Go 和 SQL 包装器使用同一安装内的对应入口。Java 8 兼容旧版短版本，写回用核实的完整版本。不能串到另一安装。 |
| StartupGroupManager.ts 的 `flyenv-startup-groups` | `startup-group/flyenv-startup-groups.json`，保留默认组、时间、成员顺序、项目和版本绑定。Windows 盘符和 UNC 路径仅作语法转换，运行时仍核对真实文件。 |
| ServiceManager/EXT/store.ts 的 `flyenv-app-env-dir`、`flyenv-projects-dirs` | 前者在 Windows 写入 `command-env/flyenv-app-env-dir.json` 用于显示。后者仅保留。不能由此修改系统 PATH、安装 shell、自动提权或批准项目。便携版保持旧 `bin/.flyenv.dir` 与伴随文件不变。 |
| Conf/setup.ts 的 `PWS-CONF-STORE.types` | 支持常用配置的已注册模块写入 `<flag>-common-config.json`，仅转换 common 和 default。其他字段保留。 |
| Host/store.ts、Host/Logs.vue | `PWS-HOST-TAB` 和 `FlyEnv-Host-Log-Type` 分别写入 `hosts/site-project.json` 和 `hosts/site-log-kind.json`，按受支持值读取。 |
| Tools、capturer 和 searchHistory | `PWS-JSON-LeftStle`、`flyenv-capturer-setup`、`flyenv-tools-imagecompress`、`flyenv-search-history-key` 分别对接 `tools/app.tools.json` 的 jsonSplitWidth、`tools/capturer.json`、`tools/image-compress.json` 和 `tools/flyenv-search-history-key.json`。 |
| Podman、Neo4j、Kafka、CloudflareTunnel | Compose 项目与镜像源按字段合并到 `podman-projects.json`。Java 绑定按服务程序写入 `neo4j/java-bindings.json` 或 `kafka/flyenv-kafka-java-bindings.json`。隧道写入 `cloudflare-tunnel/tunnels.json`，忽略旧进程状态，令牌只在受保护文件中供对应功能使用。 |
| OpenSearch 插件的 `flyenv-opensearch-dev-mode` | macOS 对接 `opensearch/dev-mode.json`，以安装路径区分。读取实际 YAML 成功时以该配置为准。首启不改服务安全参数。 |
| AI Memory、Command Shortcuts 插件的 v1 键 | 对应同名 JSON，由原生消费者验证后读取。不会开启插件或执行快捷命令。 |
| llama.cpp 的 settings、settings-v2、models | 写入 `desktop-storage/flyenv-llama-cpp-desktop.json` 供已启用插件消费。优先 V2，仅在缺失或已过期时采用 V1。保留模型配置顺序。插件先恢复自身日志，随后校验受管目录、模型身份、大小和版本，拒绝未经验证的本机引用。 |
| 其余已识别业务键 | 在 `desktop-storage/<键>.json` 私有保留，包括未接入的自定义模块、代码库、运行区、Markdown、AI 会话、账户提示、未启用的插件及 PHP 相关数据。主题优先遵循 user.json。保留不代表这些功能已可操作，授权状态仍由原有验证提供。 |

Tomcat 遵循[旧脚本的专项决定](../approvals/module.tomcat-discovery.json)。Unix 的 `startup.sh` 首选项不转换，扫描前后均不按目录和版本推回 `catalina.sh`，已存原生选择不受影响。旧备注按原键私有保留。用户重新选择时写入确切脚本，原本就是 `catalina.sh` 的选择和备注仍可用。首行展示仍按原版处理。启动组原本按安装目录找成员，保留对应同一安装的前台入口。外部 CATALINA_BASE 仍按[原有决定](../approvals/module.tomcat-base-mapping.json)逐安装选择。

还有两条容易误判的路径。原版 `MkCertStore.ts` 中 `save()` 写入 `flyenv-mkcert-store`，`fetchCARoot()` 仍通过选中的程序重新查询根目录。`VersionManager/podman/setup.ts` 中 `initPodmanBin` 定义了读取旧目录的函数，固定提交的渲染入口没有调用它。两条记录均原样保留，应用不会从这些旧值选择可执行文件。`LanguageProjects/Project.ts` 的 `initDirs()` 会同步可用目录，Native 继续用原有目录选择授权，单靠旧路径列表不能恢复写入许可。

### 旧数据目录与服务配置

`flyenv-<服务>-storage-dir`、`flyenv-tomcat-server-root` 和 `flyenv-mysql-manage-key` 按旧键保存在 `desktop-storage`。以本机已核实的二进制为索引。已有的每安装选择优先，再按原版精确映射和已存在的默认目录查找。只有使用原生选择器并满足现有授权、所有权和版本条件后，才允许对外部目录写入。不会从浏览器记录构造授权收据。

| 模块 | R/server 下的原版来源与保护 |
| --- | --- |
| PostgreSQL | `postgresql/postgresql<首段>` 或指定目录，按 PG_VERSION、控制文件、属主及权限复核。 |
| Tomcat | `tomcat/tomcat<主版本>` 或按 startup.sh、startup.bat 记录的目录。手选后绑定已有 CATALINA_BASE。保留用户明确选回的 Native 默认路径。 |
| MinIO、RustFS | `minio/data`、`rustfs/data` 或所选位置。固定配置为各自模块目录的 minio.conf、rustfs.conf。MinIO 延续选取后确认。 |
| Meilisearch | `meilisearch/<主次版本>` 或指定工作目录。沿用 meilisearch.toml。数据子目录由 db_path 决定，非空数据库按 VERSION 复核。 |
| Consul | `consul/consul-<主版本>-data` 和同级 `consul-<主版本>.json`。已有未登记的非空目录仍受归属保护。 |
| MySQL、MariaDB | `<品牌>/my-X.Y.cnf` 和 `data-X.Y`。允许配置中的 datadir 指向其他位置。旧配置可读，缺少受管归属和健康检查账号时禁止初始化、修改和接管。管理信息按验证过的 bin 及原版包装器隔离，已有原生实例不会以新账号列表清理旧备注。 |

旧服务配置在原位置读写，原生端保留来源目录身份。已有原生配置优先，已绑定的旧配置消失时不会另建默认文件。首次打开前旧配置本来就缺失时，应用无法从裸数据目录推断原有自定义路径、口令或密钥。例如 Meilisearch 的默认模板只认 `./data.ms`，其他库要对照原配置确认。Linux 的 RunPath 与用户目录可能相同，只有精确匹配原版默认子目录才进入已有选择器校验，其他 profile 子目录仍受保护。

## desktop.G04 幂等、并发和恢复

`AppContext::open_with_license` 完成模块工厂登记后，先转换数据，再创建页面、预热或自动运行。首启同步持有 `desktop-storage` 租约。源库快照核对前后文件身份和内容变更信息，结束时释放锁。目标文件原子创建，已有 Native 空列表也优先。复合对象只补缺失字段。私有目录在 Unix 用 0700，新文件用 0600。Windows 在首建和更新时均用私有安全描述符创建暂存文件。首建不覆盖，更新 `user.json` 和迁移目标前复核文件身份与修订，发布后核对私有权限和文件身份。

`desktop-storage/state.json` 保存格式版本、每个来源和各键的处理结果，不写业务值。来源的 missing、complete 表示已确认，busy、retry、partial 表示下次启动重试。单项 imported、existing、preserved、expired 均已处理，failed 留待恢复。多模块备注和配置模式按目标独立记录。重启不会覆盖迁移后编辑或清空的项目。来源未就绪时，仅阻止尚未恢复的项目列表和启动组创建空文档，已有文件及其他独立功能可用。旧应用仍持锁时，项目页和启动组沿用现有错误位置提示退出占用数据的 FlyEnv 再启动新版。只对占用和读取失败的明确提示按客户端语言翻译。校验、写入和外部程序的诊断按原文显示。

## desktop.G05 站点与原有 Nginx 配置

已有 Native 站点列表优先。否则复用 `R/server/host.json`，读取明文和原版编码格式，保留未知记录。Hosts 开关跟随原 user.json，临时预览不触碰真实系统文件。Nginx 解析有效通配 include，兼容 #700 前的域名和后续登记 ID。已加载的唯一文件不再生成第二份。写操作另行校验 server_name、监听端口和登记身份。手动证书缺少配对时按原配置判断。共享 rewrite、冲突文件和未确认的站点不应被覆盖。注册变更失败时按修订及文件身份回滚。

## 实测范围

macOS 使用独立 HOME、旧版 Electron 生成的合成数据和真实原生窗口核对。Linux、Windows 只有交叉编译及可在 macOS 执行的路径规则测试。未执行实际系统升级、生产数据库接管、系统 Hosts 重写、Homebrew 修复或 PHP 模块迁移。详细条件见[状态](../STATUS.md)。

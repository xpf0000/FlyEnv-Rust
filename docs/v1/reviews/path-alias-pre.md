# macOS 安装行 PATH 与别名独立前审

审查人 `path_alias_pre` 先从相邻 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的源码与历史独立提取 PA1–PA11，发出清单后才收到主审处置。原仓库工作区干净。FlyEnv-Rust 起点 `878dd6ecdebe85b0be357291d01af1678fd32330` 已有本地改动。盲审期间只读新仓库的入口规范、迁移技能和 Git 状态。操作限于两个仓库的 `git status --short --branch`、`git rev-parse HEAD`、源码检索、`git log -- <path>`、`git log -S ... --all -- <path>`、查删除记录和 `git show`。未运行应用、构建或测试，未访问用户配置、系统 profile 或外部服务。下列路径相对原版。

## 独立提取

**PA1　入口与反馈。** `src/render/components/ServiceManager/{index.vue,base.vue,setup.ts,EXT/index.vue}` 中已安装行的环境列宽 100，托管优先显示主色勾，外部显示警告色勾，未设时悬停行才出现操作。图标 17，忙时按 bin 换为加载态。别名列宽 120，显示按原始 bin 分组的名称逗号串，溢出提示。表头和环境来源提示延迟 600ms。右侧更多按钮图标 22，左上对齐弹层，模块插槽后提供相同 PATH 切换和设置别名。菜单文案始终是添加，实际可移除。打开别名关闭弹层。操作阻止点击冒泡，独立于当前版本和服务启停。样式见 `src/render/style/{index,light,dark}.scss`，菜单的 `seted` 依据外部目录匹配另有绿色样式。文案见 `src/lang/{zh,en}/{service,base}.json`。

**PA2　读时序。** `ServiceManager/setup.ts` 初始化时已有行才查，更多菜单 before-enter 再查，`VersionManager/{all.vue,local/index.vue}` 创建时也查。全局 `EXT/store.ts` 共用在途 Promise，成功才冷却 60 秒。20 秒超时、发送异常、失败均解除占用，可立即重查。移除监听、忽略结算后结果，失败保留已有快照。原版没有读跨写的代次保护，异步首批安装行到达也没有此处的自动补查。

**PA3　两个来源。** `app-fork:tools` → `src/fork/module/Tool/index.ts` → `path.ts::fetchPATH`。shellEnv 的 PATH 按冒号切分，真实化、验证目录、去重。缺失、拒绝、文件、断链逐项略过并记诊断。独立枚举 AppDir 父目录的 env 下有效目录真实路径，另收 python/bin/python 和 python3 指向的真实文件。外部命中检查整个列表是否含可执行目录，PHP 用 phpBin 或安装根/bin/php 的目录。托管命中检查 bin 本身、上述目录、安装根、根/bin 或根/sbin。原版结果做路径规范化，行侧并非全面 realpath。实际命令的第一命中与目录存在是两件事。

**PA4　槽位。** `EXT/store.ts::updatePath` 同 bin 重入直接返回，发请求时仅 appPath 精确含 item.path 或 item.bin 选 removePATH，其他为 updatePATH，和着色条件并不完全一致。后端 update 先读 PATH，按模块 flag 共用 env/flag，去旧后链接安装根，若外部列表已含根则跳过建链。remove 仅清对应槽，二者均重建。旧版吞掉部分删除和建链失败，且未对同 flag 不同 bin 或跨模块改同一 profile 串行化。

**PA5　Python。** `src/fork/util/PythonShim.ts` 验证目标存在且为真实文件。只在 env/python/bin 建到真实解释器的链接，包括匹配 python、python主、python主.次 且同目标的兄弟名与符合规则的目标名。总补 python，文件名 python2 开头或版本 2.x 不强补 python3。失效或非文件需失败，不在上游 Python.framework 写入。

**PA6　生成环境。** `Tool/path.ts::rebuildEnvPath` 枚举全部有效槽，每个纳入槽根，存在 bin 则再纳入 bin，否则取存在的 sbin。真实路径长度降序，Python 真实目录另参考 bin/python3 目标父目录长度。PATH 头部为 BaseDir 的同级 alias，中间为排序后的槽路径，尾部保留 $PATH，零槽仍有 alias。含 java 或 jdk 且含 /bin 的首项导出真实父目录 JAVA_HOME。含 /bin 且能找到 gradle 或 bin/gradle 的首项同样生成 GRADLE_HOME。

**PA7　两份配置。** `Tool/shellProfiles.ts` 独立处理 UserHome 下 .bashrc 和 .zshrc。不存在则创建，内容相同不写。任一失败继续另一份，最后 AggregateError 列明失败原因和已完成项。原版 PATH 更新删除匹配数据目录的双引号 export PATH 和匹配的双引号 JAVA_HOME、GRADLE_HOME 行，再附加生成内容。匹配未限定用户自定义 HOME 导出归属，数据目录还会被当成正则。查 `src/fork/Fn.ts:290–325`、`Host/UnixHosts.ts`，macOS 的 ByRoot 名称下实际使用普通用户文件 API 并保护 hosts，别名直接文件操作。没有 Helper 提权或 sudo 兜底。

**PA8　提交与刷新。** 两份写入成功后才 `await EnvSync.clean()` 并重新 fetchPATH。见 `src/shared/EnvSync.ts` 本地失效、共享队列和 revision/generation 防旧读。共享 provider 的失效异常在 clean 内记录并吸收。外层刷新抛错则返回 refreshError。前端保留列表，按本次明确动作局部增删并提示已保存但刷新失败，不能重放保存。写失败走错误提示。前端接到终态解除忙态。原版 fallback 可能残留同 flag 上一版本，写请求无与读相同的超时保护。

**PA9　别名交互。** `EXT/{alias,aliasEdit}.vue` 两个宽 600 的销毁式对话框。列表标题为模块、版本和别名，名称点击复制并提示，路径点击 Finder 定位，新增、编辑、删除前确认。编辑 trim，空值和同 bin 不同 id 重名标错。保存期间只读、按钮禁用，成功收起，失败提示。Composer 另有可过滤的 PHP 选择，默认系统 PHP，指定版本用 phpBin 或根/bin/php 并记录版本，列表可定位 PHP。未发现专设快捷键或输入法逻辑，原生焦点、键盘、组字与取消待实测。

**PA10　别名落盘。** `Tool/alias.ts` 按 bin → id 维护列表，改删先移旧包装和记录。新增 8 位 id，编辑保留 id，放在前面。写 alias/名称 为可执行 zsh，普通模块调 bin，PHP 调 CLI，指定 PHP 的 Composer 以该 PHP 调用 Composer；系统选项直接调用 Composer。增改删都分别合并两份 profile 内已有 FlyEnv PATH，去引号和空项、去重，alias 最前，$PATH 最后，不能因一份已存在而跳过另一份。随后 cleanAlias 清除失效服务 bin 或显式 PHP 的包装及记录；未找到启动自动清理的调用依据。返回的映射经 `EXT/store.ts` → `src/render/store/app.ts::saveConfig` → `application:save-preference` → `src/main/Application.ts`、`core/ConfigManager.ts` 保存。原版未等待配置写入，别名路径也没有 PA8 的显式共享失效。

**PA11　失败风险。** 原版跨 bin 同名写同一文件，名称直接 join，chmod 0777，shell 路径插值和未加引号的 $@ 无法可靠保留参数。预删、写新文件、改两份 profile、清理、保存整份偏好之间可部分失败，已有文件可能与界面不一致。验收应覆盖同名、路径越界、非归属文件和链接、改名失败、空参数与含空格参数、重开回读、并发旧响应及清理范围。

## 适用范围

两种通用表均未按模块、运行状态或版本探测错误隐藏这两项。直接引用两表的组件目录为 Apache、Bun、Caddy、CliProxyAPI、ClickHouse、Cloudflared、Consul、Deno、DotNet、Elasticsearch、Erlang、Etcd、Flutter、FrankenPHP、GoLang、Gradle、Java、MailPit、MariaDB、MeiliSearch、Memcached、Minio、MkCert、MongoDB、Mysql、N8N、Neo4j、Nginx、Nodejs、Numa、Ollama、PHP、Perl、PostgreSql、Python、Qdrant、RabbitMQ、Redis、Rnacos、RoadRunner、Ruby、Rust、Rustfs、SwooleCli、Temporal、TemporalCli、Tomcat、Typesense、Zig、ZincSearch。此为源码引用范围，不能推断各模块在此平台均有可用安装。

- PHP-FPM 经 `PHP/List.vue` 共用 php，Java 的 Maven 与 PHP 的 Composer 走 `VersionManager/all.vue` 本地页。Git 的 General 未挂这两表。PostgreSQL 菜单另附扩展动作。
- `ModuleInstalledItem.setEnv`、`Nodejs/default/setup.ts` 复用切换，Node 默认安装还检查 env/node。MkCert/Certs 先托管再外部再首项，PostgreSql/PgAdminPanel 请求 PATH 参与 Python 选择。这里仅核依赖。
- `src/render/core/Plugin.ts` 导出通用表，frpc、frps、kafka、ntp-server、mssql、dameng、opensearch、llamacpp、samwaf 引用。mysql-cluster、mariadb-cluster 的 `render/installations.ts` 直接复用对应数据库的 PATH store。不能据此推导任意插件有通用文件写权限。

## 历史与回归依据

- `e3abef03` 分离移除并共享重建。`9f8dd196` 将 Python 链接从源安装迁至专属 shim。`ec122bef` 修复别名解析残留引号。`96a8f0bf` 明确 macOS 写失败外传。`0f40e5e6` 将别名和 PATH 改为双 profile，取消 PATH 已有 alias 即提前退出。
- `59f3ac08` 将只清本地字段改为等待共享失效。`e2a58d0f` 合并在途并限制等待，当前 `scripts/renderer-operation-boundaries-test.ts:313–331` 仍断言异步读取、20 秒超时、60 秒冷却和释放。`6fe1e4df` 逐项跳过坏 PATH，并区分已存刷新失败与写失败。
- `885e2c2b` 删除三份专项脚本，最后含断言提交 `043533fa41973ca81e9bb3863a99314fb637bbe3`。用 `git show 043533fa:scripts/tool-alias-path-test.ts` 可核正常和错引号解析；同提交 `scripts/tool-shell-profiles-test.ts` 覆盖各自保留 EDITOR、换槽幂等、移除、继承 Bash 仍修复 Zsh、缺失创建、.bashrc 为目录时 .zshrc 仍更新和修复重试。`scripts/env-sync-coordinator-test.ts` 覆盖 clean 屏障、低版本快照与八客户端共享一次读取。均只读过断言。

## 对照主审处置

独立清单发出后已核实以下处理，可进入实现。此结论只覆盖设计，未核实交付或平台运行。

| 行为 | 处置与后审条件 |
| --- | --- |
| PA1–PA3 | REUSE 入口、来源区分、并发合并及超时冷却。首命中作为额外说明，其他在 PATH 中的目录仍须可见。ADAPT 隔离根及启动环境批次，应区分继承环境与刷新后状态，不能把已有快照当作重新启动 shell 的证据。 |
| PA4–PA8 | ADAPT 模块声明运行时规则，Rust 按最近完整扫描核实资源，私有槽和共用写锁。默认数据根显式操作才改两份 profile 中有标记的受管块，防误删用户导出。隔离 POC 根严禁写用户 profile，双文件测试须用临时 HOME。旧版无标记行保留，不能宣称接管。验证换槽、外部保留、Python、Java、Gradle、读取跨写、部分失败回执与原意重试、刷新警告不重放。 |
| PA9–PA11 | ADAPT 列表交互和运行时绑定。REDESIGN 独立登记回读、全局防冲突、安全名称、私有可执行包装、逐参数转发与归属保护。核实删除最后别名时保留其他 PATH，失效清理不能动无关文件。Composer 需与相应模块联验，当前未验。 |

截图、同状态中英文深浅色比较、键鼠操作、真实文件权限、终端可执行性和重启持久化均留待隔离验收。本次没有其他平台的结论。

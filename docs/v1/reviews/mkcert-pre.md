# MkCert macOS 独立盲前审

固定 ../FlyEnv master c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，前后工作树干净。依据原版代码、历史和只读内存断言，未读迁移清单或新版实现。未构建、安装、生成证书或修改信任库。

## 原版实际入口

- MK01 src/render/components/MkCert/{Module.ts,aside.vue,Index.vue}。站点组内置 mkcert，显示 MkCert，asideIndex 23，sslmake 29×29、padding 5，/mkcert 高亮。非服务、无托盘开关、无独立插件许可证。Setup/Module/index.vue 和 moduleItem.vue 按 site 组排序，在 setup.common.showItem 写入可见性，core/ASide.ts 默认非 false 即可见。soft-index-panel main-right-panel → mt-3 el-radio-group → main-block。三段按 Service、Version Manager、Certificates 顺序显示，标题前两页都是小写 mkcert。默认 tab 0，AppModuleTab 保留内存选择，但 Index.vue 每次装载调用 checkVersion，appStore.config.server.mkcert.current.version 为空时置 1。Setup.vue 无此路由引用，checkBin 在当前 worker 无实现，不能按旧指南再建第四页。MkCertStore.save 的 flyenv-mkcert-store 仅此孤立 Setup 写入，当前页面无读入。
- MK02 ServiceManager/base.vue 默认未开 fetchDataWhenCreate。目录和刷新、版本 140、路径含错误、备注、环境 100、别名 120、行操作，沿用共享状态和目录管理。src/fork/module/Version/index.ts:348 → MkCert/index.ts allInstalledVersions，versionLocalFetch(setup.mkcert.dirs,'mkcert','mkcert') 后去重、TaskQueue、versionBinVersion。父目录执行 --version，成功合并两流，正则要求小写 v 加 2 至 5 段数字，num 由前两段拼接，排序。未解析时原版 enable 按 !== null 可能误启用，应保留诊断并阻止无效执行。原版 Version.ts 成功缓存及 A8.6 批次、重试、替换失效要求仍适用。
- MK03 VersionManager/index.vue macOS 只有 Static 和 Homebrew，默认静态，外链 https://github.com/FiloSottile/mkcert/releases。brewinfo 精确 mkcert，复用包管理器。Static 通过 Base._fetchOnlineVersion('mkcert') 查原版 OneEnv，二进制直接复制，无需解压。原版缓存 mkcert-版本，AppDir/mkcert/版本/mkcert，分别依据文件存在标记下载和安装，显示 mkcert-版本。macOS 尝试 binXattrFix 后 0755。保留新版来源校验、收据、取消和安全卸载，不能预删已有可用版本。src/main/core/mcpToolMetadata.ts:62,126 列在查询、安装名单，不是生命周期服务。getConfigFiles/getLogFiles 均空。
- MK04 Certs.vue app-base-el-card header h-[30px] gap-4，左 mkcert 小号 w-52 下拉，以完整 bin 作标题和值。右侧粗体 CA Root Path、可打开路径、主按钮 Install CA 及普通 Generate all。检查 src/lang/{en,zh}/mkcert.json。ServiceActionStore.fetchPath 异步；默认按 installed 顺序优先命中 appPath，其次 allPath，再第一行。EXT/store.ts 的 isInAppEnv 检查 bin、目录、安装根和 bin/sbin，isInEnv 检查目录。watch immediate 调 app-fork:mkcert getCAROOT → 运行 -CAROOT，trim stdout，失败空。原版选择器 v-model=bin 仅改显示，动作仍读 currentVersion，且 caroot 非空永久跳过重查。建议修正为用户明确选择后显示、根路径、安装和签发一致，路径失效与过期响应要核对，未选不可误用旧根。
- MK05 无 currentVersion 时保留 header，操作禁用，body 空。已装无站点时滚动区 el-empty，原文称没有启用 SSL 的主机，但数据源实际是 AppStore.hosts 全部，含未启用 HTTPS 的站点。无站点仅禁止全部生成。summary mx-4 mt-4 text-sm 绿色或琥珀。每站 mb-6 border rounded-lg p-4 暗色边，首行名称、按 id 取结果、小主按钮生成，下方 cert/key 粗体宽 40、等宽截断路径点击 Finder、红字错误折行。旧代码显示 fallback 却点击原空字段，宜打开实际显示路径。按 1200 英文浅色及 900 中文深色并在合法最小宽度核对。

## 签发与依赖

- MK06 MkCertStore.ts 持有任务，installing 互斥。安装 CA 是独立显式操作，nextTick 后挂 XTerm，macOS terminal.send([选定 bin -install], false)。不能后台自动改信任库，安装后等待确认，取消停止当前 PTY 后关闭。生成也挂可见终端，body w-full h-full overflow-hidden p-5，footer 运行中取消，canCancel 为假禁用，结束确认。离页仅 unmounted，返回 watch attach 同一 ptyKey，确认后 destroy 清状态，结果保留。XTerm.ts:256 默认不报告退出码，不能把派发当命令成功。覆盖挂载前取消、运行中取消、晚回执、失败重试与重入。
- MK07 单站和全部共用 generateCerts；开始清空 bulkResults，快照当前 host.id/name、domains、cert、key。render/util/Host.ts hostAlias 使用 shared/siteRuntime.ts splitHostAliases 按换行 trim、去空，加主名去重并排序。路径分别优先 host.ssl.cert、key，缺失各自回退 BaseDir/CA/<id>/CA-<id>.crt 或 .key。prepareCerts 和 finishCerts 经 forkTerminalRequest → BaseManager.ts:638 → fork/module/MkCert/{index,batch}.ts。macOS 对全部输出跨证书/私钥 resolve 后转小写计数，所有重复方失败。每站独立检查域名、输出、空参数和 CR/LF/NUL，建立双亲目录，使用 UUID 的同目录 .new-、.ready-。参数逐个 quotePosixShell，-cert-file、-key-file、-- 后为域名。每站 if 成功才写 ok 标记，失败不阻断后续，无合法命令也要 finish。生成取消或终端失败仍收尾，已完成站点保留，未完成逐站失败。外层错误给所有目标错误态。
- MK08 finishBatch 要求 ready 内容严格 ok，X509Certificate + createPrivateKey + checkPrivateKey 真配对，不能仅验头部。commitPair lstat 只备份普通旧文件为 .old-，两个 rename 失败恢复双份，原无证书而新证书已装时删除新证书。恢复失败合并原异常及 rollback 原因，保留恢复线索。成功后清理备份，finally 清两临时和标记，不能删除其他任务文件。宿主按已登记任务身份、版本身份和授权路径控制发布，不能信任来自页面的任意命令或输出。
- MK09 确认后才对 ok 项逐一按 id 读取最新站点，已删或有效路径改变记录 HTTPS 错误，已启用且两路径明确直接跳过。其余保留现有站点字段，useSSL=true 和 ssl 双路径，await handleHost(updated,'edit',host)，只有 true 成功。一项失败继续，其错误前缀 HTTPS:，已签文件不消失。原版单行 ok 可仍显示 Generated 而有红色错误，汇总 ok && !error。验证签发后未确认、确认时变更及部分成功。render/util/Host.ts 先 ensureDataDirectoryReady，Host/index.ts 写入与重配，成功后 reloadWebServer、更新 AppStore.hosts 和 HostStore、按 setup.hosts.write/ipv6 调 writeHosts。Host/Host.ts updateAutoSSL 与 Host/SSL.ts 是另一套 OpenSSL + Helper 流程，使用同一 CA/<id> 默认目录且再签时清该目录，注意跨操作互斥和路径冲突。MkCert 不能接管站点 AutoSSL 或自动安装信任。plugins/opensearch README 仅描述用户可选证书，未发现 mkcert 直接入口。

## 历史与断言

f0d9df1e 引入，c9264299 配置和日志能力，be469ded 批量签发，f98e9211 合并 #989 改为实际配对、碰撞校验和终端分站完成标记，RELEASE_NOTES.md 第 9 行说明可见终端和逐站启用 HTTPS。不能照搬合并前仅检查 PEM 标签的旧实现。固定版本 scripts/renderer-operation-boundaries-test.ts:17–20 四断言已独立运行，页面不直连 IPC 或创建 XTerm，单条、全部进入 store，store 等待 terminal.send(commands)。未运行整个套件。043533fa scripts 无 mkcert 专项。

在 ../FlyEnv 用 node 内存转译 batch.ts 与 Gvm.ts 的 quotePosixShell，file API 替换 Map，未执行 shell 命令或创建证书。a/A 冲突、空域、LF、含引号 bin、后续合法项、第二次 rename 因缺临时 key 失败后原双文件恢复、无标记取消和清理通过。首次探针预期 cancelled，实际 String(Error) 为 Error: cancelled，修正断言后复测通过。尚未验证真实终端、证书、权限、受管包和视觉。
# MkCert 交叉复核

mkcert_pre 在盲审记录完成后读取 mkcert-main.md，核对固定 c39c72d 及主清单补出的 test/mkcert-batch.test.ts。以下补充与主清单合并可进入开发，后审仍需核对真实差异。

1. MKC1 对应 MK01、04、05。保留三个页签，设置的站点组显隐和无版本切至版本管理。证书卡无版本和有版本零站点是两种状态，不能用孤立 Setup 替换。无版本禁两动作，零站点允许安装 CA。列表按全部站点，按 id 而非数组下标关联结果。点击回退路径应定位实际显示的文件。源语言条目在 src/lang/{en,zh}/mkcert.json。
2. MKC2 对应 MK02、04。源码确实存在下拉显示与操作不一致的缺陷。建议保留自动默认顺序，用户明确选取后锁定相同 bin，重查 CAROOT 并拒收旧响应。版本身份更新后重新核验。旧 checkBin 和 localforage 保存仅出现在未接入的 Setup。
3. MKC3 对应 MK03。VersionManager/setup.ts 优先记住 LibUse，再默认 Static。MCP 查询与安装名单有 mkcert，生命周期无，配置日志返回空列表。原版升级为内置模块，无插件许可证。不能移植成托盘服务。
4. MKC4 对应 MK06。XTerm.send 默认 reportExitCode=false，结束行不等同信任成功。安装 CA 取消后关闭，生成取消后仍收尾并等确认。prepare、运行、finish、确认各阶段有单一任务归属和可取消边界。
5. MKC5 对应 MK07、08。主清单补足的 test/mkcert-batch.test.ts 是 test 目录下的四个真实用例，区别于 scripts 内四条 renderer 边界断言。已只读复核用例。第一项设置 MKCERT_TEST_BIN 及隔离 CAROOT，路径含空格和单引号，first.test、bad name、*.third.test 预期成功、失败、成功，失败原件不变，目录只留最终双文件。不带变量会 skip。第二项未执行、冲突及同路径均不替换。第三项安装第二个文件失败时有旧件恢复，无旧件移除第一新件。第四项假终端切页重挂、重入不替换、取消后确认仅写成功站点，保留两结果。盲审仅执行独立内存探针和 renderer 前四条，未宣称 test 文件已执行。
6. MKC6 对应 MK09。证书签发与 HTTPS 配置是两个结果，确认时路径复查和更新失败要保留已签文件，汇总只计 ok 且无 error。沿用 Host 编辑和数据目录就绪流程。独立 OpenSSL 自动 SSL 会重用 CA/<id> 并清理旧目录，不能默认并发改同一路径，也不能以 MkCert 自动替换原自动证书流程。按真实变更范围补站点保存或重载验证，无关模块不重跑。

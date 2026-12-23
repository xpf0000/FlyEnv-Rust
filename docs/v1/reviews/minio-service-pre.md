# MinIO 已安装服务与对象存储前审

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。迁移基点 100f523 的 module.minio 仍为导航与图标占位。两套可验证的 MinIO 发行版均在原版安装目录；本次仅执行其中的二进制。RustFS 仅找到 1.0.0-beta.11-preview.1 一个发行版。

## 应继承的产品行为

| 入口 | 固定原版与验收要求 |
| --- | --- |
| 导航及选取 | Minio/Module.ts、Index.vue、aside.vue 将 MinIO 注册为对象存储第 4 项，支持原版三平台、服务和托盘。首入 checkVersion；服务、版本、配置和日志共用选择。已安装表左侧的存储目录可选、可打开。运行时才出现 Console 链接。当前原版以任一行 run 展示链接；迁移应以实际运行的 owner、地址与浏览器可用性生成链接。 |
| 目录与版本 | Minio/setup.ts 的 localForage 键 flyenv-minio-storage-dir 保存以版本 **bin 绝对路径** 为键的目录映射。未单独选择时均指向 BaseDir/minio/data。aside.vue 为普通/组启控接入 startExtParam(version)。不同安装即使版本相同也可以指向不同目录；修改当前选择不应修改已运行服务的目录或 console。默认目录可能已经有版本元数据，普通选行、失败、停止及卸载程序均不得删除对象。外部目录需有可撤销的实际选择授权。 |
| 配置编辑 | 共享 BaseDir/minio/minio.conf 首用创建空文件，多版本共用，重复 init 不覆盖。没有默认模板。配置页有原文和常用设置，覆盖 Network/Security/General/Cluster/Performance/Storage 的 29 个具名字段，包括两个地址、凭证、证书目录、MINIO_BROWSER、site、存储等级、etcd、quorum 和请求配额。关闭字段从文档移除，500 ms 防抖。既有 common parser 会把值内的等号连成空格并剥去引号；fork 则在第一个等号处分割并保留后续值。凭证和普通原文须按 fork 语义保存，查阅报告与日志时应有保密处理。 |
| 非交互式运行 | fork/module/Minio/index.ts 解析活动的 MINIO_ 赋值，去匹配外层引号，重复值以最后一次为准。通过 serviceStartSpawn 执行精确 bin，argv 为 server、一个完整数据目录，以及存在时的 --address、--console-address、--certs-dir；另将键值传入子进程环境。共用 minio/minio.pid，默认 Unix 停止信号 INT。状态机应在真实就绪后交付，对失败、早退、取消、迟发失败、磁盘已满和 host 退出分别回报。普通显式版本切换与具名组目标需要不同身份约束。 |
| 控制台 | ServiceWebAddress 使用 MINIO_CONSOLE_ADDRESS，数字端口补 127.0.0.1，:port 用于浏览时补回环，坏值或缺值回退 127.0.0.1:9001。fork 只有存在活动配置项才加 --console-address，而 UI 会对空文件也使用 9001；正式提供控制台时需显式固定地址并确认页面归属。两个实际引擎在 MINIO_BROWSER=off 时即使传 console 地址也只启动 S3，界面应能表示单端点模式；S3 健康与 Console HTML 是两个独立回执。 |
| 版本发现、安装与更新 | allInstalledVersions 从用户路径及平台目录查找 minio / minio.exe，按 bin 去重并在任务队列中运行 --version。关联 release 标记、错误、可用性和缓存。两真实安装目录名采用数字日期映射，实际 banner 是完整 RELEASE 时间戳和 commit-id。静态源用 AppDir/minio-版本/minio 和 cache/minio-版本.tar.gz，Windows 使用 minio.exe；Homebrew 仅查 minio，UI 关闭 MacPorts。继承 Base 解包，Unix chmod 0755，macOS 尝试处理 xattr；安装后仅按 basename 和 cwd 执行版本检查，需要精确确认目标。原版没有单独的 S3 数据迁移、备份或自动升级回滚事务。 |
| 日志和消费者 | 原版普通日志页只展示当前发行版的 minio-完整版本-start-error.log。fork getLogFiles 同时枚举 start-out、start-error，传入空版本返回空；getConfigFiles 仅一个共享文件。保留服务输出、模块日志文件身份和选定版本，防止切行/外部滚动后清空另一代日志。MCP 元数据有生命周期、版本查询及安装标志，Podman MinIO 表单有独立 compose 数据挂载、镜像与凭证；与本机对象存储的文件所有者不同。 |

## 历史与回归

- 1b2b7934、1686de2c、21dbb59e 先后加入对象存储分组、配置及实际运行参数。fdcd071f、4ce79270 迁移 Windows/Unix 的共用启动，c9264299 增补日志/配置枚举，4e64b726 修正名称 MinIO，89f834c4 接入共用开关与停用提示。
- 9cbc63a5、cea57a46 为 console 地址引入跨模块解析与测试。固定 revision 的源码仍使用这一逻辑，历史脚本已移除。本次将 cea57a46 的断言及对应页面/fork/解析器逐一从 git 提取至同一夹具，使用本地 tsx 执行原断言，退出 0。另实际加载固定 revision 的 Minio 类，确认空文档、幂等重开、引号/等号、独立端口及两条日志路径。
- 共用 c1e56ebc、86ff55af 分别隔离历史错误和当次输出、保留早退的退出状态。本模块特有的认证信息不应进入通用 stderr 错误弹窗、快照或 UI 通知。普通用户的实际日志、程序包、系统服务和数据目录均未作为夹具。

## 双版本真实业务

```sh
python3 tests/parity/verify-original-minio.py \
  --original /Users/x/Desktop/WorkSpace/GitHub/FlyEnv \
  --server "$HOME"/Library/PhpWebStudy/app/minio-*/minio
```

macOS arm64，最终命令退出 0。所有 server 进程使用仅放行回环外发的 sandbox-exec、临时 HOME、合成随机凭证，凭证通过 curl 配置标准输入参与 SigV4。检查 OS 套接字归属、S3 /minio/health/ready 与指定 Console 的 HTML 均成功后才写入。未认证和错误签名分别返回 403。两版均经签名创建同名私有测试桶、写入/列举/读回独立对象，SIGINT 后退出 0，关闭两端口，重新启动后再次签名取回逐字节相同内容。此两版所捕获的原生启动 stdout/stderr 未包含合成账号或密码。

| 发行版/提交 | 临时 API / console | 首次 / 原目录重启 | 禁用 Console |
| --- | --- | --- | --- |
| RELEASE.2026-04-17T00-00-00Z / f48dbe77 | 53591 / 53592 | 88731 → 88747 | 88760，仅回环 API |
| RELEASE.2026-06-18T00-00-00Z / 3e61b1d3 | 53630 / 53631 | 88813 → 88830 | 88843，仅回环 API |

在两版浏览器关闭的实测中，指定 IPv4 API 地址后，进程同时持有同端口的 127.0.0.1 与 [::1] 监听。第一次 API 已 ready 时 Console 仍未完成绑定，通过真实等待复现了两者的启动顺序。首次直接使用低剩余空间的共享卷时，建桶成功但写极小对象真实返回 507 XMinioStorageFull。脚本在临时根新建普通用户私有稀疏 HFS+ 卷，挂载到该根内且不显示于 Finder，流程结束立即卸载、移除夹具。未修改已有卷或尝试清理其他数据。两个发行版也分别打开对方正常停止后的独立私有副本（PID 88853、88863）并成功签名读回对象。这仅覆盖一个合成桶/对象；含版本历史、删除标记、锁定策略、加密、复制、纠删码、集群存储及生产旧库不在证据内。

首个生产切片应复用发现/缓存、受管进程与文档能力，使用低权限、私有根、独立 API 与条件性的 Console。验证正常页选目录/重开、两版本已装身份、按钮与 URL、单/双端点、签名对象、低空间失败、占端口保活、回滚与退出。静态下载、Homebrew 消费、任意外部存储/证书与多节点、既有用户数据跨版、Windows 正常管理需各自的验收。

## module.minio 增量前审（基点 c17d4618）

2026-12-22 macOS arm64。原仓干净 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，新仓已有 Homebrew、Tools、主题及文档等未提交修改，未改动 MinIO。独立 /root/pre 从原仓提取后与主清单对照，确认补入无选择强制版本页、保存快捷键与重启失败分离、导入另存取消、模式、目录备注和 PATH、日志刷新清理。核对 cea57a46 和删除前 043533fa:scripts/service-web-panel-test.ts 的引号、缺值、:9015、非法回退与 API 键隔离。见上文适配，保留私有凭据、仅回环、实际代次 URL 和拒绝危险环境。前审同意按此范围实施，交互结果仍待后审。

- DELTA minio.installed-object-store。沿用两版实机旧对象和遮盖等未变子断言，补实际复制、外部目录、配置生效和消费入口。服务锁串行化，启动前复核身份，失败恢复旧计划，退出回收。外部选择必须明确确认，绑定目录身份，不自动升级或清理对象。
- NEW minio.version-and-package-library、minio.common。复用 Mailpit 的版本页、下载、取消和包会话。跨页由模块持有，按来源和目标互斥，取消不发布，成功后刷新独立报告，销毁时释放。表单由共享文档拥有，切页保留未保存草稿，按 revision 写入。

## 静态表探针刷新后的历史消费影响复核

独立复核人 pre-static-consumer-independent。公共探针修改后，门禁按本目标验收记录识别出以下历史依赖。本节此时补记复核计划，不追溯认定为本轮实现前已审。以 acbbfddc 为本轮起点，相关文件起点无未提交修改。固定原版及原审范围不变。

tests/ui/StaticVersions.test.tsx 对无删除授权的 External 行改验不显示 Unmanaged 且卸载禁用。此次复核不授予旧目录删除权，不扩展本模块业务。正向沿用原验收的功能观察，反向核对取消、失败或其他独立边界。下列断言均取自 3cca3746 冻结的本目标 checks。引用原证据只说明原场景，不能替代新探针或作为本次重跑的声明。

PARITY {"target":"module.minio","behavior":"minio.common","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["CONFIG","UI","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Minio/Config.vue","expected":"保存配置后新控制台生效，外部修订冲突保留现有文件和在线实例","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 minio.common 冻结业务观察","forward":"MIO.config.effective","reverse":"MIO.config.persist","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.minio","behavior":"minio.installed-object-store","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["PROCESS","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Minio/index.ts","expected":"按行启动所选发行版，过渡中按钮禁用，意外退出只提示一次且能重启","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 minio.installed-object-store 冻结业务观察","forward":"MIO.service.direct","reverse":"MIO.service.transition","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.minio","behavior":"minio.version-and-package-library","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["UI","NETWORK","CACHE","FILESYSTEM","DEPENDENCY","PERMISSION"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Minio/index.ts","expected":"发布后确认卸载只删除目标包，跨页取消不发布，损坏缓存可以恢复","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 minio.version-and-package-library 冻结业务观察","forward":"MIO.versions.change","reverse":"MIO.static.cancel","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}

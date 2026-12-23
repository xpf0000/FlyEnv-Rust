# module.mailpit 增量前审

起点 58dcf162，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。主仓已有跨目标未提交改动（含 ManagerTable、UpgradeDialog、主题和 STATUS），Mailpit 文件干净。独立 /root/pre 从固定原版独立提取后与主清单互核，认可进入实现。沿用 [原版实跑](mailpit-service-pre.md) 与 [日志及恢复反例](mailpit-service-post.md)。

- CLOSED 双端口归属、临时/显式 SQLite 生命周期、日志确认期间改目标与轮转。保留实际计划的 webroot 和日志，避免 Index.vue / Logs.vue 的 includes 误读注释。MCP 文件列表仍是默认日志。涉及改动的分支另测。
- DELTA 入口、默认选中、无安装跳版本、错误行、备注、PATH、alias、行操作、浏览器交接、组、Tray、MCP。dd1b66f6 离线优先，无可解析版本再回退，避免用失败结果污染缓存。86ff55af/c1e56ebc 早退诊断不得泄露配置。原版插件和 Podman 另有注册及配置，不接管本机 Mailpit 实例。
- NEW 版本页走 VersionManager，StaticController + Packages 持有单模块下载、目录快照和取消，验证发布后才算已装。版本缓存和卸载只认私有 packages/mailpit-X 的收据，不删除旧 app 或数据库。源码 Fn.ts 的 xattr 不扩展到用户文件。Brew 只用 Direct mailpit，CatalogOperations/TerminalSessions 持有 PTY，隐藏重连，完成后刷新，刷新失败不回滚安装。退出回收，MacPorts 不适用。
- NEW Config.vue 44 项按原顺序，原文与常用共用 DocumentController 修订和草稿，精确键即时回写，避免防抖丢失、MP_TAG 前缀误删和值内等号损坏。保留回环、私有文件与外发保护。复核 ⌘S、未改跳写、重启、导入导出、TLS/认证/POP3、转发边界。独立源审不等于实测。

## 用户定界后的增审

独立 /root/pre 再核固定提交，适用 mailpit.dual-listener-inbox、mailpit.entry-rows、mailpit.config-log、mailpit.releases、mailpit.brew。用户要求“完全对齐到原版”，随后明确模块自身功能与模板问题不归 FlyEnv 负责。此前本地模式限制由此修订。保留原版 macOS 模板与 44 项默认值，三处 0.0.0.0，未指定持久数据库；手工 MP_、远程地址、外部文件由 FlyEnv 传递，Mailpit 解释。只测配置交接、启动管理、文件授权与显示，不对外发送数据，不以第三方业务结果设门禁。保留 PID 与日志身份约束。原版 cwd 为 bin 所在目录，Rust 沿用既有私有工作目录以保留相对 data、logs、inputs 文件位置并隔离升级和卸载。原版固定 HTTP 根链接按实际运行计划增强。

## 静态表探针刷新后的历史消费影响复核

独立复核人 pre-static-consumer-independent。公共探针修改后，门禁按本目标验收记录识别出以下历史依赖。本节此时补记复核计划，不追溯认定为本轮实现前已审。以 acbbfddc 为本轮起点，相关文件起点无未提交修改。固定原版及原审范围不变。

tests/ui/StaticVersions.test.tsx 对无删除授权的 External 行改验不显示 Unmanaged 且卸载禁用。此次复核不授予旧目录删除权，不扩展本模块业务。正向沿用原验收的功能观察，反向核对取消、失败或其他独立边界。下列断言均取自 3cca3746 冻结的本目标 checks。引用原证据只说明原场景，不能替代新探针或作为本次重跑的声明。

PARITY {"target":"module.mailpit","behavior":"mailpit.brew","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["DEPENDENCY","PERMISSION","PROCESS"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/MailPit/Index.vue","expected":"操作限定官方配方，取消升级或清理预览不执行变更","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 mailpit.brew 冻结业务观察","forward":"MP.packages.trust","reverse":"MP.upgrade.preview","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.mailpit","behavior":"mailpit.config-log","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["CONFIG","FILESYSTEM","DATA"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/MailPit/Config.vue","expected":"默认配置仅替换草稿，旧修订拒写，日志轮转后拒绝旧身份","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 mailpit.config-log 冻结业务观察","forward":"MP.config.persist","reverse":"MP.logs.rotate","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.mailpit","behavior":"mailpit.dual-listener-inbox","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["PROCESS","LIFECYCLE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/MailPit/index.ts","expected":"双监听归同一服务，端口占用拒启，释放后重试和停止均可完成","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 mailpit.dual-listener-inbox 冻结业务观察","forward":"MP.service.direct","reverse":"MP.core.failure","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.mailpit","behavior":"mailpit.entry-rows","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["UI","WORKFLOW","CACHE","PERFORMANCE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/MailPit/Index.vue","expected":"正式入口选择有效版本，重开沿用未变化程序的探测结果","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 mailpit.entry-rows 冻结业务观察","forward":"MP.core.entry","reverse":"MP.cache.restart","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.mailpit","behavior":"mailpit.releases","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["NETWORK","FILESYSTEM","CACHE","PLATFORM","UI"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/MailPit/index.ts","expected":"静态传输跨页可取消并重试，卸载取消保留进程，确认仅移除目标程序并保留数据库","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 mailpit.releases 冻结业务观察","forward":"MP.versions.change","reverse":"MP.static.cancel","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}

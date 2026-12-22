# module.mailpit 增量前审

起点 58dcf162，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。主仓已有跨目标未提交改动（含 ManagerTable、UpgradeDialog、主题和 STATUS），Mailpit 文件干净。独立 /root/pre 从固定原版独立提取后与主清单互核，认可进入实现。沿用 [原版实跑](mailpit-service-pre.md) 与 [日志及恢复反例](mailpit-service-post.md)。

- CLOSED 双端口归属、临时/显式 SQLite 生命周期、日志确认期间改目标与轮转。保留实际计划的 webroot 和日志，避免 Index.vue / Logs.vue 的 includes 误读注释。MCP 文件列表仍是默认日志。涉及改动的分支另测。
- DELTA 入口、默认选中、无安装跳版本、错误行、备注、PATH、alias、行操作、浏览器交接、组、Tray、MCP。dd1b66f6 离线优先，无可解析版本再回退，避免用失败结果污染缓存。86ff55af/c1e56ebc 早退诊断不得泄露配置。原版插件和 Podman 另有注册及配置，不接管本机 Mailpit 实例。
- NEW 版本页走 VersionManager，StaticController + Packages 持有单模块下载、目录快照和取消，验证发布后才算已装。版本缓存和卸载只认私有 packages/mailpit-X 的收据，不删除旧 app 或数据库。源码 Fn.ts 的 xattr 不扩展到用户文件。Brew 只用 Direct mailpit，CatalogOperations/TerminalSessions 持有 PTY，隐藏重连，完成后刷新，刷新失败不回滚安装。退出回收，MacPorts 不适用。
- NEW Config.vue 44 项按原顺序，原文与常用共用 DocumentController 修订和草稿，精确键即时回写，避免防抖丢失、MP_TAG 前缀误删和值内等号损坏。保留回环、私有文件与外发保护。复核 ⌘S、未改跳写、重启、导入导出、TLS/认证/POP3、转发边界。独立源审不等于实测。

## 用户定界后的增审

独立 /root/pre 再核固定提交，适用 mailpit.dual-listener-inbox、mailpit.entry-rows、mailpit.config-log、mailpit.releases、mailpit.brew。用户要求“完全对齐到原版”，随后明确模块自身功能与模板问题不归 FlyEnv 负责。此前本地模式限制由此修订。保留原版 macOS 模板与 44 项默认值，三处 0.0.0.0，未指定持久数据库；手工 MP_、远程地址、外部文件由 FlyEnv 传递，Mailpit 解释。只测配置交接、启动管理、文件授权与显示，不对外发送数据，不以第三方业务结果设门禁。保留 PID 与日志身份约束。原版 cwd 为 bin 所在目录，Rust 沿用既有私有工作目录以保留相对 data、logs、inputs 文件位置并隔离升级和卸载。原版固定 HTTP 根链接按实际运行计划增强。

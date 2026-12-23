# Nginx Homebrew 常驻底栏移除

macOS arm64，Rust f5464dd619b6bc377b192516378e0ddb5f3015f0 → dfe2ec11a6fc945bf8ade1931d7d048ca316e07a。用户指出版本页多出固定 nginx 和四个按钮，要求处理。起点已有的四份用户文件未改。

## 原版与实现

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 Nginx/Index.vue 未传 footer。VersionManager/index.vue 和 setup.ts 仅在有对应任务时提供取消或确认。brew/index.vue 按行展示安装、更新或卸载，缺管理器时显示引导。a9c8714d 与 cbdebb26 的任务终端、升级确认保留。

旧 Rust 在版本来源和行操作之外传入固定公式 brew provider，公共组件据此额外创建工具栏。早期 package-row-actions-pre.md 记录了这项兼容，旧测试还要求它存在。本轮删除 Nginx 这套注册和专属控制器实例。目录操作仍由 CatalogOperations 持有，任务继续由原终端管理，切页保留，完成、失败或取消按原逻辑回收。保留公共旧 provider 契约和底层终端测试适配，不改其他模块或 Rust 权限。

## 实窗回归

- `python3 -B tests/ui/verify-nginx-catalog.py` 在修改前因额外按钮数量为 1 失败。修改后通过，目录查询失败、刷新、取消、私有 PTY 退出 23 及再次读取均覆盖。公共断言在表格行可见后要求仅一条 nginx 操作行且四个旧按钮均为零。
- `python3 -B tests/ui/verify-server-package-rows.py --modules nginx --mode both --screenshots-dir OUTPUT` 通过。[系统目录只读](brew-table.png)显示 1.31.11 可用、1.27.5 已安装，行内更新、卸载仍在。临时管理器完成安装、卸载，MacPorts 分支通过。
- [缺少 Homebrew](brew-missing.png) 使用 verify-brew-setup.py 的 profile(base, False) 隔离环境，重置临时 module-visibility.json 为默认模块及 onboardingVersion 1。App.tsx 进入 Nginx → Version → Homebrew，执行 missing(False)，验证唯一 brew-install 可用、无 brew-version、brew-uninstall、brew-shell。未点击安装。
- `python3 -B scripts/verify-redis.py --terminal-target macos --screenshots-dir OUTPUT` 三个 PTY 会话的输出隔离、切换和退出回调通过。仅在测试宿主提供同名 shell，正式页无此入口。
- `nsh check` 与 `python3 scripts/check-architecture.py` 通过。verify-package-sources.py 的独立剪贴板流程本次未执行。未重新打包，Windows、Linux 未测。

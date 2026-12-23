# COMPLETE — module.nginx macOS V1 · arm64

2026-12-24 [旧版静态安装](../evidence/macos/module.nginx/original-installations.md)沿用 FlyEnv 标准路径和卸载入口，无需补写新版收据。

2026-12-23 macOS arm64 [Nginx 配置工具栏](../evidence/macos/module.nginx/config-toolbar.md)已移除右侧三个按钮，保留快捷搜索。

[保存与全局 Toast](../evidence/macos/module.nginx/global-toast.md)覆盖保存、另存和错误反馈。

[MacPorts 版本页](../evidence/macos/module.nginx/port-notice.md)隐藏索引超过两周的提醒，保留其他诊断。

[Homebrew 版本页验收](../evidence/macos/module.nginx/brew-footer.md)覆盖常驻底栏移除、包操作与缺管理器引导。

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。Rust 起点 def1b833c7ae00cd2cd6a108125ec22c2a5e0468，续验起点 b328ff58c79ed4be4a11408da9075b5deb653d6f。原有四份任务与规范文件的指纹保存在[独立前审](../reviews/module.nginx-pre.md)。代码及验收提交 8c298705e7ae6cb7100bdaad47e9e4c191264be2，最终生产文件摘要见[冻结验收记录](../evidence/macos/module.nginx/final.md)。

[清空日志提示复核](../evidence/macos/module.nginx/toast.md)覆盖双日志成功、取消及权限失败。[公共提示动画](../evidence/macos/module.nginx/toast-motion.md)记录进出动画的原生中间帧验证。

## 旧版数据目录

macOS 正常入口按原版全局路径读取配置、默认副本、日志及已下载版本。两端使用同一份数据，保存与清空操作会影响原版。显式 FLYENV_POC_HOME 仍隔离工作文件。见[增量前审](../reviews/nginx-config-log-delta.md)和[实窗证据及复测命令](../evidence/macos/module.nginx/alignment.md)。以下为此前的迁移基线。

## 范围与结果

- 本体 CLOSED 0，DELTA 25，NEW 12。37 项均已核验，74 条双向断言通过。共享 version.static-table 单列两条。只核 Nginx 在 macOS 的正式入口及其直接消费者。未验 Windows、Linux、其他架构和发行签名。
- [前段记录](../evidence/macos/module.nginx.md)保留每轮失败与修正。当前以[最终后审](../reviews/module.nginx-final-post.md)、[34 项场景索引](../acceptance/module.nginx.json)和[十个公共探针](../evidence/macos/module.nginx-probes.json)为准。按实际入口增加文件交换、原生面板、缓存、协议。共享回归复用已核实的旧证据。
- 配置模板和恢复、PHP 站点、MIME、安装发现、版本切换、下载和缓存、注销进程与日志均使用隔离目录。启动不再备份当前用户不可写的 root 日志，按[用户决定](../approvals/module.nginx-log.json)保留原件并提示失败原因。实际反例使用普通账户的只读文件。未提权，未改系统包或用户配置。
- 版本偏好增加可选身份和专属 versionProfile。卸载复用 removalIdentity 与确认字段。受管目录在确认后被替换时拒删。旧客户端缺少必要身份时安全拒绝。重启保留先检查配置的既有保护，切换版本等待旧进程退出。工作进程由 Rust 监督，前台启动检查 PID 回执、进程归属及本轮日志，前端同次启动共享 360 秒预算。退出时回收受管实例、下载和终端。
- 正式窗口核对 [800](../evidence/macos/module.nginx/tabs-800.png)、[1200](../evidence/macos/module.nginx/tabs-1200.png)、[1500](../evidence/macos/module.nginx/tabs-1500.png) 和[权限失败](../evidence/macos/module.nginx/start-message.png)。保留原生标题栏、字体与编辑器边距差异。官网跳转由实际浏览器标签验证。Homebrew 与 MacPorts 使用真实只读查询，变更及失败使用私有管理器和真实 PTY。未执行系统升级。冻结运行实例验证关键路径，本轮未打发行包。

## 授权维护与回归

Neo4j 使用已有服务代次字段，修正共享状态的可选声明。ohmyrust 生产错误与测试辅助函数误判处理见[维护记录](../evidence/macos/ohmyrust.md)和[39 项独立复核](../reviews/ohmyrust-post.md)。未开始其他模块迁移。JSON 的 Finder 定位和 720 pt 分栏重开在延长测试驱动等待后单独通过。

ohmyrust audit 在 955 个文件中报告 0 错误、0 豁免。212 条非阻断提示包括 138 个布尔参数、42 个生成代码 allow、21 个克隆密度、5 个长文件、3 个异步文件中的同步引用、2 个本地 flyenv-git 路径误报、1 处 Consul 退出诊断。三处同步引用分别为两个类型名和同步函数中的路径规范化。保留现有接口、退出诊断和生成代码。

额外全仓检查发现本轮新增的发送结果空闭包、两处多余的 Ok 和问号、测试断言格式，均已纠正。8 个相关包的全部目标 Clippy 严格检查通过。应用、原生扩展、平台、核心与插件进程的生产目标 Clippy 也已通过。五个模块的库测试 53 通过、5 忽略，另验插件参数测试。全仓 cargo fmt --all -- --check 仍有 11 个文件在续验前已有的格式差异。全仓 Clippy 的其他报错涉及未改动的工具转换器、llama-cpp 插件和 AI CLI 协议测试，本轮未扩大到这些无关实现。未运行 L3 发行回归。

## 复核入口

无活动工作包、未决目标断言或阻塞。独立后审与主审均通过目标门禁和 40 项自测。复核可在 rustup stable、独立临时根中执行 `python3 scripts/check-migration.py --target module.nginx --self-test`。各场景的独立结论见对应行为的 reviews.post。完成后停止，不进入下一目标。

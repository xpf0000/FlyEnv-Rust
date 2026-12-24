# 配置和模块日志工具条 · macOS arm64

Rust 起点 8d23452e，代码 47e2f7cb。原版 c39c72df 的 src/render/components/Conf/{index,drawer,tool}.vue 复用文件按钮组，Log/tool.vue 提供打开、刷新和清空，编辑器负责查找。本轮用户要求“搜索也是用图标按钮”“不要有些模块显示搜索和刷新，有些不显示”。据此覆盖旧版按钮可见性，保留编辑器、文件操作和确认流程。

公共 Configuration 和 LogView 都使用 FileSearchRefresh。配置常用设置搜索会转到源码，刷新调用文档加载。无内容可搜时禁用搜索，允许重读的文档仍可重试。模块日志左侧打开、清空，右侧搜索和刷新。无日志时右组仍显示且禁用。独立应用日志窗口保留旧布局。

## 实窗和回归

- 隔离 FLYENV_POC_HOME，英文浅色，PATH 含 FrankenPHP 1.12.2。App.tsx 进入 FrankenPHP，打开[配置](file-tools/config.png)，缩至 [800×600](file-tools/compact.png) 点放大镜，出现 config-find。临时目录 frankenphp/frankenphp-1.12.2-start-out.log 写入一行测试文本，[日志](file-tools/log.png)显示该行且仅一个刷新按钮，点击搜索出现 log-search。这组截图核对布局，启动输出另见[模块证据](frankenphp-native.md)。
- nsh check、nsh test tests/ui/FileSearchRefresh.test.tsx --target macos 两例、python3 scripts/check-architecture.py 通过。
- python3 scripts/check-migration.py --probe module.frankenphp 选 ConfigActionsReview、ConfigScrollbar、LogReader 通过。同一无目标参数的 ConfigScrollbar 命令与输入摘要共用一次结果，更新九份已有回执。另跑 module.nginx 的 NginxUpgrade、module.apache 的 ApacheDefaults 通过。没有重复执行其他服务的安装与启动。
- python3 -Bu tests/ui/verify-nginx-default.py 初次未响应确认，增加取消保留 173、确认恢复 120 后复跑通过。python3 -Bu tests/ui/verify-node-npmrc.py --lang en --screenshots-dir /tmp/ft-node-ui 首轮工具条位置偏高，修正留白后原位置断言与冲突保护通过。打包版、其他平台本次未跑。

[独立后审和影响范围](../../reviews/file-tools-post.md)

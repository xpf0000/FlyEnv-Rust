# Ollama · macOS

../FlyEnv c39c72d 的 src/render/components/Ollama、src/fork/module/Ollama/index.ts 与 macOS.ts、render/util/ModelSize.ts、ServiceStart.ts，已对照 [OLP01–13](../reviews/ollama-pre.md)。不涉及第三方构建。

- OLL1 ai 组 13，图标 28，服务、托盘、启动组。按 Index.vue 的 Service、Manager、ModelsVM、Config、Logs 顺序与 checkVersion。无版本时切版本管理。
- OLL2 自定义和默认路径、去重、缓存。--version 合并标准输出、错误，client version is 优先。软件只接 Homebrew 与官方 Static，官网 ollama.com/download。one-env mac arm 首次 3 条含 rc，按 URL 定归档扩展，验证官方摘要，保留受管回执、取消清理。
- OLL3 ollama.conf、ollama.conf.default 初始化为空，只在无当前文件时创建。Config.vue 常用 14 项，隐藏 OLLAMA_HOST，保留原文、注释、额外等号和未知项。Logs.vue 当前版 start-error，配置及全部 out/error 的文件元数据另随 MCP 验收。
- OLL4 所选二进制在父目录执行 serve。按原版覆盖 OLLAMA_，等待 2000ms 早退，监管拥有的实例并确认退出。只实测回环高端口、独立 HOME 和模型目录。
- OLL5 模型卡、搜索链接、本地和库。选中安装 list 首行后取名称和第三列。库 ollama_models 一小时非空缓存，保留顺序。实查 258 组 7610 条。59 点虚拟树、150/120/120、搜索父子匹配及自动展开。大小颜色继承共享 ModelSize 和历史边界，硬件报告仅用必要字段。
- OLL6 复制命令与执行分开。只对运行实例可执行子项 pull 或 rm，固定 argv、应用代理。PTY 由模块持有，离页重挂，取消等待退出，结束确认后刷新本地，防止晚到结果覆盖。清理仅限本轮隔离模型。
- OLL7 OLP12 的公共 AI 浮钮单独验证，包括设置、tags、chat、许可、流式解析、取消与历史。不能由五页证据代替。

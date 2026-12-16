# Podman 原版窗口基准

在 FlyEnv-Rust 根目录运行 `sh docs/v1/evidence/macos/original/podman/run.sh` 复拍并校验。复拍需要 macOS、2× 显示、相邻 FlyEnv 仓库及其已安装的 Electron 依赖。仅核对保存结果时运行 `python3 -B docs/v1/evidence/macos/original/podman/verify.py`。

从 FlyEnv 提交 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 归档原始源码。沿用 tests/parity/original-renderer 中的 Composer 宿主、Element Plus、全局样式及 XTerm。隐藏窗口仅挂载 Podman 的 aside.vue 和 Index.vue，由原版 PodmanManager 驱动子页面。原版 core/VueExtend.ts 经 core/Base.ts、YbBaseDialog/dialog.ts 加载 YbBaseDialog/index.vue 中的全局弹窗样式。这里显式引入同一 Vue 文件，使弹窗的正文可滚动，页脚保持可见。复拍在临时目录中进行，结束时自动回收源码和依赖副本。

英文浅色 1200×800 展开侧栏，中文深色 900×800 折叠侧栏，每个窗口 67 帧。以 shots/layout.jsonl 中的逻辑坐标与字号对照。shots/renderer.log 记录模拟边界的原始请求与命令，shots/sha256.txt 记录各 PNG 的校验值。

## 状态与操作

- 未安装、启用 Homebrew、等待刷新、安装中和完成。原版 reinit 会重置 inited 和 loading，等待期间主内容为空。
- 版本 6.1.2，机器空列表、添加、必填校验、切换 5.0.0 验证 Rosetta 禁用。恢复 6.1.2，检查默认运行机器、已停止的 lab、菜单、编辑、启动中与启动完成，再停止 lab、切回默认机器并刷新。关闭添加框后按实际可见窗口计数。machine-legacy 延续上一帧的必填提示，Rosetta 行在表单首屏下方，其禁用状态核对 layout.jsonl 中的 el-switch is-disabled。
- Compose 不可用、Preview 和 Tools 列表、新增、菜单与编辑。动作列超出视口时先横向滚动。生成器包含空选择、Web 分类、公共字段以及 composeBuild.vue 中七个分类可选的 26 个服务。逐项单选、展开并滚动到该服务，另从 Apache HTTP Server 打开 YAML 预览。这里未向磁盘生成项目。
- 镜像列表、添加、预设、菜单、确认删除及移除后的单行。刷新从固定数据恢复 alpine:3.20 和 httpd:2.4，再将前者重命名为 local/preview:latest，记录打标签和移除旧标签的命令。
- 容器列表、创建、镜像选择及三类追加字段、运行中 preview-web 的菜单与详情首尾、已停止 preview-job 的菜单。

## 对照边界

b5836e12 涉及连接刷新和按连接删除镜像，核对 imageRemove 的连接名、URI 和完整镜像 ID。7e0afd97 涉及数组形式的命令。d0bda996 和 391effd9 涉及 Rosetta 版本限制与命令参数。原仓 scripts/podman-connection-test.ts 与 scripts/podman-list-parse-test.ts 用 Node 24.14.0 独立运行通过。截图只验证 Vue 在指定输入下的表现和调用，未验证真实机器上的后端执行。

数据、文件、Storage、IPC 及 PTY 由 podman-adapters.mjs 模拟。所有路径、连接、PID、端口及时间均为样例。安装、启动、停止、删除和打标签只记录请求并按场景返回结果。没有运行包管理器、Podman、虚拟机或容器，没有连接 socket、开放端口、提权或修改系统配置。

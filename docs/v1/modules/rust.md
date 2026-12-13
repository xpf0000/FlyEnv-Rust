# Rust

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，macOS arm64。直接核对 render/components/Rust/{Module.ts,aside.vue,Index.vue,rustup.vue,setup.ts}、LanguageProjects、VersionManager、main/core/IPCHandler.ts、fork/module/Rust/index.ts 及 Base/index.ts。

| 编号 | 业务行为和验证 |
|---|---|
| RST1 | language 19，29 含 6 内边距的图标。项目侧栏、托盘、四个标签 Rust Projects / Rust项目、服务、版本、Rustup。项目无创建页。 |
| RST2 | #691 分别 trim CARGO_HOME 与 RUSTUP_HOME，空值回退 ~/.cargo 和 ~/.rustup。自定义目录、AppDir/rust/版本、RUSTUP_HOME/toolchains 真实子目录、AppDir/rust-版本、PATH 和 Homebrew。去重后 rustc --version 取 rustc 后 2–5 段，夜版后缀不计。保留缓存、批次、失败隔离与路径失效。 |
| RST3 | 语言项目七列，服务项目默认 14 项菜单，配置和终端按行裁剪。Sublime 后 RustRover 经 rustrover://open?file= 与编码路径。验证独立版本绑定、组与侧栏、配置和日志、启动与退出。服务页进入扫描，六列、环境、备注、别名。工具链无软件启停、专属配置或日志。MCP 可查询和安装，无服务控制。 |
| RST4 | Static 默认、Homebrew 单公式 rust 和原版 standalone-installers 官网，无 Port 或 SDKMAN。api.one-env.com/api/version/fetch，rust/mac/arm，代理 POST，30 秒，非空目录一小时缓存，命中重查压缩包与 bin/cargo。原版预编译 rust-版本.tar.xz 降一层，有 install.sh 时用 `./install.sh --destdir="./" --prefix="/"` 安装预编译文件到受管目录。以 bin/cargo 判断安装、bin/rustc 探测。校验来源、目录边界、取消、重开、卸载，未授权不修改系统环境。 |
| RST5 | 第四页检查 CARGO_HOME/bin/rustup，并复用空 Static 加载。缺失展示 Install Rustup? 和交互式安装。已装分别读取 rustup toolchain list 与 target list，工具链首字段取目录、首个连字符前取名称，以 bin/cargo version 第二字段关联 Static 版本、默认识别 (active, default)、目标识别 (installed)。版本四列，后三列 150，搜索 188，默认按钮悬停，点击已装版本定位。目标三列，名称复制。两页独立 trim 搜索。版本有搜索时按目录顺序，其余已装优先。刷新读本地，加载或任务期间禁用。 |
| RST6 | 原版 rustup install/uninstall 版本、default 名称、target add/remove 目标。路径前插 rustup 父目录，安装和目标使用代理，首装 sh.rustup.rs 交互。复用私有 PTY、跨页保活重挂、取消停止销毁，首装结束重探 checkRustup，版本、默认和目标操作结束时刷新，确认后销毁并再刷新。只以实际候选校验命令，回归无默认、stable 与数字同版、缺 cargo、失败重试。系统安装和默认变更仅用隔离夹具。 |

历史 b99b0417、e0b0d419、36e08db5、26f18f30、c9264299、eda10004。885e2c2b^ 的 rust-windows-install-test 仅复用自定义和受管根顺序、返回成功前即时标记 installed 等通用断言。043533fa^ 版本缓存、在线缓存、安装同步及 bae40f9f 多端口适用。项目命令由项目 ID 管理，传输由模块 transfer 管理，包管理器与 Rustup 各自终端持有至退出。第三方构建不属于迁移范围。

[原版 24 张中英文窗口与 DOM 测量](../evidence/macos/original/rust-pages/README.md) · [独立盲审与核对](../reviews/rust-pre.md)

# macOS 原版 Rust 页面实拍

从 FlyEnv-Rust 仓库根运行以下命令。相邻 `../FlyEnv` 需已有 Electron 及原版依赖。

```sh
python3 -B tests/parity/original-renderer/runtime-pages-probe.py --module rust \
  --screenshots-dir docs/v1/evidence/macos/original/rust-pages
```

本次在 macOS arm64 执行成功，共 24 张。英文浅色窗口 1200×800，PNG 为 2400×1600。中文深色窗口 900×800，PNG 为 1800×1600。每组均实际切换四个标签。侧栏以展开或折叠宽度占位。

| 页面 | 英文浅色 | 中文深色 |
|---|---|---|
| Rust 项目 | [列表](original-en-rust-list.png)、[菜单](original-en-rust-menu.png) | [列表](original-zh-rust-list.png)、[菜单](original-zh-rust-menu.png) |
| 服务 | [版本列表](original-en-rust-service.png) | [版本列表](original-zh-rust-service.png) |
| 版本管理 | [Static](original-en-rust-static.png)、[Homebrew](original-en-rust-homebrew.png) | [Static](original-zh-rust-static.png)、[Homebrew](original-zh-rust-homebrew.png) |
| Rustup 未安装 | [提示](original-en-rust-rustup-missing.png) | [提示](original-zh-rust-rustup-missing.png) |
| Rustup 版本 | [默认与悬停](original-en-rust-rustup-versions.png)、[搜索](original-en-rust-rustup-version-filter.png) | [默认与悬停](original-zh-rust-rustup-versions.png)、[搜索](original-zh-rust-rustup-version-filter.png) |
| Rustup 目标平台 | [列表](original-en-rust-rustup-targets.png)、[搜索](original-en-rust-rustup-target-filter.png) | [列表](original-zh-rust-rustup-targets.png)、[搜索](original-zh-rust-rustup-target-filter.png) |
| Rustup 终端 | [执行中](original-en-rust-rustup-running.png)、[结束待确认](original-en-rust-rustup-complete.png) | [执行中](original-zh-rust-rustup-running.png)、[结束待确认](original-zh-rust-rustup-complete.png) |

## 复核要点

探针在临时目录解包原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，克隆依赖并使用隔离的 Electron 用户目录。实际挂载 `src/render/components/Rust/Index.vue` 引用的公共项目、服务、版本组件与 `rustup.vue`，沿用原版样式、Element Plus、`Rust/setup.ts` 和 `util/XTerm.ts`。详见 [DOM 测量记录](runtime-pages-renderer.log)，每项依次为类名或标签、文字前 52 字符、左上角坐标、宽高、字号与颜色。下列尺寸均为逻辑像素。

- 项目表七列合计 940，向右滚动后悬停首行操作。菜单 14 项，RustRover 位于第 12 项。探针点击后核对传入的项目路径和应用名。服务表六列，路径列英文宽 282，中文宽 217。
- 版本来源依次为 Static 和 Homebrew。官网按钮指向 [Rust 独立安装包页面](https://forge.rust-lang.org/infra/other-installation-methods.html#standalone-installers)。服务记录使用 `bin/rustc`，Static 记录使用 `bin/cargo`。
- 两种语言在 Rustup 缺失时均显示 `Install Rustup?`。可用时，版本表合并静态目录和工具链记录。1.85.0 为默认，1.84.0 已安装并在悬停时可选为默认，1.83.0 未安装。输入 `1.84` 只保留第二行。目标平台表将已安装的 `aarch64-apple-darwin` 置顶，输入 `wasm` 只保留 `wasm32-unknown-unknown`。两表均核对了点击名称时传给系统的目录或复制文本。
- Rustup 版本表首列宽英文 432、中文 367，目标平台表首列宽英文 582、中文 517。其余各列均宽 150。两种搜索框均为 188×24。

## 验证边界

项目、服务、软件目录、工具链与目标平台均由内存夹具提供。浏览器、目录、剪贴板和 IDE 操作只记录参数。终端 IPC 只记录 Vue 发出的命令并回放测试文本。探针核对添加目标后取消、修改默认版本后收到模拟结束通知并确认、选择未安装版本后取消三个流程。终端中的 `Fixture complete` 来自测试回复。未启动系统终端、执行 Rust 命令、构建或安装软件，未更改系统或用户配置。这些截图只用于原版视觉和交互对照。

另以相同脚本省略 `--module rust`、输出到临时目录复跑原有四模块的 44 张实拍。断言全部通过，DOM 测量记录与 [原有记录](../runtime-pages/runtime-pages-renderer.log) 逐字节相同。41 张 PNG 逐字节相同，其余中文 Zig Homebrew、Zig Static 和 .NET Homebrew 分别有 8、6、4 个像素不同，最大单通道差值为 6/255。保留原有基准图。

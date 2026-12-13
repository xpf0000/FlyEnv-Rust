# macOS 原版 Gradle 首次安装 SDKMAN 界面

从 FlyEnv-Rust 仓库根运行下列命令。使用相邻 `../FlyEnv` 现有依赖，在临时目录解包原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，并为 Electron 设置私有用户目录。

```sh
python3 -B tests/parity/original-renderer/runtime-pages-probe.py --module sdkman-missing \
  --screenshots-dir docs/v1/evidence/macos/original/sdkman-missing
```

macOS arm64 实跑通过。侧栏按原版展开或折叠宽度占位。下列 8 张截图取自原版 Gradle 页面、版本管理组件、SDKMAN 子页面及 XTerm。未改动原有 [已安装英文](../runtime-pages/original-en-gradle-sdkman.png) 和 [已安装中文](../runtime-pages/original-zh-gradle-sdkman.png) 对照图。

| 窗口 | 缺失 | 执行中 | 结束待确认 | 确认后检测到 SDKMAN |
|---|---|---|---|---|
| 英文浅色 1200×800 | [安装入口](original-en-gradle-sdkman-missing.png) | [取消](original-en-gradle-sdkman-running.png) | [确定](original-en-gradle-sdkman-complete.png) | [版本列表](original-en-gradle-sdkman-detected.png) |
| 中文深色 900×800 | [安装入口](original-zh-gradle-sdkman-missing.png) | [取消](original-zh-gradle-sdkman-running.png) | [确定](original-zh-gradle-sdkman-complete.png) | [版本列表](original-zh-gradle-sdkman-detected.png) |

## 交互与度量

1. 从 Gradle 服务页切换到版本管理，选中第四项 SDKMAN。没有 `SdkmanHome` 时仍显示四项来源、Gradle 官网按钮、刷新按钮。正文来自 `src/lang/{en,zh}/versionmanager.json` 的 `noSDKMANFound`。两行提示左上角英文为 (315, 158)，中文为 (80, 158)，高 49.5。蓝色链接为 `#4096ff`。下方安装按钮与首行左侧对齐，纵坐标 227.5，高 32。详见 [DOM 坐标、尺寸及颜色](runtime-pages-renderer.log)。
2. 点击刷新不会请求 SDKMAN 探测或候选列表。点击安装后，原版 `VersionManager/sdkman/setup.ts` 将两条 macOS 命令依次交给 `XTerm.send`。探针断言先请求 Homebrew 安装 Bash，再请求用 Homebrew 前缀下的 Bash 执行 SDKMAN 安装器，同时检查 `execUseOneFile` 和 `reportExitCode` 均为 false。原版 `src/main/core/NodePTY.ts` 在该分支用 `&&` 连接命令，探针只模拟终端回显。
3. 执行中刷新按钮禁用并旋转，原版终端高 532。切换到服务再返回同一来源，未重复发出命令。点击取消发出一次停止请求，回到缺失提示，未触发探测或目录查询。
4. 再次点击安装，内存回复执行结束，底部显示确定按钮。此时尚未重查。确认后原版 `VersionManager/setup.ts` 发出一次 `app-check-brewport`，在接到环境更新前仍显示缺失。探针设置模拟的 `SdkmanHome` 并递增 `envIndex`，原版监听器发起一次候选查询，出现两条 Gradle 版本。

## 验证边界

探针的内容安全策略禁止内联事件。首次尝试点击 SDKMAN 链接被该策略拦截，复跑改为读取真实 DOM 的 `onclick` 属性并核对目标 `https://sdkman.io/`。没有打开浏览器。终端、软件目录、管理器检测和版本列表均使用内存回复。截图中的 `Fixture complete` 是模拟输出。未执行 Homebrew、网络下载、安装器或真实终端命令，未更改用户配置。这些图片只覆盖原版 UI 和列出的事件。

另将输出改到临时目录，省略 `--module` 和指定 `--module rust` 各复跑一次。原有四模块 44 图与 Rust 24 图的交互断言均通过，两份 DOM 测量记录与各自原有记录逐字节一致。11 张 PNG 出现像素差异，其中 7 张各差 1 至 10 像素，另外 4 张是带旋转刷新图标的 Rustup 终端状态。没有覆盖旧图。

# macOS 原版运行时模块实拍

从 FlyEnv-Rust 仓库根执行，使用相邻 `../FlyEnv` 已有的 Electron 和依赖。

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tests/parity/original-renderer/runtime-pages-probe.py \
  --screenshots-dir docs/v1/evidence/macos/original/runtime-pages
```

本次命令成功，两个窗口各 22 张，共 44 张。英文明亮窗口为 1200×800，中文深色窗口为 900×800。PNG 实测分别为 2400×1600 与 1800×1600。文件名为 `original-{en,zh}-{模块}-{状态}.png`。

探针复用 `composer-probe.py` 的隔离 Electron 会话，在临时目录解包原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。实际挂载 `src/render/components/{Erlang,Zig,DotNet,Gradle}/Index.vue`、原版标签与项目、服务、版本表组件，加载原版样式和 Element Plus。保留侧栏占位及展开或折叠宽度，未加载侧栏内容。项目列表横向滚到右端后悬停首行操作按钮，随后切换页面与版本来源。断言覆盖标签顺序、项目表七列及服务表六列、菜单项数、服务页请求模块、来源选择与行数、官网按钮及发出的网址。

| 模块 | 项目列表和菜单 | 服务 | 版本来源 |
|---|---|---|---|
| erlang | [列表](original-en-erlang-list.png)、[菜单](original-zh-erlang-menu.png) | [服务](original-zh-erlang-service.png) | [Homebrew](original-en-erlang-homebrew.png)、[MacPorts](original-en-erlang-macports.png) |
| zig | [列表](original-en-zig-list.png)、[菜单](original-zh-zig-menu.png) | [服务](original-zh-zig-service.png) | [Static](original-en-zig-static.png)、Homebrew、MacPorts |
| dotnet | [列表](original-en-dotnet-list.png)、[菜单](original-zh-dotnet-menu.png) | [服务](original-zh-dotnet-service.png) | Static、Homebrew、[MacPorts 空态](original-en-dotnet-macports.png) |
| gradle | 无 | [服务](original-zh-gradle-service.png) | Static、Homebrew、MacPorts、[SDKMAN](original-en-gradle-sdkman.png) |

## 同状态对照

- 夹具见 `tests/parity/original-renderer/runtime-pages-profiles.mjs`。目录为 `/private/tmp/flyenv-projects/{模块}/`。项目 `api` 停止，备注 Local API，主端口 3000，附加 4000 和 5000。项目 `worker` 为非服务项目，备注 CLI worker。两行各绑定一种版本，第一行版本备注 Local，由应用管理环境变量，第二行在外部 PATH 中。
- Erlang 的英文标题为 Erlang Project，中文为 Erlang 项目。服务表显示 ERTS 15.2.7、14.2.5，Homebrew 表显示 OTP 27.3.4、26.2.5。Zig 与 Erlang 项目菜单各 13 行。.NET 菜单 14 行，原版公共菜单和专属插槽各有一次 Visual Studio Code。两个语言均复现。原版 .NET 未传官网链接，`portinfo()` 返回空对象，探针用空数组展示 MacPorts 空态。
- [测量记录](runtime-pages-renderer.log) 每行以文件名中间的语言、模块、状态开头，后接 JSON 数组。每个元素记录首个类名或标签、截取前 52 字符的文本、x、y、宽、高、字号、颜色。均取 DOM 元素本身，单选项外层的字号不能用作内部文字字号。
- 英文和中文表格左缘分别为 295、60 逻辑像素。两档项目列宽均为 80、300、100、160、80、110、110，合计 940，行高约 49.2。服务列宽为 140、282 或 217、140、100、120、100，行高约 53.2。标题行均高约 53.2。

项目、安装记录、管理器可用性及来源列表均为内存夹具。服务 Setup 和项目存储由测试适配器提供，官网跳转只记录 URL。实拍未连接真实包管理器、查询线上目录、启动项目或 IDE、修改 PATH 或安装软件。这里的结果只验证原版页面及上述交互，不证明新版对齐或系统操作通过。

# Bun 和 Deno 的 macOS 原版页面

对应[前审 BD1–BD4](../../../../reviews/bun-deno-pre.md)。原版固定为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。在 macOS arm64 的临时副本中加载原版 `Bun/Index.vue` 和 `Deno/Index.vue`，由原版 Vue 组件负责导航和排版。Electron 离屏窗口使用英文浅色，逻辑尺寸 1200 × 800，截图倍率 2×。左侧预留 280 点给已单独审查的公共外壳。

| 状态 | Bun | Deno |
| --- | --- | --- |
| 默认项目页 | [Bun Projects](original-bun-projects.png) | [Deno Projects](original-deno-projects.png) |
| 两个外部运行时 | [1.3.14、1.2.23](original-bun-service.png) | [2.9.9、2.4.5](original-deno-service.png) |
| Static 均未安装 | [5 行](original-bun-static.png) | [10 行](original-deno-static.png) |
| Homebrew | 原版无入口 | [deno 2.9.9 未安装](original-deno-brew.png) |

[DOM 实测记录](bun-deno-renderer.log)按页列出表头及列宽，随后记录控件类别、坐标、宽高、控件自身是否水平溢出。主卡片位于 (294, 88)，尺寸 884 × 692。项目页有搜索框、添加入口和 No Data。七列合计 940 点，超出表格可见宽度 882 点。Path 和 Comment 标题省略，Operation 右端被裁切。此处记录原版限制，新版仍需保持操作可达。Service 表行高约 53 点，外部运行时均无当前标记，无独立启停按钮。Static 行高 59 点。

项目、已发现运行时、PATH 及 Deno Homebrew 使用合成数据。Static 固定回放本轮原版接口 `/api/version/fetch` 的 mac/arm 版本与下载 URL。探针断言页签顺序、表头、项目空态、运行时路径、来源和安装状态，截获两条 Releases 主页请求、各首行 ZIP 复制及 `brew install deno` 复制。没有改写系统剪贴板、执行安装、启动项目或修改用户环境。此组只证明原版渲染和交互请求，新版同状态对照与系统操作另验。

## 复现

在仓库根使用已备有原版依赖的相邻检出。探针在临时目录中加载原版，截图留在指定目录。

```sh
python3 tests/parity/verify-original-renderer.py --original-checkout ../FlyEnv \
  --views bun-deno --screenshots-dir "$(mktemp -d)"
```

可加 `--bun-deno-fixtures DIR`，从该目录读取 `bun-profiles.json` 和 `deno-profiles.json`。每份 JSON 的 `rows` 提供 version、path、bin、enable。可选 `path` 为 PATH 目录列表，`staticInstalled` 为已安装的 Static 版本列表，`brewVersion` 为 Deno 可用版本。可选 `projects` 为项目数组，使用 id、path、comment、binVersion、binPath、binBin、projectPort、additionalProjectPorts、isService、state.isRun 和 state.running。只用隔离测试数据，勿传入环境变量值和凭据。

另用每模块两条项目记录验证运行和停止外观、附加端口及按路径筛选，已通过。复跑共享组件的 `--views node-projects` 宽窄窗口检查也通过。上述重复截图未入库。

## 与 AppKit 首轮同状态的补图

| 页面 | Bun | Deno |
| --- | --- | --- |
| 两项目停止 | [Bun](matched/original-bun-projects.png) | [Deno](matched/original-deno-projects.png) |
| 两项目运行 | [Bun](matched/original-bun-running.png) | [Deno](matched/original-deno-running.png) |
| 运行时列表 | [Bun](matched/original-bun-service.png) | [Deno](matched/original-deno-service.png) |
| 第一项创建的项目日志 | [Bun](matched/original-bun-log.png) | [Deno](matched/original-deno-log.png) |

[补图测量](matched/bun-deno-renderer.log)保留双运行项目、三行 Deno 和抽屉读数。停止和运行行高均为 49.1953125 点。两组版本页与上方空项目基准的 PNG 文件逐字节一致，直接复用。

新一轮可用 `tests/ui/verify-bun-deno.py` 导出的两份 `*-profiles.json` 在临时目录回放。只复制隔离测试数据，保留项目显示顺序、路径、备注、端口和绑定。按实拍补齐导出文件未含的外部运行时行。本轮在 Deno 的 rows 首位补 `version=2.9.9`、`path=/opt/homebrew/Cellar/deno/2.9.9`、该目录下的 `bin/deno`、`enable=true`。path 数组只需保留相关的 `/opt/homebrew/bin`。运行时行与项目记录分别回放，项目仍绑定临时程序。

停止组沿用导出的 projects。运行组对两项设 `state={"isRun":true,"running":false}`，含义为进程在运行、无在途操作。顶层可选 `log` 对象传入列表末项的 `id` 和合成 `text`，分别为 `Started Bun 0`、`Started Deno 0` 加一个换行。第二次带 `--bun-deno-fixtures` 执行同一探针。探针核对每组启停与重启控件数量，直接挂载原版 `LanguageProjects/LogViewer.vue`，断言请求的项目输出文件、双标签、编辑器内容及底部三控件。文件读取和监听由内存夹具隔离。此步骤未从操作菜单进入，也未测试实时文件变更。

具体差异见[独立复核](../../../../reviews/bun-deno-visual.md)。

更多项目操作见[原版悬停、双击快编、菜单、排序和项目环境](project-actions/README.md)。

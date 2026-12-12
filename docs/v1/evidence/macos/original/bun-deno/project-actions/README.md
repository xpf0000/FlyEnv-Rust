# 原版 macOS 项目行操作

依据[项目表独立前审 P1–P3](../../../../../reviews/project-and-service-rows-pre.md)。在 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的临时副本中回放[首轮窗口的两项项目数据](../README.md)。Bun 两项停止，Deno 两项运行且不忙。英文浅色、1200 × 800、2×。表格、快编、菜单、排序、项目环境和消息来自原版 Vue。两模块各测九个状态，保留九张互补截图。[DOM 记录](bun-deno-renderer.log)中每个 controls 数组依次给出选择器、x、y、宽、高、字号、文字色、背景色和透明度，单位为逻辑像素。

| 状态 | 实拍和复验 |
| --- | --- |
| [悬停停止行](original-bun-hover.png) | 行高 49.2，背景 #f8fbff，启动按钮 28 × 28，图标 22 × 22。搜索输入为 171 × 24，字号 12。 |
| [备注](original-bun-comment.png) | 源码的延时为 800 ms。白色浮层宽 167.3、高 48.4，显示完整备注。底下可见重叠的深色表格溢出提示。 |
| [双击快编](original-bun-quick.png) | 行高变为 50.3。主端口、版本和备注分别宽 74、134、54，高均为 32。链接仅预览，服务格留空。运行且不忙的 Deno 项目也能进入。 |
| [选择版本](original-deno-versions.png) | 下拉位于输入框左侧，宽 512.1、高 150，单项高 34。系统选项在前，随后是版本号和完整程序路径。两个 2.9.9 分别保留。 |
| [无效端口](original-bun-invalid.png) | 先关下拉再输入 65536。上方红色消息高 42，链接预览为短横线。保留输入及原绑定，Esc 后恢复原端口。 |
| [更多](original-bun-menu.png) | 七列总宽 940，表格可见宽 882。水平右滚 58 后悬停三点按钮。菜单左上角 (863.7, 212.5)，宽 231.3、高 462.7，无箭头。13 项顺序有断言，每项高 35.6，文字 14，图标 13。底色为 rgba(70,108,153,0.6)。 |
| [打开排序](original-deno-sort.png) | 运行时 Run in Terminal 禁用，文字透明度 0.6。点倒数第二项 Sort，在左侧展开 98 × 265 面板。竖向轨道 6 × 200，滑块直径 20。 |
| [即时换位](original-bun-moved.png) | 原版 `sort.vue` 按列表长度减一再减当前索引定位。点轨道下端，原首项移至末行，行有阴影且去掉下边框，滑块悬停时直径 24。此时未保存。点击卡片标题关闭弹层后，保存回调收到新的列表顺序。 |
| [项目环境](original-bun-env.png) | 点 Project Environment 后载入该目录的 `.flyenv`。宽 900 的右侧抽屉含高 55 的路径栏、685 的编辑区和 60 的底栏。底栏含打开、保存、载入自定义和另存四个工具。 |

## 复现和边界

在[已有双项目回放步骤](../README.md)基础上，给两份私有 JSON 的顶层添加 `"projectActions": true`。每个模块用两条独立的服务项目，主端口有效、绑定明确、备注非空、configPath 数组为空。Bun 使用停止组，Deno 使用运行组并保留两条同版异路径程序。执行下列命令，`FIXTURES` 指向这两份临时数据文件所在目录。

```sh
python3 tests/parity/verify-original-renderer.py --original-checkout ../FlyEnv \
  --views bun-deno --bun-deno-fixtures "$FIXTURES" --screenshots-dir "$(mktemp -d)"
```

探针使用离屏鼠标事件，并分派备注进入、双击、输入和 Esc 等 DOM 事件。仅依靠指针移动时，Deno 的备注气泡曾未触发，加入显式 mouseenter 后复验。菜单和排序使用原版 PoperFix。项目环境内容按 `LanguageProjects/Project.ts` 的 macOS 版本目录格式在内存合成。保存回调只记录内存路径顺序。没有写用户文件、启动服务、终端或编辑器，也未验证真实落盘、合法修改重启、长列表末行和忙态。本轮仅提供原版基准。未启用操作回放时的七张原有基准图逐字节复验一致。

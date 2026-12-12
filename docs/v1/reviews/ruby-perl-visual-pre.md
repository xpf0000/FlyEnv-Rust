# Ruby 与 Perl 原版 macOS 视觉前审

审查人 `/root/etcd_visual`。仅核对原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，未查看新版实现。`ui-reference` 六张图均为 Nginx。4244 与 4262 可核对页签、浅色主卡、来源选择和操作列，另外四张是配置与日志。Ruby 和 Perl 的实际页签与菜单取自各自 Index.vue 和本次离屏实拍。

## 实测基准

1200 × 800，英文浅色，2× PNG。原版 CSS 和组件直接挂载到 #container，左侧留出 280 点。以下尺寸均为逻辑点。两页均为项目、Service、Version 三个页签，项目页默认选中。页签起点 (294,20)，高 38，Ruby 宽 248.47，Perl 宽 241.88。主卡 (294,78)，884 × 702，表头工具栏高 59。首行 y=191.20。

| 状态 | 核对结果 |
| --- | --- |
| 项目 | 标题为 Ruby Projects 或 Perl Projects。Search 输入框 171 × 24，空表 No Data。Path、Links、Port、Version、Comment、Service、Operation 七列宽 80、300、100、160、80、110、110。行高 49.20，940 表宽在 882 视口横滚 58。搜索按首行目录过滤。停止时有启动入口，运行时显示停止和重启，链接变绿，菜单中 Run in Terminal 禁用。 |
| 项目更多 | 滚至最右侧，悬停首行，菜单 (863.68,202.50)，宽 231.32，每项 35.59。服务项目且无额外配置文件时 Ruby 14 项，高 498.31。Perl 13 项，高 462.72。Ruby 在 Open In Sublime Text 与 Sort 之间插入 Open In RubyMine。两页最后均为 Sort 和 Delete。捕获点击参数分别为首行目录和 RubyMine、Sublime。 |
| Service | 页面创建时请求本语言安装列表。Version、Path、Remark、Env、Alias、Action 六列宽 140、282、140、100、120、100，行高 53.20。没有项目启停按钮。悬停首行操作得到 Add To PATH、Set Alias 两项，弹层 (950,204.50)，150 × 71.19。 |
| Version | Homebrew 和 MacPorts 两个来源，组框 (307,97)，161.45 × 22。两者就绪先选 Homebrew，仅 MacPorts 就绪时选 MacPorts，均缺时默认 Homebrew。同一页面切去 Service 再回来保留手选来源。两种来源都验证了刷新和点击名称复制命令。 |
| 来源表 | Homebrew 的 Library、Available version、Installed、Action 宽 156、150、170、406。MacPorts 第二列是 Version，四列宽 442、200、120、120。两表行高均为 49.20。缺失时 Homebrew 展示帮助链接及 Install，MacPorts 给出安装文档。 |

## 入口和边界

- `36e08db5` 接入公共 LanguageProjects，`608cd61a` 将 RubyMine 改为当前菜单项。`src/render/components/Ruby/Index.vue` 通过 openin 插槽扩展，Perl 无此项。`src/render/util/Project.ts` 发送 openPathByApp，`src/main/core/IPCHandler.ts:198–207,423–454` 在 macOS 拦截并将编码后的目录拼到 `rubymine://open?file=`。探针截在 Project.openPath，未打开 IDE。
- 两个 Index.vue 都禁用 Static。Ruby 采用 VersionManager 的默认来源，Perl 显式开启两种管理器。地球按钮实测仍传入 [RubyInstaller](https://github.com/oneclick/rubyinstaller2/releases) 和 [Strawberry Perl](https://github.com/StrawberryPerl/Perl-Dist-Strawberry/releases) 的发布页。没有访问外部网页。点击未装库名时，原版 Homebrew 复制单行安装命令，MacPorts 依次复制 clean 和 install 两行。仅捕获剪贴板入参，未执行命令。
- 参考 `ServiceManager/base.vue`、`ServiceManager/EXT/index.vue`、`VersionManager/index.vue` 及 brew、port 的 setup.ts。项目与运行状态、环境路径、安装行及包管理器数据是内存快照，不证明真实发现、安装、启停或用户路径修改。未改公共驱动，未读写个人项目。

## 复拍

仓根运行[离屏探针](../../../tests/parity/original-renderer/ruby-perl-probe.py)。使用原版已有 Electron 依赖，归档固定提交至临时目录，在副本内复用 Bun/Deno 的离屏宿主与 Vite 配置，结束后清理副本。

```sh
shots="$(mktemp -d)"
LC_ALL=C python3 tests/parity/original-renderer/ruby-perl-probe.py --screenshots-dir "$shots"
```

默认采用 Ruby 3.3.5、2.6.10 和 Perl 5.38.4、5.34.3，各两行服务项目。可追加 `--fixtures <私有目录>` 读取 ruby-profiles.json 和 perl-profiles.json。每份含按展示顺序的 rows、projects、path 数组，可用 brew 和 port 数组覆盖来源行。项目需含原版目录、编号、端口、服务标记、版本绑定与配置列表。来源行含 name、version、installed，按显示顺序排列。截图与 ruby-perl-renderer.log 留在指定输出目录。

初次检查误计了第二行未显示的菜单，改为只读可见项。以外部样本和同数据默认样本分别重放，均得到 18 张 2400 × 1600 原版图。两轮几何记录相同，17 张文件逐字节一致，Ruby 服务菜单图有 11 个 RGB 像素差异，位于左上方边缘。两个缺失来源状态共用模板，只为 Ruby 留图，Perl 同样验证了提示和按钮。没有提交截图或依赖副本。

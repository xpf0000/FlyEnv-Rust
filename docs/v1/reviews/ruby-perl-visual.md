# Ruby 与 Perl 的 macOS 视觉后审

独立审查者 `/root/etcd_visual`。R1 项目菜单和 R3 版本来源的首轮主要差异已修并复验。**PA1 安装行仍缺操作和状态反馈，PA9 仅完成原版视觉前审。** 与[业务后审](ruby-perl-post.md)分别记录，窗口脚本的成功不能代替菜单层数和可读性检查。

## 同数据复拍

先用[离屏探针](../../../tests/parity/original-renderer/ruby-perl-probe.py)复拍 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，再核对原生窗口、两份日志及[窗口脚本](../../../tests/ui/verify-ruby-perl.py)。工作树基于 `878dd6e`，包含未提交改动。英文浅色，窗口 1200 × 800，PNG 2400 × 1600。下列尺寸均为逻辑点。原版左侧 280 点留白，只比较内容区。[前审](ruby-perl-visual-pre.md)记录了源码、历史与 ui-reference 的适用范围。

```sh
window=/tmp/flyenv-rp-final.DSJ4Uc8m
shots="$(mktemp -d)"
LC_ALL=C PYTHONDONTWRITEBYTECODE=1 python3 tests/parity/original-renderer/ruby-perl-probe.py --fixtures "$window" --screenshots-dir "$shots"
```

首轮原生 `/tmp/flyenv-rp-window.CEWuF0XE`，对应原版 `/tmp/flyenv-ruby-perl-post.foTLVAvv/shots`。复验原生路径如上，对应原版 `/tmp/flyenv-ruby-perl-post.foTLVAvv/final/shots`。两轮各 18 张原版图，ruby-perl-renderer.log 几何和断言输出一致。复拍需将 window 指向同轮窗口测试导出的 ruby-profiles.json 与 perl-profiles.json 所在目录。原版项目、运行态、PATH 与包管理器为内存快照。原生首轮 ruby.log 和 perl.log、复验 run.log 均记录双版本项目、HTTP 回包、日志、私有来源、退出清理与重开通过。本次审查没有再启动原生窗口、服务、外部 IDE 或包管理器。

| 语言 | 项目表由上到下，端口为首轮 → 复验 | Service 由上到下 | Homebrew 和 MacPorts 的未装行 |
| --- | --- | --- | --- |
| Ruby | 2.6.10 / 52388 → 53428，3.3.5 / 52387 → 53427 | 3.3.5，2.6.10 | ruby、ruby@3.3 和 ruby33、ruby26 |
| Perl | 5.34.3 / 52378 → 53818，5.38.4 / 52377 → 53817 | 5.38.4，5.34.3，系统 5.34.1 | perl 和 perl5.38、perl5.34 |

## R1 项目页

- 两个模块的项目、Service、Version 顺序相符，项目页默认选中。主卡左上 (294,78)。空表、两行停止及运行时的七列、端口、绑定版本、绿色链接与停止重启入口相符。表宽 940，可视宽 882，右滚 58 后出现完整操作列。Ruby Search 原版 x412.22，首轮原生约 x423.5，均为 171 × 24。原版 Path 表头截断，原生可显示全词。
- 原版首行菜单 (863.68,202.50)，宽 231.32，行高 35.59。Ruby 14 项，高 498.31，在 Sublime Text 和 Sort 之间有 RubyMine。Perl 13 项，高 462.72。两端均断言运行时 Run in Terminal 禁用。原版运行菜单仅检查可见禁用项，未另存图。
- 首轮两张停止菜单均出现两行同时高亮、两个菜单叠字。两张运行菜单只有一层，但白字背景过浅。按原生截图嵌入的 ICC 转为 sRGB，取 (870,400) 的平坦色块。原版停止菜单为 `#90a7c2`，首轮原生双层为 `#c9d2de`，单层为 `#d1d8e2`。首轮脚本只检查目标行操作，未排除另一行同时展开。
- `Projects.tsx`、`ProjectRow.tsx`、`ProjectMenu.tsx` 改为页面持有活动项目 ID。中间复验 `/tmp/flyenv-menu-rp.E8tuHep3` 的 probe-press 与 probe-hover 都只显示首行高亮和一层 Ruby 菜单。该轮仍有浅底问题。
- DSJ4Uc8m 复验两语言的停止和运行菜单，四张均只展开首行，底色均为 `#91a8c4`，无叠字，运行态禁用项可辨。原生左上 (864,201)，宽 232，高度 Ruby 498.5、Perl 463。与原版相比向上约 1.5 点，实色背景上没有原版的模糊透底。标题改为 14 点后 Search 起点 Ruby x412.5、Perl x405，分别与原版相差 0.28 和 0.46。运行图的 Add project 提示来自原生脚本主动悬停。

## R3 版本来源

原版 `VersionManager/index.vue` 在 macOS 使用小号相连按钮。两端仅 Homebrew 和 MacPorts，行名、版本、空的 Installed 与 Install 对应，未出现 Static 或 SDKMAN。原生脚本确认从 Service 返回仍选中 MacPorts。两个 Module.tsx 的发布页与原版探针截获的 RubyInstaller、Strawberry Perl 链接一致。原版管理器缺失提示仅为 Ruby 留图，原生这两种缺失状态没有配对图。

| 测点 | 原版 | 首轮原生 | 复验原生 |
| --- | --- | --- | --- |
| 来源组含外框 | (306,96)，约 163.5 × 24，相连，内部高 22 | (307,88.5)，约 175.5 × 38，有内边距和独立圆角 | (307,96.5)，164 × 22，相连，内部高 20 |
| 地球与刷新可见图形 | 中心 x491.5、1150，16 × 16、22 × 18 | 中心 x506.5、1149，14 × 14、16 × 13 | 中心 x495、1149，16 × 16、22 × 18 |
| 工具栏、表头、前两行下沿 | y137、190、239.5、288.5 | y136、185、234、283 | y136、189、238、287.5 |
| Library 数据起点 | x332 | x320 | x332 |
| 第二列数据起点 | Brew x464，Port x750 | Brew x460.5，Port x746 | Brew x464.5，Port x750 |

原版 Homebrew 四列宽 156、150、170、406，MacPorts 为 442、200、120、120。检查 `UI/Fields.tsx`、`VersionManager/{Index,ManagerTable}.tsx` 修订，小号 Segments、20 和 24 点图标、53 点表头、49.2 点数据行、首列左距 36 和第二列 12 与该窗口原版目标相符。

## PA1 安装行及 PA9 原版弹层

两轮 Service 四张原生图逐一相同。六列顺序和程序行相符，解释器没有单独的启动按钮。原版传入外部目录 /opt/local/bin、/usr/bin，五行 Env 均为橙勾 `#e6a23c`。原生均为绿勾 `#00cc74`，两个模块第二行另有 First match。实际命令首命中可保留为补充说明，需区分外部 PATH 与 FlyEnv 托管。原版悬停首行更多，在左侧 (950,204.5) 出现 150 × 71.19 的 Add To PATH、Set Alias 菜单。原生 `*-service-hover.png` 只显示 Details 提示，`ServiceManager/Index.tsx` 的按钮打开详情。PA1 仍需补入口、来源反馈与交互复验。

另核对 `/tmp/flyenv-pa-probe.OQgTRCPb` 的七张原版图、几何日志和[探针断言](../../../tests/parity/original-renderer/path-alias-captures.cjs)。使用上述复拍命令去掉 `--fixtures "$window"`，增加 `--alias-dialogs` 并指定空输出目录。这里是单独的 Ruby 合成样本，读写、剪贴板和 Finder 都由替身承接。

- 托管行版本、目录及勾为主色，外部行仅勾为橙色。切换托管状态再恢复，菜单仍写 Add To PATH。选 Set Alias 后显示 ruby-3.3.5 Alias。
- 列表 (300,120)，宽 600。空表高 213.70，一行时高 202.89。加号 (316,176.5)，36 × 24。表头从 (316,208.5) 开始，Alias、Path、Action 宽 120、348、100。名称点击复制 ruby33，路径点击定位 alias/ruby33。
- Add、Edit 叠在保留的列表上，同一左上角，600 × 252.5。输入 (346,221.5)，508 × 42。空值提交后红色下划线，Cancel、OK 位于 y324.5，高 32。改名为 ruby335 后，删除按钮下方 (787,318) 出现 124 × 55.19 的 Are you sure? 小确认，含 No 和 Yes，确认后回到空表。

PA9 还需核对原生窗口与真实交互。上述原版探针不覆盖重名、写入失败、其他语言专属字段或真实 shell 配置，边界见 [PATH 与别名前审](path-alias-pre.md)。

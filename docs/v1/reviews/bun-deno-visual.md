# Bun 与 Deno 的 macOS 首轮视觉复核

**项目表未通过，两个模块均需复审。** 在 1200 × 800 常用窗口，原版一行能对照路径、链接、端口、版本、备注、服务和操作。AppKit 把每个项目排成多行，运行后每项占用高度约为原版的 4.5 倍，还缺少行内重启和快捷编辑入口。运行时及版本页的主要数据、顺序和来源相符。

## 证据及边界

独立复核人 `etcd_visual`，2026-12-12，macOS arm64，英文浅色，PNG 为 2400 × 1600。原版固定为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。依据[前审](bun-deno-pre.md)、[原版离屏截图和 DOM 读数](../evidence/macos/original/bun-deno/README.md)、原版 Vue 源码，与 `flyenv-js-appkit.Yd21fn9W` 四个普通窗口的首轮实拍和日志核对。原版仅绘制内容区和实际弹层。侧栏、启动组和公共外壳不计入本次比对。原版尺寸来自 DOM，新版行高按截图 x=300 处横线间隔和 2× 倍率测量。

原生截图对应工作区中的 `tests/ui/verify-bun-deno.py`。核查时 `Projects.tsx` 的 SHA256 前缀为 `e0c5b5395d1e4d7d`，`ProjectFiles.tsx` 为 `556ac0ea28eb8f0b`。本轮 `run.log` 前缀 `0cb84f41a9e523b9`，有 32 组步骤各 1 passed，两个模块均记录 `Archive: False`。本次独立执行原版回放，原生窗口及 PID 采用主审实测，未重复触碰服务。下表为原生图文件名去掉模块前缀后的状态及 SHA256 前 16 位。

| 状态 | Bun | Deno |
| --- | --- | --- |
| empty | `46e14d04b97d11e5` | `302ea791ab7eaf11` |
| projects | `3a0a9900f75f3451` | `05e5b5a2cc88cafe` |
| running | `f8b7c997f63b58e3` | `21725aaab670ecde` |
| log | `d288632beecd9885` | `8d8dee2b41929ee4` |
| service | `17df1eae90671dd8` | `7bfeaa2aebadef32` |
| static | `93ed37efb8d6e20a` | `0522a9d2d9735051` |
| brew | 无此来源 | `b9eb67e6dff00806` |

## 对照结果

- **模块导航与空表**。两边均以 Bun Projects 或 Deno Projects 开始，随后是 Service、Version。内容卡片 x=294、宽 884、下沿 y=780 相同。原版上沿 y=88，新版 y=78。原版保留全部七列表头、No Data、约 170 点的 Search 和文件夹加号。新版隐藏表头，显示 No projects、伸展的 Search projects、刷新及 Add project。
- **停止和运行**。Bun 行序为 1.2.23 / 61831、1.3.14 / 61830，Deno 为 2.4.5 / 62409、2.9.9 / 62408。地址、备注和两条记录的绑定与 AppKit 导出一致。原版行高 49.2，停止时启动图标随悬停显示，运行时链接转绿并常显停止、重启。新版行高分别为 201 和 221，链接始终蓝色，运行时显示 Stop 和 PID。可保留 PID 信息，需补重启与运行链接状态。
- **根因与操作**。`LanguageProjects/Projects.tsx` 只在有记录且宽度至少 940 时显示五列表头。当前卡片不足此阈值。即使加宽，路径与备注仍合并、端口只有链接。当前行上只有启停、日志、按条件配置、编辑和删除。原版 `LanguageProjects/index.vue` 可点路径、双击快速改主端口、版本和备注，提供排序及含复制路径、终端和外部编辑器等操作的更多菜单。未在本轮两模块行上找到相应入口。原版七列合计 940 点，在 882 点视区中最右列有裁切。复验需同时检查操作可达性、长路径与悬停或键盘焦点。
- **Service**。均有 Version、Path、Remark、Env、Alias、Action 六列，无运行时独立启停。Bun 两行，Deno 三行，Deno 首行为 Homebrew 2.9.9，后面是两个临时程序，项目依然绑定临时副本。原版行高 53.2，空备注留白，目录按钮带加号。新版行高 59，空备注为短横线，普通文件夹图标。新版 Env 是说明文本，尚未覆盖原版可点击的 PATH 操作。
- **Deno 的 First match**。首图导出的 JSON 只含两个临时版本。按实拍在原版夹具补齐 Cellar 首行。最初将 Cellar 下的 bin 目录直接列入 PATH 会得到橙勾。核对 `tests/ui/node_window.py` 后改用 `/opt/homebrew/bin` 复拍，原版格子留空。原版 `Tool/path.ts` 解析 PATH 目录，`ServiceManager/EXT/store.ts` 比较程序父目录。新版 `platform/src/discovery.rs` 还检查首个命令的实际目标，故出现绿色 First match。应区分命令优先级、外部目录与应用管理的 PATH。
- **Version**。Bun 只有 Static，Deno 有 Static 和 Homebrew。五行与十行依序相同，四列表头、蓝色 Install、链接、主页和刷新均可见。Static 行高均为 59，首行起点原版 y=207、新版 y=196。Deno Homebrew 使用隔离管理器快照，deno 2.9.9 未安装，首行原版 y≈201、新版 y=186，行高约 49。新版来源选择器更高，标题字号、间距有差异。本页的管理器快照和首行发现的本机程序分别取数。
- **项目日志**。原版直接挂载 `LanguageProjects/LogViewer.vue`，两次都请求正确项目 ID 的输出文件，使用相同测试首行。两边均为右侧 75% 宽度，含 Log、Error Log、深色编辑器及打开、刷新、清空工具。原版编辑区为 (300, 62)，900 × 674。新版增加路径栏、关闭和更多操作，编辑区约为 (309, 128)，882 × 590。核对了首屏文字与行号，未操作原版文件、监听、清空或错误流。

复验需使用同宽、同语言、同状态的空列表、两项停止和两项运行，补测焦点、启停忙态、快捷编辑、排序及末行菜单。窄窗、中文、深色应用主题、真实 PATH 写入、编辑器启动、安装与删除均不由这组视觉结果验收。

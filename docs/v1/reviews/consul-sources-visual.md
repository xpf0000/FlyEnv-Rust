# Consul 三个来源与四标签视觉复核

独立复核人 `etcd_visual`。固定 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。[原版版本页七图及读数](../evidence/macos/original/consul-sources/README.md)来自 `2cd2fb0`，已合入主线 `2334f1c`。对照新版主线 `742c98e` 上正在接入的改动。**英文浅色常规宽度下，三源列表、删除两层和四标签顺序通过本次视觉复核。** 以下范围对应 [CS1–CS8](consul-sources-pre.md) 可见状态，不承担包操作和服务系统验收。

## 对照方法

2026-12-12 macOS arm64，两个窗口均为 1200 × 800，PNG 均为 2400 × 1600。按原版右侧内容区与全窗弹层对照，原版离屏探针没有渲染侧栏。原版读数来自 DOM，原生图通过像素色带估算逻辑点。核对了新版 `src/modules/Consul/Module.tsx`、`ManagedZipSource.ts`、`ManagedRemoval.tsx`、`ManagerTable.tsx`、`PackageSources.ts`、目录操作入口、两份 UI 脚本和实际输出。独立审查使用现有原生截图及日志，未另启原生窗口。

主证据为 `flyenv-consul-sources.fcAJeKYa` 的 `consul-versions-*.png` 和 `run.log`。三个 App.tsx 窗口的 15 组步骤均显示 1 passed, 0 failed，日志 SHA256 前 16 位为 `929118c0b2c38ca4`。下表列出同批图片摘要前缀，让后续重拍可区分。

| 状态 | SHA256 前缀 | 两版对照 |
| --- | --- | --- |
| catalog | `4c8531ba4ab5b37b` | 版本页排第二。Static 初选，随后是 Homebrew、MacPorts，地球和刷新入口在位。均显示同序七行，从 Consul-2.1.1 至 Consul-1.18.2，四列表头一致。 |
| installed | `2a943ef196e69b5b` | 仅 2.1.1 显示绿勾和 Uninstall，其余为 Install。新版首行有悬停底色，行高同为 59。 |
| manual | `d6c263f2c648c087` | Attention、手动处理说明、备注 Release test、右上关闭、警告色 Force Delete、Cancel 和蓝色 OK 齐全。原版标签 Remark 加粗接冒号，新版以空隙分隔。 |
| empty | `59f540b9cb459c88` | 第二层标题 Force Delete，警告含删除所有数据及链接与列表记录的区别，粗体目标完整可见。空输入显示提示，OK 浅红禁用。新版显示输入焦点蓝框。 |
| confirmed | `766fe290fe893d25` | 精确输入后 OK 变为可用红色。两层均在 (300,120)，宽 600。新版第一层高约 214，第二层约 298，原版分别为 205.5、301.5。原版示例路径较长，末位换行，新版临时路径一行显示。新版遮罩较浅。 |
| brew | `08580af6107de76b` | Homebrew 选中，Library、Available version、Installed、Action 布局对应。首列 tap 名末尾省略，2.1.1 未安装，Installed 留空，蓝色文字 Install。 |
| port | `7c2e5ae0ce62139d` | MacPorts 选中，第二列表头变为 Version，consul 1.22.7，Installed 留空，蓝色文字 Install。管理器行高约 49，与原版 49.2 接近。 |

新版内容卡片左边界与原版同为 x=294，顶边 y≈78，原版 y=88。Static 首行起于 y≈196，原版为 207。管理器首行起于 y≈186，原版约为 201。新版分段较高、表头字重较轻。此尺寸下未见控件重叠或遮挡。Homebrew 表头与行采用原版可用版本列及较宽操作列，MacPorts 版本列较宽。对照原版 `cbdebb26` 的 Homebrew 操作列调整及本轮公共表改动，先前的共用 Installed versions、空值横杠及带边框 Install 已消除。

## 与日志和调用链交叉核实

- `verify-consul-sources.py` 对实际系统剪贴板读取后作精确断言。Static 复制发行 ZIP URL，Homebrew 复制 `brew install hashicorp/tap/consul`。静态安装使用预置官方 ZIP，随后移动和还原安装目录，经服务页刷新与重新进入版本页，安装按钮可双向更新。
- 原版管理器图使用隔离快照。原生测试使用临时目录内的管理器程序，取消 tap 后经确认执行一次，验证安装与卸载刷新。原版 `brew/setup.ts` 在空目录首次加载时可能自动添加 tap，新版保留显式确认。该确认和终端未在七图中做视觉比较。
- `catalog/operation.rs` 将系统路径 `/opt/local/bin/port` 标为需提权，`ManagerTable` 对此采用原版短命令。对临时私有管理器则复制已核实、带引号的绝对路径，两行分别为 clean 和 install，不加 sudo。日志覆盖私有入口及跨页保留选择，系统管理器短命令仅作代码核对。未执行系统提权、真实 tap 变更或管理器安装。
- 两层取消后文件仍在，重开输入清空。尾随空格禁用确认，准确输入后删除，再次打开验证选择回退、无关备注和归档保留。原版视觉探针在可用状态选择取消。
- 补测 `flyenv-consul-sources.g463skFD` 的 17 组步骤通过，日志 SHA256 前缀 `096a54787b8fcf88`，另有私有 MacPorts clean、install 和回读完成标记。两轮的 catalog、manual、brew、port 逐字节相同。补测 installed、empty、confirmed 另阅，状态与本表一致，临时目录名有差异。首次日志仅覆盖 MacPorts 目录、取消与返回页面，新增操作结果单独记在补测。

## 普通模块复核

对照 [原版 Consul 四态](../evidence/macos/original/consul/README.md) 与 `flyenv-consul-appkit.lIGStvk5` 六张图和日志。两个窗口 14 组步骤通过，日志 SHA256 前缀 `d9736d917d303d24`。版本同为 2.0.3，节点名一致，本轮临时目录、端口及日志时间与原版基线快照不同。

- Service、Version、Configuration、Log 顺序已经恢复。停止态无 Web 和数据目录工具。运行时显示绿色 Web、主版本目录及编辑、刷新、绿色暂停与重启。新版额外展示运行 PID 和底部状态。程序被替换时可见警告与独立 Stop，PID 70467 仍在，工具区收起。末个安装移走后共享日志仍可见。
- 配置和日志均为浅色窗口配深色编辑器，左下方分别可见五个配置操作和三个日志操作。新版配置多出折叠、搜索和校验等入口，未见原版配置缩略图。日志缩略图可见，软换行位置与语法着色仍有差异。
- 此次未覆盖窄窗、中文、深色应用主题、全键盘与读屏交互、管理器升级和清理、真实系统浏览器与 Finder。入口位置及颜色复核不替代这些项目的验收。

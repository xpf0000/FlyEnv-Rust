# 原版 Consul 版本管理视觉基线

独立采集人 `etcd_visual`，固定 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，探针基线 `daa0042501aa2556fb9dd2de30cb7aef149a9353`。对应 [CS1–CS8](../../../../reviews/consul-sources-pre.md) 的 macOS 来源展示、复制与删除对话框。原版归档由离屏 Electron 在 macOS arm64 本机运行。英文浅色，1200 × 800，PNG 2400 × 1600，左侧预留 280 点。测量单位为逻辑点。

| 实拍状态 | 可复验的视觉和交互 |
| --- | --- |
| [首次 Static](original-consul-versions-catalog.png) | 四个模块标签的第二个为 Version。卡片起点 (294,88)，884 × 692。来源依次为 Static、Homebrew、MacPorts。点击地球图标，收到 `https://developer.hashicorp.com/consul/install`。首行 y=207，行高 59。 |
| [Static 2.1.1 已安装](original-consul-versions-installed.png) | 仅首行打勾并变为 Uninstall，其余六行保持 Install。点击库名后核对复制的是完整的发行 ZIP URL。 |
| [第一层](original-consul-versions-manual.png) | 点击首行 Uninstall，Attention 内显示手工删除说明、备注 Release test 和 Force Delete、Cancel、OK。弹窗起点 (300,120)，600 × 205.5。 |
| [第二层空输入](original-consul-versions-empty.png) | Force Delete 标题、完整不可撤销警告、粗体目标路径和精确输入提示。示例路径折为两行，弹窗 600 × 301.5。OK 为禁用浅红，尾随空格仍禁用。 |
| [第二层准确输入](original-consul-versions-confirmed.png) | 仅输入 `Force Delete` 时 OK 变红可用。实际点击 Cancel 回第一层，再取消第一层。未触发删除。 |
| [Homebrew](original-consul-versions-brew.png) | 未安装的 `hashicorp/tap/consul` 2.1.1。Library、Available version、Installed、Action 宽 156、150、170、406。库名截断，点击仍复制完整命令 `brew install hashicorp/tap/consul`。 |
| [MacPorts](original-consul-versions-port.png) | 未安装的 `consul` 1.22.7。Library、Version、Installed、Action 宽 442、200、120、120。复制两行，依次为 `sudo port clean -v consul` 和 `sudo port install -v consul`。两种管理器首行 y≈201，行高约 49.2，Installed 留空，Install 为蓝色文字。 |

[DOM 读数与复制结果](consul-sources-renderer.log)记录了卡片、行和弹窗的 x、y、宽、高。按固定原版 `Consul/Index.vue`、`VersionManager/index.vue` 及三种来源各自的 `index.vue` 和 `setup.ts` 渲染。原版 `ModuleStaticItem.runCommand` 与 `staticVersionDel` 打开 `ServiceManager/delDialog.vue`。历史 `63e1377a` 对删除身份与精确输入增加约束，`cbdebb26` 将 Homebrew 的 Action 改为最小宽度 210 并增加清理入口。当前行没有已装版本，未出现升级和清理操作。

## 输入和实测边界

- 2026-12-12 实际 POST 到 `https://api.one-env.com/api/version/fetch`，参数为 `{"app":"consul","os":"mac","arch":"arm"}`，返回 2.1.1、2.0.4、1.22.7、1.21.5、1.20.6、1.19.2 和 1.18.2。探针按返回结果固定版本与发行路径，逆序输入并断言原版排序。静态行名称使用大写首字母 `Consul-`。
- 安装、备注、受管目录检查、两个管理器的可用状态及各一条未安装行来自隔离快照。目录按原生私有目录布局输入，实际删除接口禁用。网络、操作系统剪贴板、Finder、终端、安装与 tap 变更均未调用。点击的 URL 与命令由内存记录器接收。没有实测包管理器查询、授权、升级、清理或真实安装。截图覆盖英文浅色常规宽度。
- 以下命令退出 0，原版 checkout 只读，临时渲染目录自动回收。运行测试只需已有的原版 Electron 和前端依赖。

```sh
python3 tests/parity/verify-original-renderer.py --views consul-sources \
  --original-checkout ../FlyEnv --screenshots-dir "$(mktemp -d)"
```

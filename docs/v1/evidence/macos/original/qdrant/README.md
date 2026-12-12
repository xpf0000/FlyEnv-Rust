# 原版 Qdrant 五标签视觉基线

独立采集人 `etcd_visual`，参考 [Q1–Q8 前审](../../../../reviews/qdrant-pre.md)。FlyEnv 固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，FlyEnv-Rust 探针起点为 `da93e5d90d5bbcc29f912ba22557548ab8e3b3d2`。macOS arm64，英文浅色，1200 × 800 pt，PNG 2400 × 1600 px。保留原版首启的深色 Monaco 和左侧 280 pt 外壳占位，评估范围为右侧模块区。

原版 `Qdrant/Index.vue` 实际挂载 ServiceManager、VersionManager、Conf 和 Log。顶层五项顺序是 Service、Version、Configuration、Log、Error Log。[实测记录](qdrant-renderer.log)列出 DOM 的 x、y、宽、高和横向溢出。卡片位于 (294,88)，884 × 692。配置和两份日志的编辑器位于 (303,97)，866 × 605，底栏高 69。

| 实拍 | 独立验证 |
| --- | --- |
| [停止](original-qdrant-stopped.png) | 私有外部目录下的两个程序按 1.18.3、1.17.1 排列。第一行版本与路径高亮。点击第二行版本文字未切换当前路径。无 Web 按钮。 |
| [首次缺少配置](original-qdrant-missing.png) | 只读 YAML。打开、保存、恢复默认、导入、另存均禁用。第六个按钮仍可请求[原版配置文档](https://github.com/qdrant/qdrant/blob/master/config/config.yaml)。 |
| [运行](original-qdrant-running.png) | 第一行显示绿色暂停和重启。标题旁出现绿色 Web 按钮，点击请求 `http://127.0.0.1:6333/dashboard`。对应原版 3fb3ea4a。 |
| [已有配置](original-qdrant-config.png) | 当前程序同级 `config/config.yaml` 完整载入，YAML 可编辑。另点击恢复默认并验证编辑器内容逐字等于 `config/config.default.yaml`，未保存。 |
| [标准输出](original-qdrant-out.png) | 第四个顶层页签选择 `qdrant-1.18.3-start-out.log`。核对 Qdrant 标志、版本、实际控制台地址及完整日志。 |
| [标准错误](original-qdrant-error.png) | 第五个顶层页签选择 `qdrant-1.18.3-start-error.log`。与标准输出相同，编辑器只读，底部有定位、刷新和清空三个按钮。 |
| [版本](original-qdrant-static.png) | 仅 Static。链接请求[官方发行页](https://github.com/qdrant/qdrant/releases)，第三行库名复制 1.18.3 的 macOS arm64 tar.gz URL。1.18.3、1.17.1 从自定义目录发现，Static 两行仍是 Install。 |
| [Static 已安装](original-qdrant-installed.png) | 停止状态，单独将第三行标为已安装，确认 1.18.3 显示绿色勾和 Uninstall。 |
| [确认输入](original-qdrant-confirmed.png) | 原版 `ServiceManager/delDialog.vue` 显示不可撤销警告和目标目录。末尾多余空格时 OK 禁用。取消两层后重新打开，输入已清空，精确输入 `Force Delete` 时 OK 启用。只取消，不调用删除。 |

## 首次打开配置

`Qdrant/Config.vue` 仅根据当前程序位置计算两份配置路径，启动时才由 `fork/module/Qdrant/index.ts` 补缺。原版 `Conf/setup.ts` 的挂载回调和异步文件检查都会触发读取。若检查尚未返回，挂载回调先发起一次读文件。文件检查失败时设置词典提示，随后 `main/core/AppNodeFn.ts` 的非严格 `fs_readFile` 对缺失文件返回空字符串，后到的读取结果可能覆盖提示。这次按原版返回值实拍，最后只读编辑器为空。

初次探针把缺失读取当成异常，画面保留了提示。查到原版的非严格返回约定后修正了这一处，未采用初次试拍。新版固定显示原版词典的 `No config file found, please reselect the version`，保留禁用条件和文档按钮。没有为展示页面创建配置。两份配置存在后，实测默认文件与原版 `static/tmpl/All/qdrant-config.yaml` 逐字节一致。

## 同数据对照与范围

逐对核对了新版 macOS 窗口与原版九个同状态画面。五个标签、两行服务选择、配置操作、日志文件、单一来源、下载链接、受管目录和二次确认均可对应。未发现 Qdrant 专属控件遗漏。以下差异保留供公共页面复核。

- 服务卡片顶边由 y=88 移至 y=78，底部同为 y=780。原版服务行高 53，新版 59。原版 `render/style/index.scss` 的 `.status.start:not(.current)` 在悬停行才显示。新版为第二个版本常显启动按钮，空备注显示横线，添加目录使用普通文件夹图标，并有状态和 PID 底栏。
- 本轮私有 HTTP 和 gRPC 端口分别为 59971、59972。原版点击 Web 仍请求 6333。新版在打开前要求运行实例身份有效，窗口测试按实际端口读取仪表盘并核对页面内容。此对照未实际启动外部浏览器。
- 配置为 359 行，标准输出为 28 行，标准错误为 1 行。配置完整文本及实际两份日志与探针收到的私有文件一致。两版的字体、语法配色、折行和小地图有差异，原生配置右下增加搜索与刷新，日志右下有更多操作。
- 两版 Static 首屏次序相同，行高 59。重开后服务已停止，选中外部 1.18.3。原版按 `fork/module/Qdrant/index.ts` 构造 `<AppDir>/qdrant/1.18.3`，新版显示 `<home>/qdrant/packages/qdrant-1.18.3`。两张确认图的粗体路径均指向各自受管目录，与用户选中的外部程序分离。窗口均起于 (300,120)，宽 600，原版高 280.5，新版约 298。新版遮罩较浅，输入框有蓝色焦点边。原版探针只对该受管行模拟已安装和目录检查，实际安装、确认删除与外部存储保留由新版私有测试覆盖。

原版离屏窗口通过只读文件映射和状态快照加载组件。仅重放从原版目录接口取得的 `app=qdrant`、`os=mac`、`arch=arm` 的 19 行发行数据，最高 1.20.3，最低 1.2.2。剪贴板与打开链接请求由内存接收。原版探针未启动服务、打开系统浏览器、安装、删除或修改配置。数据重开、仪表盘资源、监听和安装等业务行为由新版独立系统验证覆盖。

复跑原有 `--views rnacos`、`--views consul`、`--views consul-sources`，三组断言通过。20 张存档图中 16 张字节相同，其余差异位于 R-Nacos 卡片边缘、日志工具图标及 Consul 日志右侧滚动区。

## 复验

使用新版私有运行导出目录，检查无敏感内容后运行。目录内包括 `qdrant-profiles.json`、`config.yaml`、`config.default.yaml` 和两份 `qdrant-<version>-start-{out,error}.log`。JSON 中 `rows` 含版本、目录、程序和可用状态，`selected` 为零起始当前行索引，`path` 为环境路径列表，`baseDir` 为私有根目录，`staticInstalled` 为已安装的 Static 版本列表。

```sh
python3 tests/parity/verify-original-renderer.py --views qdrant \
  --original-checkout ../FlyEnv --qdrant-fixtures "$shots/fixtures" \
  --screenshots-dir "$(mktemp -d)"
```

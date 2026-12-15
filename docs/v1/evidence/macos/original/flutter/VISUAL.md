# Flutter 原版 macOS 视觉基准

固定 ../FlyEnv master c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，初查时 FlyEnv-Rust main 1167c38 工作树。ui-reference 未找到按 Flutter 命名的截图。先查 src/render/components/Flutter 下的 Module.ts、aside.vue、Index.vue、General.vue、CreateProject.vue、EditProject.vue 和 AndroidToolchain.vue，再通过原版 LanguageProjects、ServiceManager/base.vue 和 VersionManager/static 对照列表及渠道。310016fa 的缺 SDK 指引单独复拍。历史与行为清单见[独立前审](../../../../reviews/flutter-pre.md)。

复用 tests/parity/original-renderer/composer-probe.py 的隔离 Electron 宿主和原版样式、Tailwind、Vue、Element Plus 及其语言环境。侧栏仅装入 Flutter 一项。项目、目录、安装列表、版本、Doctor 和设备经[内存接口](flutter-adapters.mjs)注入[固定数据](fixture.json)。此处的 SDK 版本和设备为布局输入，不代表实际可安装版本或真机。未执行 Flutter、Android 命令，未修改用户配置，未创建或保存项目。

| 原版状态 | 英文浅色 1200×800 | 中文深色 900×800 |
| --- | --- | --- |
| SDK 和命令中心 | [截图](shots/original-en-1200-light-general.png) | [截图](shots/original-zh-900-dark-general.png) |
| 展开搜索目录 | [截图](shots/original-en-1200-light-search.png) | [截图](shots/original-zh-900-dark-search.png) |
| 左栏 Doctor Snapshot | [截图](shots/original-en-1200-light-snapshot.png) | [截图](shots/original-zh-900-dark-snapshot.png) |
| Pub Tools | [截图](shots/original-en-1200-light-pub.png) | [截图](shots/original-zh-900-dark-pub.png) |
| Build | [截图](shots/original-en-1200-light-build.png) | [截图](shots/original-zh-900-dark-build.png) |
| Quality | [截图](shots/original-en-1200-light-quality.png) | [截图](shots/original-zh-900-dark-quality.png) |
| Doctor 命令 | [截图](shots/original-en-1200-light-doctor-cmd.png) | [截图](shots/original-zh-900-dark-doctor-cmd.png) |
| 项目空表 | [截图](shots/original-en-1200-light-empty.png) | [截图](shots/original-zh-900-dark-empty.png) |
| 项目运行与停止 | [截图](shots/original-en-1200-light-projects.png) | [截图](shots/original-zh-900-dark-projects.png) |
| 新建项目上半屏 | [截图](shots/original-en-1200-light-create.png) | [截图](shots/original-zh-900-dark-create.png) |
| 新建项目下半屏 | [截图](shots/original-en-1200-light-create-bottom.png) | [截图](shots/original-zh-900-dark-create-bottom.png) |
| 编辑项目上半屏 | [截图](shots/original-en-1200-light-edit.png) | [截图](shots/original-zh-900-dark-edit.png) |
| 编辑项目下半屏 | [截图](shots/original-en-1200-light-edit-bottom.png) | [截图](shots/original-zh-900-dark-edit-bottom.png) |
| 服务版本和错误行 | [截图](shots/original-en-1200-light-service.png) | [截图](shots/original-zh-900-dark-service.png) |
| Static 稳定版 | [截图](shots/original-en-1200-light-stable.png) | [截图](shots/original-zh-900-dark-stable.png) |
| Static 测试版 | [截图](shots/original-en-1200-light-beta.png) | [截图](shots/original-zh-900-dark-beta.png) |
| Android 工具链 | [截图](shots/original-en-1200-light-android.png) | [截图](shots/original-zh-900-dark-android.png) |
| ADB 设备和 Doctor 表 | [截图](shots/original-en-1200-light-android-devices.png) | [截图](shots/original-zh-900-dark-android-devices.png) |
| Doctor 输出与项目快捷操作 | [截图](shots/original-en-1200-light-android-doctor.png) | [截图](shots/original-zh-900-dark-android-doctor.png) |
| 缺少 SDK 的安装指引 | [截图](shots/original-en-1200-light-android-missing.png) | [截图](shots/original-zh-900-dark-android-missing.png) |

[尺寸和文案](shots/layout.jsonl)按窗口逻辑点记录，PNG 为 2 倍像素。1200 与 900 两组侧栏宽 280 和 45，主区起点 (294, 58) 和 (59, 58)，主区宽 892 和 827。General 五个状态格的 y 坐标均为 80，高 65。项目表横向内容宽 940，新建和编辑右抽屉分别宽 520 和 620。编辑通过原版项目操作菜单的 Flutter 专属项触发。Static 下的 Stable 和 Beta 位于第二行，切换后断言对应版本。原版通过默认空值选项显示 PATH 提示，即使安装列表已有条目。

## 复拍

在仓库根目录运行，需要相邻原版已安装其 Electron 依赖。临时目录在退出后自动回收。

```sh
D=docs/v1/evidence/macos/original/flutter
python3 -B "$D/flutter-probe.py" --screenshots-dir "$D/shots"
(cd "$D/shots" && shasum -a 256 -c sha256.txt)
```

首次探针给 Doctor 的记录缺少 details，原版表格抛出异常。按原始 fork 返回结构补齐、增加渲染错误断言后复跑，仅保留修订后数据。[运行回执](shots/renderer.log)覆盖双语窗口。实际 SDK、设备操作、修复、命令、安装和项目写入仍需另测。

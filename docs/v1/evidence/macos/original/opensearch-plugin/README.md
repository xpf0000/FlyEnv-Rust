# OpenSearch 0.1.1 原版 macOS 窗口

2026-12-16，macOS arm64。使用原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 Git 归档，开始取证时迁移仓库为 `f1b778b1`。每组 29 张，英文浅色 1200×800，中文深色 900×800，分别展开和折叠侧栏。见[原图](shots/)、[布局与文案](shots/layout.jsonl)、[调用与读取记录](shots/receipts.jsonl)和[图片摘要](shots/sha256.txt)。

## 页面与数据

- 原样挂载 `plugins/opensearch/render` 的 Index、aside、Config、Logs、DashboardsPanel、LocalTLS、store 和原版词典。保留原 Main 的 ElConfigProvider 语言加载、主题与布局层级，侧栏只渲染当前插件。复用 AppModuleSetup、ServiceSwitch、ServiceManager、VersionManager 及其 Homebrew 表、Conf、Log 与 Monaco。编辑器按共享偏好夹具使用 vs-dark。仓库 ui-reference 六张参考图覆盖共享服务面板的版本、配置及日志样式。
- 无当前版本时从旧 Static 选择直接进入 [Homebrew 版本表](shots/original-en-1200-light-opensearch-initial-uninstalled.png)。另测 [Homebrew 缺失](shots/original-zh-900-dark-opensearch-initial-no-brew.png)、已安装、加载中、空表和下载页链接。原版 `fork/OpenSearch/version.ts` 在 macOS 返回空静态列表。
- 指定版本 2.19.0，合成路径为 `/opt/homebrew/Cellar/opensearch/2.19.0`。停止和忙碌时隐藏 Dashboards。运行时 PID 4123，依次检查打开、[安装](shots/original-zh-900-dark-opensearch-dashboard-installing.png)和启动的提示及按钮禁用。按 e828d49d 的两阶段调用返回准备代次，捕获回环地址、浏览器打开失败以及非开发模式错误。对照 043533fa 的 `scripts/opensearch-dashboards-renderer-test.ts`，未执行该历史脚本。
- 配置页检查 YAML、jvm.options、log4j2.properties，只有 YAML 包含[常用配置](shots/original-en-1200-light-opensearch-config-common.png)。运行时可切换开发模式，禁止生成 TLS。先开启开发模式取消重启，再关闭并确认重启，检查[安全提示和确认框](shots/original-zh-900-dark-opensearch-dev-off-restart.png)。按 d6feaa21 的原版路径测试取消文件选择、清空、选取、无效 CA、生成中、成功、[备份路径与打开目录](shots/original-en-1200-light-opensearch-tls-result.png)。日志读取 YAML 的 path.logs 及 cluster.name，检查主日志、监听关闭与无日志状态。

## 实测异常

- 首轮在取消重启时发现原版 Config.vue 以空参数调用 `.catch()`，窗口收到未处理的 `cancel`。原件保留开发模式更新，重启次数为零。复拍只在该步骤断言一次此拒绝，单独记入 restartCanceled，其他异常仍中止。
- 第二轮在成功配置 TLS 后切回源码，原版仍显示旧内容。Conf/setup.ts 的 update 递增 index，文件持续存在，disabled 保持 false，未触发重新读取。切到 jvm.options 再切回后能看到更新。收据分别保存 beforeRemount 和 afterRemount。

## 隔离与复拍

通过 Vite 构建临时归档，使用原版已安装依赖和仓库 tests/parity/ai-memory-window 的 Electron 离屏宿主。构建沙盒禁网，窗口会话只允许构建目录和 data URL，关闭外部导航、权限与新窗口。服务、包管理器、存储、文件、对话框和 IPC 为内存夹具。未调用真实服务、安装软件、访问外部网络、生成证书或修改信任链。结果用于渲染器对照，真实后端、系统对话框和 NSH 需单独验证。

在迁移仓库根目录执行。第一条仅校验已归档成果，其余命令复拍至独立目录。临时用户目录、构建输出与 Git 归档由 probe.py 自动清理。

```sh
ref=docs/v1/evidence/macos/original/opensearch-plugin
python3 -B "$ref/verify.py"
shots="$(mktemp -d)"
python3 -B "$ref/probe.py" --screenshots-dir "$shots"
python3 -B "$ref/verify.py" "$shots"
```

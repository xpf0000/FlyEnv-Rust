# 独立 PHP-FPM 进程与行文档后审

`php.fpm-owner` · reviewer `visual` · macOS arm64 首段 APPROVED。核查后端 579a390、正常窗口 4dbd125、旧启动组修订 6b1d3aa。独立检出重复运行真实 FPM 8.3.32、8.4.23；每次使用临时用户目录、应用数据根、两套独立进程与 socket。[前审](php-fpm-pre.md) · [正常窗口](../evidence/macos/php-fpm-window.md) · [服务与 HTTP/TLS 证据](../evidence/macos/php-fpm-services.md)

| 实际路径 | 审查与复验结果 |
| --- | --- |
| Rust AppContext | `cargo test -p flyenv-application --test php_fpm -- --include-ignored` 2/2，使用两条真实 FPM 路径、独立 Nginx 和 OpenSSL。私有 ini、pool/PID、不同 FastCGI socket 和按行日志对应各自身份。两个实际版本分别经 HTTP/TLS 回应。旧修订、错误 socket、无效 pool 与同版不同 bin 的扫描分支有独立断言。 |
| 双入口和退出 | 正常 App.tsx 从 PHP 安装表进入，选择 8.3.32 后依次启动两行。切到 PHP-FPM 再回来，两行都报告可停止，两 PID 不同。外部 FastCGI 请求分别返回对应版本、fpm-fcgi、独立 php.ini 和查询参数。PHP 语言入口的项目开关与 FPM 服务的运行状态分别显示。 |
| 定向重启 | 保持 8.3.32 被选中，从 8.4.23 行详情打开 ini，保存 memory_limit=125M。只有 8.4.23 的 PID 变更，新 FastCGI 回应读取 125M；8.3.32 的选择和 PID 保留。随后独立停止 8.3.32，其 socket 消失，8.4.23 仍处理真实请求。确认退出后，初始进程、重启后的进程和两个 socket 均回收。`verify-php-fpm.py` 在 1200×800 和显式 setViewport 的 860×640 两种窗口下分别通过。 |
| StartupGroup 与 MacPorts | 原版 `fork/util/Version.ts::versionMacportsFetch` 从真实 bin 计算安装前缀后附加末尾斜杠，`StartupGroupRuntime.ts` 原样保存 versionPath 与 versionBin。4dbd125 在复现 `/opt/local/` 的私有模型中误跳过 php-fpm84，原有无斜杠夹具通过。6b1d3aa 仅对旧前缀比较去除末尾分隔符并要求精确 bin。原失败夹具原样重跑通过；正式架构回归覆盖同前缀 83/84 各自调度及未识别 bin。当前机器无两份 MacPorts FPM 实体，此项为旧持久化数据模型回放，两个真实进程为本机静态发行。 |

## 视觉状态

隔离 Electron 直接挂载 c39c72d 的 PHPFPM/Index.vue 和 PHP/List.vue、原版主题与图标。以两条相同实际安装路径、运行中、8.3.32 进入 PATH 的只读夹具取样；Electron 未连接个人 Launcher。1200×800 原版的服务/版本页签、PHP-FPM 标题、Version、Path、Env、Alias、Service、Action 六列和两行暂停/重启均可见。AppKit 对应行和重启、停止入口可达，选择行蓝色、运行状态、PID 与底部状态均对应实际回执。AppKit 使用公共表额外的 Remark 列、PHP 卡片标题及独立 php.ini、FPM 配置、错误日志页签。当前行版本选择和 PATH 标志分别由偏好和扫描提供；原版表还支持区分应用设置的 PATH 与外部 PATH。[AppKit 运行态截图](../evidence/macos/php-fpm-running.png)

在 860×640 再次执行同一生产入口，核对双运行、编辑器和只剩一个运行的截屏均为 1720×1280。折叠侧栏后仍有版本、路径、服务和行详情；8.4.23 的编辑器可保存，停止 8.3.32 后仅该行变为启动。独立截图留作本机审查，提交保留生产流程的既有截图。

Linux 与 Windows 进程实现、完整的 PHP/FPM 原版页签、版本库、项目开关、环境写入、扩展、完整日志与 Host 路由另行验收。原版 PHP-FPM 页的独立标签状态与完整视觉布局也未宣称等价。

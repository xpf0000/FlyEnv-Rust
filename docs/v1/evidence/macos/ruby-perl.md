# Ruby、Perl 的 macOS arm64 实测

先从[原版视觉](../../reviews/ruby-perl-visual-pre.md)和[源码、历史用例](../../reviews/ruby-perl-pre.md)核准 c39c72d 的范围。复跑使用本机既有解释器、独立测试 HOME、临时应用数据和回环端口。没有下载安装第三方解释器、修改真实软件源或个人 profile。

## 解释器身份和项目并发

- `cargo test --locked --offline -p flyenv-interpreters --test discovery -- --include-ignored --nocapture` 三项通过。实机检测 /usr/bin/ruby 2.6.10、/opt/local/bin/ruby3.3 3.3.5、/opt/local/bin/perl5.34 5.34.3 和 /opt/local/bin/perl5.38 5.38.4，后面三个来源均为 MacPorts。自动发现不传自定义目录，补丁号链接与通用名解析后都只显示一次。
- 两个隔离版本脚本输出相同数字的两个不同真实路径。有效项在重开后各查一次，错误退出和坏输出各查两次。替换文件后拒绝旧选择，重新查询按 3.10.0、3.9.2 降序排列。成功读到 stderr 的版本，非零退出保留错误。
- `cargo test --locked --offline -p flyenv-application --test interpreter_projects`。后审核出冷启动同时查询互相作废。重开、替换文件指纹、同时启动两个项目，60ms 后打开同语言安装表。修前两个请求报 version scan superseded。修后每模块独立等候，复用已完成的核实，保持全局扫描预算和取消。两个目录各自写出对应标识，停止并退出通过。见[独立复跑](../../reviews/ruby-perl-post.md)。
- 应用许可回归接入前失败于 unknown_module ruby，接入后八种语言通过。应用库 18 项、project_actions 5 项、project_terminal 4 项、core 43 项、platform 23 项及 shared 5 项通过，shared 另有 1 项默认忽略。MacPorts 两个新用例覆盖错误类别、相似描述及非法后缀。

## 正常窗口

`python3 -B tests/ui/verify-ruby-perl.py --screenshots-dir <临时目录>`。私有 brew 与 port 只接受查询参数，包行是受控样本。解释器、项目进程、环境文件、HTTP、日志和端口均为真实系统结果。

首轮 CEWuF0XE 分开运行两份 work()，各经历两个 AppKit 进程。响应中的版本、工作目录和私有变量逐项断言，PID 与监听相同。第一项重启时第二项继续回复原 PID。独立停止第二项后第一项仍然可用。点退出，两端口释放。重开复查两条绑定并启动、停止第二项。

| 解释器 | 端口 | 首次 PID | 重启或重开 |
| --- | --- | --- | --- |
| Ruby 3.3.5 | 52387 | 95631 | 95799 |
| Ruby 2.6.10 | 52388 | 95673 | 96110 |
| Perl 5.38.4 | 52377 | 95628 | 95835 |
| Perl 5.34.3 | 52378 | 95670 | 96132 |

首轮停止态出现两个重叠菜单。独立 `--probe-menu press` 与 `--probe-menu hover` 复现。滚动后指针未移动，记录到第一行按钮的局部 y 从 14.25 变为 49.5，第二行开始接收同一位置的事件。只设一个活动 ID 仍会误开次行。保留互斥并关闭项目表两层滚动的越界回弹后，E8tuHep3 两次均仅首行菜单可用。

受管服务私有命令名指向已验证的可执行文件。外部 Terminal 与 .flyenv 仅放置目录的差异、PATH 写入、授权、真实系统包变更及其他消费者未由这组测试证明。详细边界见后审。

## 修后复验

DSJ4Uc8m 完整执行脚本返回 0。3.3.5 在 53427 返回 PID 98481 → 98779，2.6.10 在 53428 返回 98497 → 98988。5.38.4 在 53817 返回 99884 → 110，5.34.3 在 53818 返回 99906 → 369。保留[原生图和对应数据](ruby-perl/)与[固定提交同数据图](original/ruby-perl/)。原版复拍可传 `--fixtures docs/v1/evidence/macos/ruby-perl`。原生使用 AppKit 测试宿主在进程内的渲染截图，系统合成器在后台窗口下返回了空白，未核实前台实际合成差异。

- 复测见[独立视觉审查](../../reviews/ruby-perl-visual.md)。R1 与 R3 主要控件已复验，PA1 行菜单与颜色待改。未测暗色、中文和窄窗的全部组合。
- `nsh check App.tsx`、TypeScript、Cargo fmt、应用与受影响库 Clippy、架构 runtime/self-test、wire --write --self-test（43 DTO，162 个模块方法）、调度检查通过。离线 Cargo metadata 全平台解析缺少 cesu8，限定 macOS arm64 后两份 lock 均通过。未为其他平台下载依赖。
- `ohmyrust audit` 返回 2。原生工作区 95 错 69 警告。878dd6e 的 crates、ext 独立归档基线同为 95 错 27 警告，另有生成 runner 的 42 条警告。composition.rs 既有文件长度和 clone 计数随注册增加。没有把审计记作通过。
- `nsh test --target macos` 的 PackageCatalog 5 项、StaticVersions 2 项通过。`scripts/verify-redis.py` 回环 Redis 53625 PONG、并行 Nginx 53644 HTTP 200、日志与关闭通过。`scripts/verify-workflow.py` 首次因严格设置断言缺 f8539a1 的新建档案 editorConfig 失败。按 settings.rs 和原版 ConfigManager 增加三个精确默认值后，原脚本完整重跑通过，含真实下载、HTTP、配置、日志和重开。

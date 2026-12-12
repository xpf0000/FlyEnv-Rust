# macOS 语言项目运行环境独立后审

**APPROVED**，限 `language.project-runtime-env` 的变量读取、受管启动和普通终端派发。审查人 `/root/etcd_visual`。先核对 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，再对照[前审 E7.1–5](project-runtime-env-pre.md)、原生 `3e2613388463d78d7fee1369ac7a1d5abe5cdcb5` 三个变更文件及[运行记录](../evidence/macos/project-environment.md)。未改表单、服务监管或版本缓存。

## 调用链与差异

- **E7.1–2**。原版 `ProjectEdit.vue` 对整段输入 trim，`ProjectItem.ts` 每次启动单独提交终端意图。`LanguageProject/index.ts:117–149` 在本次启动构造变量。`4374c404` 引入的两种语法在 `36e08db5` 中让文件和文本共用。新版 `ProjectDraft.ts` 仍整段 trim，`run/variables.rs` 只读当前模式，none 不读文件，指定文本借用原字符串，文件每次重读。空路径、文件消失或读取失败均不回退到隐藏文本。逐 LF 分行，export 不分大小写，裸键不可缩进。空右值忽略，引号可单边剥除，同名最后一次有效赋值生效。保留空格、等号、# 和美元符号。尾 CR、值内 U+2028 或 U+2029 使该行失效。两条路径都拒绝含 NUL 的有效赋值，错误不包含变量内容。
- **E7.3**。原版 `ServiceStart.ts`、`child-process.ts` 和 `process-options.ts` 从 EnvSync 取基础环境。新版沿用进程环境和受管前台进程，命令用 `/bin/zsh -f -c`，不启动登录 shell。项目变量覆盖同名值，指定 PATH 替换基础 PATH，保留其余变量。普通启动再将 LC_ALL 与 LANG 设为 en_US.UTF-8。绑定时按原生策略先放私有别名，再放已复验的可执行文件父目录和当前 PATH。Go 的 GOROOT、GOTOOLCHAIN，Java 的 JAVA_HOME 和 Python 脚本解释器分支未变。目录身份失效或绑定已变化会拒绝启动。原版目录回退、修改启动文件权限和所有者的动作未移入该流程。
- **E7.4**。核对 `96a8f0bf` 收紧后的 `MacTerminal.ts` 与删除前 `043533fa:scripts/macos-custom-terminal-test.ts`。新版检查登记修订、操作锁及运行状态后准备脚本，派发前复查。先 cd，按单引号规则导出，再前置运行时父目录，最后执行命令原文或引用后的文件。不强设语言环境。数字开头的键在派发前拒绝。捕获脚本用隔离 zsh 检查字面值和多行命令，派发不登记 PID，清理失败不重播。此处未验实际 Terminal 交互。sudo、外部 PID 仍由 check_launch 拒绝。
- **E7.5**。两个入口都没有自动搜索 .env 或执行 .flyenv。原版目录钩子与[生成项目文件](project-file-generation-post.md)是独立操作。原生按项目目录解析相对路径，绝对路径保持原值，沿用普通文件、5 MiB 及配置解码器。原版直接以 UTF-8 读传入路径，原生可去除 UTF-8 BOM 并识别带 BOM 的 UTF-16。解码失败或超过上限按无变量处理。

## 缓存和验证边界

原版 `043533fa` 的 main-process-eager-utilities-test 要求自定义 PATH 不丢 HOME，env-sync-coordinator-test 验代次和在途合并。原生启动未增加 shell 探测、后台任务或环境文件缓存。版本验证仍按模块已核实的路径、文件指纹和版本执行。复核 Bun/Deno 的双进程回归，同版本的两个不同路径均保留，两轮合计每个成功候选只探一次，失败候选探两次，替换程序后识别新版本。日志中子进程的同名测试属于该回归，未重复计数。未做耗时基准。

独立运行 Node 24 的 `node tests/parity/verify-original-project-runtime-env.mjs ../FlyEnv` 通过，HOME、TMPDIR、ZDOTDIR 均指向空临时目录。只载入固定原版源码，模拟存储、基础环境、PID 和派发。增补内存样例确认原版普通对象忽略 `__proto__`，Rust Map 会保留。原版终端按首次插入顺序导出，新版沿用键排序。含 NUL 样例在原版模拟派发前仍有该字节，不能用 JSON 解析相应脚本，也未发送至终端。另用隔离环境和固定 printenv 命令验证，数字开头的 1K 在 /bin/sh 可见，在 /bin/zsh -f 被丢弃。因此普通启动的数字键只证明可放入环境参数。

核对 `forms7-red` 中缺失可选文件返回 missing，14 过 1 败。`forms7-suite` 修订后 core 41 项通过，包括共享解析、真实 zsh 输出、捕获终端脚本和绑定保护。`Ruv9VHc1` 的 Node 1 项、终端 4 项和 Bun/Deno 4 项通过。Node 两个受管进程分别使用内联与文件变量，Bun 和 Deno 切版、重开、同路径重绑及系统 PATH 断言通过。以上 Rust 和服务结果取自测试源码及主线日志。本次未启动 Cargo、AppKit、真实服务或用户脚本。

另核 `GBt2lh1s` 两份窗口导出及 `tests/ui/verify-bun-deno.py`。四行均选择 file 并保存相对路径 fixture.env。普通窗口实际启动 Bun 1.3.14、1.2.23 和 Deno 2.9.9、2.4.5，分别监听 63522、63523、63946、63947。脚本仅在 HTTP 返回版本、工作目录和 TEST_LABEL 均符合该行预期且 PID 与监听者一致后打印这些端口。两模块均记录重开后的再次启动和同路径换版后新 PID，完成时验证原端口均已关闭。

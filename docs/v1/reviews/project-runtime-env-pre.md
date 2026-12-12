# E7 语言项目运行环境独立前审

独立审查者 bun_deno_pre。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，macOS arm64。先单独提交 E7.1–5 发现，再收到主审对照，随后核对原生 `4518f3a`。本次只审运行时环境读取和应用，项目登记写入与 Shell 初始化已有独立探针。

## 原版调用和用户可见行为

- **E7.1 来源。** `src/render/components/LanguageProjects/ProjectEdit.vue:82–119,182–212,459–525` 的服务项目支持命令或启动文件、none / specify / file。文字框对整个输入做 trim，换模式保留隐藏项。选择启动文件会改项目目录，未填命令时预填 `./文件名`。环境文件按钮调用 chooseRoot 的默认目录选择分支，原生继续用文件选择器。保存时不要求 envFile 存在。ProjectItem.start 把此次参数送至 language-project，StartupGroupRuntime 调用 start(false, false, interactive)，侧栏批量调用 start(false)，菜单运行到终端调用 start(true, true)。只在项目实际启动时取值。
- **E7.2 解析和覆盖。** `src/fork/module/LanguageProject/index.ts:93–155` 清空本次变量表。none 忽略两个残值，specify 只读内联字符串，file 每次用原路径读 UTF-8，未填或读取异常留空，无自动查找 .env。两条输入均按 LF 拆分，匹配下面两种形式。export 不分大小写，前面可有空白，后面至少一个空白。裸键必须从行首开始。键只含 ASCII 字母、数字和下划线，可数字开头。值至少一个字符，左右独立剥掉至多一个单双引号，内部空格、等号、美元符号和行内 # 均保持字面。KEY= 忽略，KEY="" 赋空。同键最后一次有效赋值胜出。CRLF 中带尾 CR 的行、值含 U+2028 或 U+2029 的行不匹配。只有 Swoole CLI 在选定运行时的 php.ini 与 cacert.pem 存在时补 PHPRC、CURL_CA_BUNDLE、SSL_CERT_FILE 缺省值。

```js
/^\s*export\s+(\w+)=(.+)$/i
/^(\w+)=(.+)$/
```

- **E7.3 普通运行。** `src/fork/util/ServiceStart.ts:134–156,310–458` → `src/shared/child-process.ts:206–228` → `process-options.ts`。EnvSync.sync 合并缓存中的 shell 环境和已去重的标准路径，调用者的 env 浅覆盖，用户指定 PATH 时替换基础 PATH。外层 /bin/zsh -lc 脚本依次设置 LC_ALL 与 LANG 为 en_US.UTF-8、在 binBin 存在时前置其父目录、cd 项目目录。项目目录缺失时原版回退到文件父目录或 module-customer。命令原文交内层 /bin/zsh -lc，文件按完整引用路径直接运行，分别定向到项目 ID 的 out/error 日志。原版尝试改启动文件权限和所有者，使用 nohup 及 PID 标记或文件。不在原生复刻这些副作用。运行时选版只前置 binBin 父目录，不拼入 binPath、bin、sbin 三个目录。
- **E7.4 终端和监管。** `ProjectItem.ts:101–105,186–292` 丢弃存量 runInTerminal，交互 sudo 强制可见终端，后台拒绝。普通分支禁止 sudo。`src/fork/util/MacTerminal.ts` 先 cd，失败退出，键名另限 `^[A-Za-z_][A-Za-z0-9_]*$`，逐值单引号导出，再前置选版目录。终端没有普通脚本的强制语言设置。多行命令保持原文，文件路径整体引用。sudo 只包装可见终端内一个 zsh 命令参数，无保存密码。0600 AppleScript 派发失败不等待 PID，清理失败不重播。终端派发前清除旧 pidPath，未设 pidPath 只报告已打开，不能登记运行中。服务成功须有本次启动的可用 PID 和身份。打开目录的 Terminal、Node 包脚本、运行项目是不同操作。
- **E7.5 .flyenv 与历史。** `Project.ts:434–518` 在登记时将存在的 binPath、bin、sbin 目录依序写入带项目 ID 的 PATH 行。原版 `static/sh/macOS/fly-env.sh` 初始化或 chpwd 时按登记路径精确匹配后 source .flyenv。运行器不直接 source 项目目录中的脚本。独立参考 [登记探针](../../../tests/parity/verify-original-project-env.mjs) 和 [Shell 探针](../../../tests/parity/verify-original-project-shell.mjs)。本次不重复执行两者。

## 历史修复与断言

`4374c404` 已有 specify，`36e08db5` 合并文件读取与内联解析并传 binBin，`eee73d52` 增加 Swoole CLI 缺省值，`81931a05` 从 .start.sh 改为内联命令，`60086a95` 提取合并选项，`f84aed13` 绑定本次 PID 和身份，`96a8f0bf` 收紧可见终端特权。现存 `scripts/language-project-ports-test.ts` 核对服务启停、PID 和主端口去重，`renderer-operation-boundaries-test.ts` 核目录写入与回收。

`885e2c2b` 删除的以下脚本最后可从 `043533fa:scripts/` 读取。macos-custom-terminal-test.ts 断言含空格引号路径、字面变量与反斜杠、多行命令、选版 PATH 优先、sudo 单参数、私有临时文件和清理失败不重播。phase3-command-inline-test.ts 断言命令与文件均不依赖 .start.sh，其中相对 bash 的历史断言与现版绝对路径不符。main-process-eager-utilities-test.ts 要求覆盖 PATH 后仍保留 HOME。env-sync-coordinator-test.ts 覆盖缓存命中、并发合并和代次失效。历史与现存脚本此次均为只读调查。

## 对照确认与回归输入

主审确认五项发现。原生 `crates/core/src/language_projects/run.rs::project_command` 用全行 trim、区分大小写的 export 前缀、成对剥引号，空值会覆盖，读失败会中断。终端 `run/terminal.rs::environment` 已保留更多原版规则，但两者的 lines 均吞掉 CRLF 的 CR。ADAPT 为两种启动共享解析和每次读入，普通模式允许数字开头，终端继续校验名称，保留 NUL 防护。空文件名、文件消失和不可读不能退回到隐藏的 specify。普通 locale 及 PATH 顺序单列检查。未验证的系统环境加载差异要记录，不能由模拟派发推断真实 shell 最终值。

REUSE 原生项目相对路径、常规文件和 5 MiB 读取边界、已有解码器、选版可执行文件复核、项目目录身份、可回收私有别名和受管前台子进程。保留 Go 的 GOROOT、GOTOOLCHAIN，Java 的 JAVA_HOME 和 Python 文件解释器支持。已有 `node_running.rs`、JS runtime 的 `projects.rs` 以及终端捕获测试分别覆盖部分路径和选版行为。本项不放宽 sudo、外部 PID 文件，不从启动器执行 .flyenv，不修改 shell 配置、服务监管或版本缓存。

本机 Node 22.14 在隔离 HOME、TMPDIR、ZDOTDIR 下运行 [原版运行环境探针](../../../tests/parity/verify-original-project-runtime-env.mjs) 通过。该探针通过 git 读取固定版本的 ForkPromise、process-options、child-process、ServiceStart、MacTerminal 和 LanguageProject，实际执行函数并在 spawn、osascript 前截获。覆盖三模式、文件重读和缺失、空值与引号、大小写与换行、PATH、命令和文件、终端错误和清理。存储、EnvSync 基础环境、系统调用和 PID 均模拟。未启动应用、Cargo、用户脚本、终端或真实服务。原生实现、独立后审及真实执行效果尚待复验。

```sh
node tests/parity/verify-original-project-runtime-env.mjs ../FlyEnv
```

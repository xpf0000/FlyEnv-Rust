# Bun 和 Deno 的 macOS Static 安装

[BD3 前审](../../reviews/bun-deno-pre.md)。固定原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，独立开发树基于 `9445ff6`。对照原版 `src/fork/module/{Bun,Deno}/index.ts`、`src/fork/Fn.ts`、补全修复 `6431b2da` 以及 `043533fa:scripts/version-manager-online-cache-test.ts` 的缓存后磁盘状态重判。未运行原版脚本。

## 实现边界

- **REUSE**。仅接入原版 API 声明的 macOS 预编译 ZIP。Bun 使用 oven-sh/bun 的 bun-v 标签并提升 bun-darwin-架构 子目录，Deno 使用 denoland/deno 的 v 标签和 ZIP 根。与 R-Nacos、Qdrant 共用 FlyEnv 目录、GitHub 标签与资产摘要核对、缓存、校验和取消。未处理第三方构建或系统包写入。
- **ADAPT**。每个模块的 Transfer 拥有下载和暂存期目录租约。退出取消，发布成功或确认移除才改变安装代数。缓存位于模块的 `cache/<id>-<版本>.zip`，每次安装按发布方摘要重验，损坏包清理后重取，无可信摘要则拒绝。对 `packages/<id>-<版本>/<id>` 重验目录、程序与收据身份，同版本外部路径不提供删除资格。移除需确认身份，附加文件导致保留。项目监管在原有准入锁下记录实际绑定路径，正在启动或仍有子进程的同路径项目阻止删除，其他版本可继续操作。
- **ADAPT**。原版 binXattrFix 在 Bun 容错、Deno 抛错。共用解压器在私有暂存中新建文件，不复制扩展属性，未调用系统 xattr。仅给校验后的目标普通文件恢复可执行位，按运行时执行 `--version`，不可运行或版本不符则均拒绝发布。Bun 额外在程序目录用绝对路径执行 `completions`，环境清空，HOME、ZDOTDIR、BUN_INSTALL、XDG_CONFIG_HOME 和 TMPDIR 指向私有临时目录，避免修改用户配置。补全失败通过 prepare 产生警告，主程序仍可发布。Deno 不执行此步骤。

## 验证

macOS 15.0.1 arm64，独立 Cargo 目标与临时数据目录。临时接合 `7b82f4e0` 的模块代码以运行测试，Cargo 和注册由主线维护。

- `cargo test -p flyenv-js-runtime --test static_packages cancelling -- --ignored --nocapture` 在原版 API 取得 Bun 5 行、Deno 10 行，校验标签、文件名和 GitHub release asset digest。两项均拒绝重复请求，损坏缓存重取，在收到 4,113 和 17,755 字节后分别取消。退出后均为 Cancelled，缓存与包目录没有半包，可重开。Intel 仅对照 x86 API 地址，未实机执行。
- 按主线取得的原始 GitHub 资产元数据，Bun 1.3.14 的 arm64 ZIP 为资产 418774455，共 23,586,433 字节，SHA-256 `d8b96221828ad6f97ac7ac0ab7e95872341af763001e8803e8267652c2652620`。Deno 2.9.9 为资产 853445907，共 39,730,351 字节，SHA-256 `09a92f9c78ae8f6215631156dd5585f038aa81f9e20d185d6f8a7dcfe925e17f`。取消测试未取得整包，未核对完整下载内容。
- `cargo test --offline -p flyenv-js-runtime -p flyenv-qdrant -p flyenv-rnacos -p flyenv-core` 常规套件通过。核心库 26 项，另用临时项目执行受监管的 /bin/sleep 验证运行时外部改写保存记录后仍保护实际绑定，正常停止后解除保护。JS 运行时安装单测覆盖架构、标签、摘要、版本不符、程序失败、补全失败、工作目录及隔离环境、未知文件保护，集成测试覆盖目录准入和确认要求。负向程序测试使用临时脚本夹具。
- 四个 crate 的 fmt 检查通过，core 与 js-runtime 全目标 clippy 拒绝告警通过。ohmyrust 的 js-runtime 严格门通过，模块、core/download 的 audit 均为 100，core/language_projects 为 85，提示 documents.rs 两处布尔参数及 run.rs 的 clone 密度。工作区 deps 完成，16 组重复依赖。迁移与架构自测通过。独立树架构登记检查未通过，临时模块缺少完整注册和可识别清单，主线需复验。
- 预置 ZIP 的完整安装、重开、发现、过期身份及未知文件拒删、确认移除和缓存保留由主线运行 `FLYENV_BUN_ZIP=<1.3.14 官方包> FLYENV_DENO_ZIP=<2.9.9 官方包> cargo test -p flyenv-js-runtime --test static_packages verified_cached -- --ignored --nocapture`。本分支未重复下载整包，未验 AppKit、代理、跨页和 Finder 操作。

## 官方包安装与卸载复测

macOS arm64。取得两份官方发行 ZIP 后，按 GitHub 资产声明的完整字节数和 SHA-256 核对，再交给隔离缓存。未在本机编译 Bun 或 Deno。

| 版本 | ZIP 字节 | SHA-256 |
| --- | ---: | --- |
| Bun 1.3.14 | 23586433 | `d8b96221828ad6f97ac7ac0ab7e95872341af763001e8803e8267652c2652620` |
| Deno 2.9.9 | 39730351 | `09a92f9c78ae8f6215631156dd5585f038aa81f9e20d185d6f8a7dcfe925e17f` |

首次运行 `FLYENV_BUN_ZIP=<Bun zip> FLYENV_DENO_ZIP=<Deno zip> cargo test --locked -p flyenv-js-runtime --test static_packages verified_cached -- --ignored --nocapture` 在卸载 Bun 时因陌生的 bunx 退出 101。独立隔离实验确认，归档与版本探测均不含 bunx，completions 成功后才在同目录生成指向本次暂存路径的绝对链接。原版在最终位置执行该命令，本工程先准备再发布，改名使这个链接失效。

修复提交 `569b00a` 只转换本次新生成且指向本程序的链接，改用相对目标 bun。安装收据记录链接自身身份。独立工作树同一命令两次通过，两份已验证缓存均无网络下载。重开发现、bunx --no-install 调用私有测试命令、拒绝过期确认与未知文件、受管卸载、缓存保留均通过。旧安装未记录归属的断链继续保护。未改通用卸载规则或用户 shell 配置。

主线 b710bf2 同命令通过，1 项测试 25.29 秒。窗口首轮安装成功后，服务页同时识别同版本外部程序与受管程序，返回版本页点击卸载未出现确认。项目模块将可选确认窗口的挂载改为和其他已验证受管来源一致的页面构造分支。隔离窗口 2UmXJa7y 分别通过 Bun、Deno 的安装、同版本并存、两步确认、受管目录移除、保留缓存和外部副本。使用上表两份 ZIP 预填本次测试的独立缓存，不表示窗口已验证在线全量下载。

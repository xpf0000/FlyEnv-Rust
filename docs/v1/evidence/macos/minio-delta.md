# MinIO macOS arm64 增量验收

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，新仓起点 c17d4618，macOS 15.0.1 arm64，Rust 1.100.1。仅本模块，未做发行验收。构建使用 `export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"`。旧版 507a0a34 [私有服务](minio-service.md) 保留双发行分库、遮盖、旧游标冲突等历史观测。版本发现、服务参数、配置和目录有改动，不能单靠旧窗口关闭对应行为。

## 来源

- brew.real PASSED（OS 独立命令）。用户明确许可仅安装卸载 minio。实读 `brew info --json=v2 minio`，stable 2025-10-15T17-29-55Z，deprecated，未禁用。原先未安装，dry-run 只有一项。关闭自动更新、清理、依赖检查和自动移除，执行 `brew install --force-bottle --formula homebrew/core/minio`，/opt/homebrew/bin/minio 指向 ../Cellar/minio/2025-10-15T17-29-55Z/bin/minio，临时 HOME 下 --version 返回 RELEASE.2025-10-15T17-29-55Z (9e49d5e7)，随后 `brew uninstall --formula homebrew/core/minio`。前后 brew list --versions 一致，临时新建空 etc/minio 已用 rmdir 清理。未动既有 var/minio、服务、信任和 PATH。这不是应用 PTY 证据。
- [静态目录、真实发布与缓存](minio-sources.md)。[原版渲染和度量](original/minio/README.md)。[配置字段](minio-form.md)。

## 检查和复测条件

- 初次 ohmyrust audit --cwd crates/modules/minio --json 报告两个历史 expect。改为传播错误和条件匹配后退出 0。
- ConfigScrollbar 首次实窗触发开发宿主重建，attach 64666 无会话，退出 1，不能当作滚动条断言结果。

## 冻结与差异

9593d0b1 接入来源、表单和服务，f39039a9 修复外部目录复核、授权撤销和离线日志，8467e2d6 将 Console 状态订阅绑定到已挂载工具栏。窗口均通过 App.tsx 的 NSH macOS 开发宿主，非发行包。每个进程独立临时 HOME、应用根和非特权回环端口。版本缓存另用同根新进程。截图按脚本名称放在 [minio](minio/)。旧 direct/error 图片只说明端口反例和消息，服务头部以新 [两版服务图](minio/minio-service.png) 为准。

- 原版 Vue 入口及可复拍的同状态比较见 [原版](original/minio/README.md)。实窗配置没有原版夹具的空白侧栏。对照 [800](minio/common-small.png)、[1200](minio/common.png)、[1500](minio/common-wide.png)，表单第一行及 16 点间距与原版一致，窄窗工具栏未溢出。NSH 输入框、阴影及悬浮提示不同。服务栏沿用原版 Web、目录和编辑顺序，保留复制两个字段、运行前检查和分流日志。原版空文件无密钥，原生首次生成私有凭据，导入不轮换凭据。原版 500 ms 定时器改成同步更新草稿。服务限制为本地回环、明示的 29 项，拒绝任意启动环境、嵌入凭据的 etcd 地址和未授权外部存储。日志按实际发行，外盘缺失仍可读。TLS 仅验证包含本地 IP 的证书链。未连接外部集群、生产对象、未改系统信任。
- 真实系统、夹具明确分开。brew.real 为独立命令，brew/upgrade 模式仅运行临时命令提供者，exit 模式延迟包装后 exec 真实二进制。Static 为真实网络，设置 NO_PROXY=api.one-env.com,127.0.0.1,localhost。应用窗口不在 PATH 注入待测 MinIO。原版同时安装的四月和六月版仅作为可执行输入。S3 测试另挂载临时稀疏卷，旧库测试仅使用合成库副本。
- 运行 `python3 tests/parity/verify-minio-service.py --server "$HOME"/Library/PhpWebStudy/app/minio-*/minio`。首轮新用例在切回 A 后仍保存 B 的偏好，直接启动被 superseded 拒绝。按显式保存 A 再测，f39039a9 退出 0，API 49367、Console 49368，PID 41324→41498→41582→41796。覆盖旧计划恢复、签名写读、旧凭据代次、目录授权取消、错 bin、fd 锁冲突、外部单盘对象读回、同 inode 异常格式及换盘、离线日志、临时证书 HTTPS。此前 Clippy 报 rustls 0.23.49 默认构造器弃用，改用显式 provider 后 `cargo clippy --offline --locked -p flyenv-minio --all-targets -- -D warnings` 退出 0。
- `python3 tests/ui/verify-minio.py --server "$HOME"/Library/PhpWebStudy/app/minio-*/minio --screenshots-dir "$OUT"` 原脚本未滚动虚拟侧栏，nav-minio 等待失败。改成真实滚动且通过 dirs 扫描后通过。[双版签名实窗](minio/minio-service.png) 及 [日志](minio/minio-log.png)。`python3 tests/ui/verify-minio-first.py "$HOME"/Library/PhpWebStudy/app/minio-*/minio "$OUT"` 分别核对 [六月](minio/log-empty.png) 和 [四月](minio/log-valid.png) 日志。
- `python3 tests/ui/verify-minio-delta.py MODE "$OUT" --bin "$HOME"/Library/PhpWebStudy/app/minio-202606*/minio` 每个 MODE 分开运行。common 首次遇宿主重建；common、frames 和 commands 的中间轮亦因热重载标记作废。截图和临时产物移出工程，隔离有写入的检查后对应三项通过。group 原来 30 秒超时，拆开观察发现组已启动、回页无 Web 按钮。8467e2d6 重新挂载后 [按钮恢复](minio/group-back.png)。首次 handoff 实测剪贴板两值与 PID 48866 的真实配置逐字相等，随后清空临时剪贴板。事后抽样未看到外部持久连接，单独处理 Web 断言。
- `NODE_PATH="$PW/node_modules" python3 tests/ui/verify-minio-browser.py "$HOME"/Library/PhpWebStudy/app/minio-202606*/minio` 使用临时目录安装的 playwright-core@1.56.1 与 Google Chrome，禁止页面跨源请求，登录和运行中保存冲突通过。此测试与系统默认浏览器交接分开。
- `python3 scripts/check-migration.py --probe module.minio --include files --include panels --include tasks --include terminal --include cache --include wire --output "$OUT/probes.json"`，仅 ConfigScrollbar 因重载重测，加 --only ConfigScrollbar 后三次 thumb 到窗口底部均为 100 点，合并 [10 项结果](module.minio-probes.json)。架构普通、runtime、自测以及 wire --write --self-test 通过。共有 603 个方法，公共 Wire.ts 写回前后 SHA1 相同。
- L2 运行 `cargo test --offline --locked -p flyenv-core --lib package_manager::catalog::` 42/42，`cargo test --offline --locked -p flyenv-terminal --test pty` 4/4，`nsh test tests/architecture/StaticController.test.tsx` 和 Homebrew.test.tsx 各 1/1，`nsh test tests/ui/PackageCatalogUpgrade.test.tsx` 无界面 10/11，PHP 多 keg 清理按钮 y 偏差 20 点超出 3 点阈值。该测试、Brew 组件在入场前已有修改，本轮未改其布局。MinIO 自身预览实窗取消已验证。nsh check 仅报 src/modules/Neo4j/Module.tsx:76 的 ProcessStatus.generation 不存在，基点已有此读取，未修改该模块。二者保留失败，不计为通过。
- files 首轮完成字节断言但宿主出现开发重建，作废。停止并发写工程后，18:00:22 退出 0。picker 首轮等待回调变量超时，改为等待面板处理后读取真实文件和监听状态。两次选择同一临时目录，首次取消无绑定且空目录无写入，第二次确认后 storage.json 对应实际 bin，PID 55399 监听两个端口并生成 .minio.sys/format.json，停机通过。
- web 在点击期间用 lsof 仍未捕捉到成对客户端连接。改用 Chrome 插件读取真实标签，09:53:10、09:58:11、10:00:56 UTC 均为 Console 登录页，分别在 127.0.0.1 的 50228、50507、50619。后两次对应 PID 51827 和 53893。脚本分离剪贴板和打开操作，后者需另核对所打印端口与浏览器。插件拒绝附加，未能关闭临时登录页。服务均已停。
- [800](minio/common-small.png)、[1200](minio/common.png)、[1500](minio/common-wide.png) 对照原版。初次从 800 放大时[保持折叠](minio/common-wide-folded.png)，按后审建议改为先从 1200 放大再缩小，8467e2d6 通过。1500 展开后内容从约 294 点开始，四列。长字段在原生控件按可用宽度截断。原版截图及默认值差异见上方链接。
- [服务错误](minio/error.png)、[下载开始](minio/starting.png)、[部分下载](minio/receiving.png)、[取消](minio/cancelled.png)、[包会话重连](minio/brew-reattached.png)、[升级预览](minio/preview.png)、[日志轮转](minio/rotated.png)。

## 逐项观测

- MIO.core.entry · 9593d0b1 · direct 使用失效偏好，首开不选行即显示服务，选中真实六月版并持久化；install 空根直达版本页。
- MIO.core.failure · f39039a9 · 反例含候选 exit 41，PID 41324 恢复为 41498；同 inode 写入错误格式、替换目录与锁冲突均拒启。
- MIO.core.scope · 8467e2d6 · 原版 c39c72df 四页，复用 Mailpit 的下载与包会话、RustFS 的原生目录选择契约，每个实窗独立 HOME 与应用数据。
- MIO.ui.frame · f39039a9 · 英浅 800、1200、1500 全窗同配置对应 2、3、4 列，另在中文深色 800 点打开关闭详情，在 1440 点折叠还原侧栏。
- MIO.ui.controls · f39039a9 · 六组复选、折叠和草稿联动；common 粘贴 :19017 后立即保存，切换原文核对，仅改 Console 键，再保存 mtime 未变。
- MIO.ui.extras · 8467e2d6 · 服务、版本、配置、日志顺序一致，命令菜单 PATH 在 Alias 前，无 Port、专属右键或额外运行底栏。
- MIO.service.direct · f39039a9 · 正常行启动两版，四月 PID 44057→44134，六月 44571→44636，API 49651，Console 49652 仅首版启用；同桶对象各自重启读回。
- MIO.service.transition · f39039a9 · exit 延迟两秒看到行按钮禁用，收据对应 PID 45027，意外退出提示一次，重启 PID 45150。
- MIO.service.consumers · 8467e2d6 · 指定六月版组启动 PID 48263，回页 Console 恢复，侧栏停机；侧栏启动 PID 49209，托盘停止回收 50314 和 50315。MCP 另验八月版。
- MIO.messages.error · 9593d0b1 · direct 实占端口，单条英文消息包含端口，顶部 y=16 居中 x=600，无旧 notice 副本。
- MIO.messages.lifetime · f39039a9 · 首次手动关，再次错误 6.5 秒自动关；exit 独立意外退出关闭后轮询三秒无重复。
- MIO.installations.first · 8467e2d6 · first 两个真实目录，空偏好首选六月，有效偏好保持四月，两次都未点行，配置及相应 RELEASE 的日志标记可读。
- MIO.installations.coexist · f39039a9 · 两个完整 RELEASE 按时间降序，实际启动目标等于所选行。非零退出不作为有效 banner，无收据的受管程序不探测不删除。
- MIO.installations.path · 8467e2d6 · commands 保存 Local 备注，私有 profiles 登录 zsh 的 minio 及 miolocal 都解析至相应受管路径，别名执行返回 RELEASE。
- MIO.installations.rows · f39039a9 · 800 点横滚后 Alias 左移超过 20 点，操作与服务列各偏移小于 2 点，详情可返回。InstalledRows 另覆盖警告行。
- MIO.versions.catalog · 9593d0b1 · 七项 arm64 PGSTY 目录，首行 20260804000000.0.0，末行 20260214120000.0.0；Homebrew 为单配方 minio。
- MIO.versions.change · f39039a9 · 实窗发布收据 a1965c422ec9ca80068bcd2c2c115655748283916256cebd75c171cc629ade6e，强删返回再取消保留，输入 Force Delete 后程序目录消失。
- MIO.static.initial · f39039a9 · starting.png 的真实传输首帧显示下载中 0 B，轨道中央扫描线没有蓝色填充。
- MIO.static.partial · f39039a9 · receiving.png 同一 2× 扫描线 y=470，轨道 412 px，蓝色连续 3 px，对应 1%，installed.png 完成后移除进度条。
- MIO.static.cancel · f39039a9 · 实窗离开静态页返回取消，未发布，原位重试成功。Rust 实包测试另验证损坏缓存修复和拒删额外文件。
- MIO.packages.partial · 8467e2d6 · 42 个 catalog Rust 用例通过，缺失项与未信任 tap 不丢独立 core 行，安装身份不明时 ManagerTable 禁用变更；目标自身仅有一个 core 配方。
- MIO.packages.trust · 8467e2d6 · 隔离 brew 实窗执行 homebrew/core/minio，切页重连终端，取消卸载无命令，确认后对同一配方卸载并刷新，无第三方 tap。
- MIO.upgrade.preview · 8467e2d6 · 两个夹具 keg 1.30.0 和 1.31.2 指向 1.991.27，升级与清理预览均取消，零写入。公共 PHP 夹具位置失败另记。
- MIO.config.persist · f39039a9 · 保存前外部追加注释后尝试写旧草稿，磁盘字节及在线 PID 未变；无默认模板。测试文档模式重开与重复赋值保留。
- MIO.config.effective · f39039a9 · 隔离 Chrome 登录进入 /browser，Cmd+S 将 49799 换至 49800，PID 45265→45402，旧 Console 释放。另验临时证书、us-west-1 及请求上限。
- MIO.logs.rotate · 8467e2d6 · 实窗替换六月版 stderr，刷新后取消清空保留 rotated-日志，确认清空仅新文件归零，Finder 选中同一版本文件。
- MIO.tasks.owner · f39039a9 · 取消、发布及回收由 Packages 持有，真实传输中第二请求被拒，跨页返回仍可取消。MCP 对运行中删除核对确认及回收。
- MIO.tasks.partial · 8467e2d6 · StaticController 与 Homebrew 独立 NSH 测试覆盖已完成副作用和后续刷新失败、重试与隐藏通知。
- MIO.terminal.session · 8467e2d6 · pty 四测含同 key 不同 provider 的真实 shell、退出回收；TerminalProviders 同号句柄互不干扰，brew 内联会话重连成功。
- MIO.cache.restart · 9593d0b1 · 共享缓存三次独立进程累计探测 [1,1]→[1,1]→[2,1]，只重新执行变化文件。
- MIO.wire.contract · f39039a9 · check-wire 实际往返 82 DTO/枚举和 603 方法，新增 cancelStorage，旧 setStorage 保持字段，专属凭据请求仍拒绝。
- MIO.files.write · 8467e2d6 · 实窗导入不同合成凭据，另存 minio-custom.conf 遮盖凭据，原件未改，明确保存后保留本机根凭据和新注释。
- MIO.files.collision · 8467e2d6 · 同名冲突取消后保留 protected 字节，Replace 后逐字等于脱敏文档，未覆盖源文件。
- MIO.panels.native · 8467e2d6 · 打开和另存各取消两次，再次打开定位原目录，Finder 验证 minio.conf 与指定发行日志。

## 侧栏字标修正

原版 c39c72df 的 Minio/aside.vue 以 30×30、零内边距显示完整字标。此前只验证导航，漏看了默认 18 点图框对宽标的裁切。实窗尝试调整 viewBox 和展开路径均无效，已还原原始 SVG，与原仓 cmp 一致。沿用现有 asideIcon，指定 30 点和 contain。macOS arm64 以 verify-minio-first.py 的空偏好双发行场景单独启动 App.tsx，中文浅色 1450×948，选中 MinIO 后截取[完整窗口](minio/sidebar-wordmark.png)。NSH attach 51143 通过，2× 图上五个字母全部可见，宽 60 像素。此图取代此前截图中的侧栏字标观测。

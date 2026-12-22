# Apache 实窗增量

macOS arm64，2×，浅色英文，App.tsx 开发宿主，生产代码 aaed41f8。每个模式独立临时 HOME 和数据根，发现使用 /opt/homebrew/bin、/usr/sbin 等正常 PATH，未注入两个 httpd 的真实安装目录。默认截图为 1200×800，另有 800×800 和 1440×800。以下是分场景复现命令，选择需要的模式运行。

```sh
export PATH="$HOME/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin:$PATH"
work=$(mktemp -d)
for mode in direct common frames versions valid invalid unexpected
do
  python3 tests/ui/verify-apache-delta.py "$mode" "$work/native" --mirror "$work/mirror"
done
python3 tests/parity/verify-original-renderer.py --views apache --apache-fixtures "$work/mirror" --screenshots-dir "$work/original"
```

- direct 和 unexpected 均退出 0。空偏好主动选中 2.4.66，未手选版本和预设配置。18089 两次占用，各有一条顶部错误，手闭和自动关闭后不重复。释放后行内启动，PID 69634、私有运行路径和首页正文验证，停止回收。另起 PID 70580，核对命令行和正文后 SIGTERM，顶部 Apache stopped unexpectedly 关闭 3 秒未重弹，PID 与端口均消失。后者首试因夹具重复预占 18089 返回 EADDRINUSE，去除该模式无关的占位后复测。
- valid、invalid 退出 0。首个有效偏好夹具漏了 initialized，被数据根保护拒绝。补标隔离根后保留 /usr/sbin/httpd 2.4.59，失效路径回落 Homebrew。均未点行，配置出现回环监听，两个日志页均可进入。
- frames 退出 0。319b3221 侧栏图标绘制 54×54，原版 32×32，恢复默认图标尺寸后 aaed41f8 三宽度均 32×32。窄窗滚动 Alias 时右侧服务和动作固定，进入详情再返回，宽屏侧栏可折叠。原版只挂载 Apache 侧栏项，未对照邻居和绝对纵坐标。
- common 首轮受 Rust 重建干扰断连。冻结后退出 0，五项可见，Timeout 120 改 137 立即保存，其余字节未变，再保存 mtime 不动。原版同状态五项、启用状态与默认值，配置 87 字节 SHA256 为 2b15accecad19516b2c4111a58dca22037f1c7fc1fb280bdc72ae35da6c460f0。右下配置检查为原生增强。原版配置原文截图为运行态，仅比较编辑器内容。
- versions 首轮只等固定时长，截到 Homebrew 加载中。改等实际操作行后退出 0，httpd 可用 2.4.72、已装 2.4.66，操作 Update、Uninstall，MacPorts apache2 2.4.63 可安装，界面额外保留本机索引过期警告。未执行包变更。

原版取 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 Vue 组件和语言包，在隔离 Electron 回放。修复早期夹具缺少 MD5 配置副本映射、FileWatcher 导出后，原版三宽度首用与 Common 退出 0。初版两来源使用 2.4.66 静态数据，与本机目录不一致，废弃其版本页截图。按上述实测行更新 apache-adapters.mjs 并核对安装值，仅替换原版 brew 和 port 两图。版本行是原版组件回放，未在原版访问包管理器。原版日志和第二份配置为区分路径的合成输入，不能证明真实读写。

## 服务与站点

起点 df29e2b2，原版干净，新版保留已有 Brew、Tools、共享 UI 等未提交差异。实测不是签名包。设 FLYENV_TEST_APACHE_BINS=/opt/homebrew/bin/httpd:/usr/sbin/httpd。319b3221 生产实现，aaed41f8 测试，cargo test --locked -p flyenv-application --test apache_service -- --ignored --nocapture --test-threads=1 初次 2 通过，1 失败。

- S1、C1 真实 2.4.66 端口 57966 父进程 68493→68536，2.4.59 端口 57984 父进程 68577→68617。两份私有默认 Timeout 120，五项改值逐行对照实际运行文件，KeepAlive Off 收到 Connection: close。真实 200、404、双日志、过期文档、非法监听、错误版本停止、占用新端口时 -t 成功但拒绝重启，保留原代次、PID 和 HTTP，正常重启、退出后端口与运行目录回收。复测因运行配置新增五项。
- S2 真实跨版本 A 57953/68199 → B 57952/68235，拒绝候选保留原实例，偏好不变。复测因版本页绑定行控制与启动配置变化。
- H1 初次代理夹具自己占住 Nginx 站点端口 57949，Host 预检拒绝。保存前释放预留端口，仅重跑 apache_site_proxy，退出 0。Homebrew 58040→58041、Apple 58051→58052，子路径及查询串、302 Location 回写和删除后 404，本地首页可访问。后审发现 Host 子串可能命中 X-Forwarded-Host，6dbbdd86 改为按行计数并加入伪造 XFF 和 X-Real-IP，定向重跑两个 httpd 58377→58378、58387→58388 通过。HTTPS 上游只验生成规则。[旧站点证据](../apache-host-sites.md) 仅沿用站点 ID、TLS 密钥配对及退役日志回收，未据此推定反代与 PHP 组合。
- M1 同环境 cargo test --locked -p flyenv-application --test apache_mcp -- --ignored --nocapture，真实 MCP HTTP 审批与两套配置、两种日志，查询及端口失败保留 Apple，成功更新 Homebrew，58014 上 PID 68803→68816，HTTP 200，停机释放端口并保留选择。首测按启动组推定成功不改选择而失败，03e31d89 及 MCPTools.ts 单实例和 lifecycle.rs::remember 要求成功写回，修正测试后退出 0。
- M2 aaed41f8，python3 tests/ui/verify-apache-consumers.py group docs/v1/evidence/macos/apache-delta 和同命令 tray 均退出 0。组编辑器指定 Homebrew 2.4.66，PID 71351 / 58252 HTTP 200，选中保持 Apple，侧栏停。新根侧栏启动 PID 71496 / 58295 HTTP 200，关闭主窗后限定子进程 Swift AX 在托盘停止。两次 PID 与端口均释放，偏好不变。

## 来源与文件

- B1 319b3221 下 HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ANALYTICS=1 cargo test --locked -p flyenv-application --test apache_packages apache_real_homebrew_catalog -- --ignored --nocapture，退出 0。真实 Homebrew 只读 httpd active/installed 2.4.66、available 2.4.72。
- B2 cargo test --locked -p flyenv-application --test apache_packages，隔离 manager.py + 真 PTY，退出 0。排除错误描述，仅保留 apache2。clean 23 后重试 0，Brew 同 id 重连、中断未发布、重装 2.4.65、重复操作拒绝 catalogChanged，卸载后空。没有真实安装与卸载。
- E1 6dbbdd86，cargo test --locked -p flyenv-application --test apache_service apache_log_rotation，退出 0。双日志缺失、120 万字节多字节长行、追加、截断、rename 后旧清空被拒，新文件按身份清空，归档和兄弟日志保留，旧 API 可用。保护对象为文件身份，不限制同 inode 追加。
- C3 6dbbdd86，node --experimental-strip-types tests/architecture/apache-common.mjs 退出 0。五项启禁、保留 CRLF 与注释、重复值、防指令注入，旧主配置作用域和拒绝分支。仅取根级常用项，监听与日志级别保留当前草稿。

## 工程

[公共探针](../module.apache-probes.json) 8 项通过。第一次 macOS PATH 解析为 rustc 1.86，除 ConfigScrollbar 外的 7 项构建失败。命令前局部优先 Rust 1.100.1 后仅用 --only 重跑失败项。rust-objcopy 缺 libLLVM.dylib 提示，未影响测试退出码。

python3 scripts/check-architecture.py、--runtime、--self-test，python3 scripts/check-migration.py 均通过。cargo test --locked -p flyenv-apache -p flyenv-hosts apache 5 项通过，cargo clippy --locked -p flyenv-hosts -p flyenv-apache --all-targets -- -D warnings 通过。ohmyrust doctor、deps 退出 0，audit 退出 2，仓库 387 项，含 Apache 文件。nsh check 初次日志页标题传入值而非函数，修正后及 6dbbdd86 仅剩未改的 Neo4j/Module.tsx:76 TS2339 ProcessStatus.generation。严格目标检查缺验收索引，不能关闭。

## 后审增量

- E2 6dbbdd86，python3 tests/ui/verify-apache-delta.py logs docs/v1/evidence/macos/apache-delta 退出 0。两页分别先读 first 行，真实改名后新建中文内容，[访问](rotated-access.png)、[错误](rotated-error.png)手动刷新可见，取消字节不变，确认仅当前文件清零，原文件完整。未独立计时自动轮询。
- commands 同脚本 commands 退出 0。备注保存，菜单 PATH 在 alias 之前。最初把 env/apache 当成 bin，核对 slots.rs 实为安装根，修正到 env/apache/bin/httpd。隔离 ZDOTDIR 下 zsh -lic 查找 httpd 命中 Homebrew，localhttpd 为受管别名，实际 -v 报 2.4.66。未写用户 PATH。
- diagnostics.stderr 1bdcc116，FLYENV_TEST_APACHE_BINS=/opt/homebrew/bin/httpd:/usr/sbin/httpd cargo test --locked -p flyenv-application --test apache_service ordinary_row -- --ignored --nocapture 退出 0。首测 exit 72 缺失本次中文错误。以同一个已验日志句柄记录启动前偏移，早退与超时只读新增末 2048 字节。第二次 TERM 断言收到 143，核对 platform/process.rs 的 wait 后 exit $?，明确检验 128+15，不能区分主动 exit 143。最终 58783/75637→58782/75713，失败包装器中文恰一次、无历史行、静默 73、TERM 143，恢复旧 bin 和 HTTP。未单独制造 6 秒超时。cargo clippy --locked -p flyenv-apache --all-targets -- -D warnings 再通过。
- cache.restart 1bdcc116，cargo test --locked -p flyenv-application --test apache_service apache_disk_cache 退出 0。三次独立进程同一私有根，两份可执行夹具经 application.installed 验证版本并计数，冷扫 (1,1)，暖扫 (1,1)，替换首个文件 (2,1)。由旧 [同进程重开记录](../apache-service.md) 补足跨进程证据。
- service.transition 1bdcc116，同实窗命令 transition 退出 0。[受控 3 秒启动](starting.png) 经过临时 wrapper 后 exec 真实 2.4.66，操作中本行与其他行按钮均禁用，切日志再返回，仅一次启动，HTTP 200，PID 76747 与 18089 释放。

## MacPorts 系统实测

用户本轮单独授权安装并仅卸载新装的 apache2。系统原无 apache2，Homebrew httpd 2.4.66 不动。普通 port -y install apache2 会切换已装 apr-util、perl5 和重新激活 apr，改用 port -y -n install apache2，仅命中目标。sudo 非交互认证不可用。首次 macOS 管理员授权后 pwd 返回 not owner，复核未安装。在 /private/tmp 从系统认证窗口执行 /opt/local/bin/port -n install apache2，成功构建并激活 2.4.63_0+preforkmpm。apr 1.7.4_0、apr-util 1.6.3_1、perl5 5.34.1_0+perl5_34 未变。MacPorts 自动生成启动项，保持禁用，从未 port load。

1bdcc116 下 python3 tests/ui/verify-apache-delta.py installed docs/v1/evidence/macos/apache-delta 退出 0。[版本页](port-installed.png) Uninstall 点取消后无终端，二进制仍在，服务页真实发现 /opt/local/sbin/httpd，[启动](port-running.png) PID 11928，ps 参数为临时根，在 18089 取得 HTTP 200，停止后 PID 和端口消失。port -q dependents apache2 无输出，port -y uninstall apache2 仅命中本次安装。系统命令与实窗验证分别取证，未把系统管理员认证当成应用内 PTY。

系统认证执行 cd /private/tmp && /opt/local/bin/port uninstall apache2 @2.4.63_0+preforkmpm，deactivate 与 uninstall 成功。port installed apache2 返回 None，/opt/local/sbin/httpd、apachectl 均已移除。Homebrew httpd -v 仍为 2.4.66，三项依赖版本不变。保留现有 /opt/local/etc/apache2/httpd.conf 和日志目录，不另行删除。相同实窗命令 removed 退出 0，[版本页](port-removed.png) 恢复 Install，取消无终端，服务表不再含 MacPorts 行。

B3 同脚本 packages，1bdcc116，隔离 manager.py + AppKit 真实 PTY。仅识别夹具 2.4.65 后操作。首次卸载确认守卫漏掉空格路径的 shell 引号，拒绝执行，改以 shlex.quote 比对完整命令后通过。正式入口点击安装、离页返回[会话恢复](brew-reattached.png)、结束后刷新、卸载取消零执行、确认后移除，检查调用和文件标志。无真实 Homebrew 改动。

## 文件面板限制

6dbbdd86 cancel 通过。初次临时目录不在 Swift 允许的 /tmp 下，修正后真实打开、保存面板各连续取消两次。导入遇到前台为 Chrome、目录视图和 AX 递归耗时问题。按开发宿主子 PID 和私有临时根激活并定位精确文件。1bdcc116 的 panels 捕获到 Merge Apache settings? 对话框，摘要仅 Timeout 139，草稿仍为 127.0.0.1:18089 和 LogLevel warn，Timeout 变为 139。但附加测试没有接管取消，发生了默认确认。使用独立文件夹时也出现无法定位输入，未取得稳定的取消/确认与源字节证据。旧配置原文不自动加载。用 Homebrew .bottle/etc/httpd/httpd.conf 的副本加原版 Timeout 120、PidFile、IncludeOptional 行，Node 执行 legacySettings 得到的合并摘要仅 Timeout 120。

C4 独立 export 模式首次误用系统默认临时目录，被 Swift 私有路径保护拒绝。指定 /tmp 后 python3 tests/ui/verify-apache-delta.py export docs/v1/evidence/macos/apache-delta 退出 0。AppKit 从 Common 修改 Timeout 139，切原文，经系统保存面板另存到 Apache-Export，确认导出内容只有该项变化、原配置与旧样本未写、恢复默认回到 120。未声称同目录覆盖、重名冲突、Finder 选中通过。

## 2026-12-23 默认文件纠偏 · default.pair

起点 fecb9e1f，原版 c39c72df。原先双版本测试新增读取同名 .default.conf 后报 NotFound。现在配置首次创建读取已核验 httpd -V 的 SERVER_CONFIG_FILE，提取简单全局设置，保留 Timeout 120 和回环高端口，私有目录、日志和模块由运行配置同一渲染器生成。主文件与默认均以 no-clobber 发布，已有主文件在请求默认时补副本。运行时以 -d 指定独立目录，站点动态附加。直接复用任意第三方模块、Include 和旧 MD5 模板仍未覆盖。

- Rust 1.100.1，cargo test --locked -p flyenv-apache 4 通过。FLYENV_TEST_APACHE_BINS=/opt/homebrew/bin/httpd:/usr/sbin/httpd cargo test --locked -p flyenv-application --test apache_service -- --ignored --nocapture --test-threads=1 3 通过。因 PID 改相对运行目录及共用主配置渲染，覆盖切换回退、站点代理和双版本服务。2.4.72 端口 59511、2.4.59 端口 59523。单独 -t 读取两份真实默认，改默认到 123 后 API 读到 123，拒绝链接和篡改受管段，缺失重建不改主配置。
- python3 tests/ui/verify-apache-delta.py common /tmp/apache-default-final 首次并行编辑测试触发热重建，废弃首次结果。停止编辑后重测退出 0。[恢复草稿](default-restored.png) 120 → 保存 137 → 重复保存 mtime 不变 → 恢复 120 时磁盘仍 137 → 保存后两文件相同。另在已有四行配置的调试根补 1324 字节默认文件，主文件仍 87 字节。预览最初以整行等于 DocumentRoot 误判，改查行前缀后通过。
- Clippy 初次命中 1.86，局部优先 stable 1.100.1 后 cargo clippy --locked -p flyenv-apache --all-targets -- -D warnings 通过。后审增量针对续行与重复标识执行 cargo test --locked -p flyenv-apache installed_values、node --experimental-strip-types tests/architecture/apache-common.mjs 及同一 Clippy 均通过。未更改桥接协议。

## 2026-12-23 按安装文件全文初始化 · full.template

本段取代 acc0ffc4 的四行配置、受管尾段及读时补文件结论。原版固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。tests/parity/apache-default.cjs 直接从该提交提取 #resetConf 首建片段，文件读取和 httpd -V 使用实际安装，写入接到内存，分别逐字节断言两份落盘结果。原生旧实现先报 MD5 主文件不存在。测试脚本第一次转换 TypeScript 遇到函数外 return，改在函数内转换。

- App.tsx 实窗 python3 tests/ui/verify-apache-delta.py common /tmp/apache-original-common、valid /tmp/apache-original-apple 均通过。[首次启动前](config-before-start.png) 配置缺失只读，保存与恢复禁用，磁盘无主文件和默认文件。逐行启动并停止，Homebrew 2.4.72 的 b7595f5386a138f35a724a8ed4a26017 两份各 21738 字节，系统 2.4.59 的 bfd104dd211ab9e6cd0bbf1210ff2ba8 两份各 22100 字节，四个结果均与原版完全相同。字节数含本轮临时路径。配置入口保留安装文件注释、模块、段落及顺序。Common 保存 137 后，外部把测试副本改成 123，按钮实际读取 123，再换回原副本恢复 120，磁盘主文件此时仍 137，显式保存才一致。[恢复原稿](config-original-restored.png)
- 启动前先占住私有端口，验证写文件在尝试监听之前。普通已存配置不会覆盖或补写默认。额外测试相对安装路径、缺源不生成、Define SRVROOT 修正、原安装文件不变。原生历史 SHA-256 键下的改稿只迁到缺失的主文件，旧文件保留，默认始终来自安装源。原版前置 Timeout 和发行版已有全局值并存时运行采用后者。
- macOS arm64 Rust 1.100.1。cargo test --locked -p flyenv-apache 6 通过。FLYENV_TEST_APACHE_BINS=/opt/homebrew/bin/httpd:/usr/sbin/httpd cargo test --locked -p flyenv-application --test apache_service --test apache_mcp -- --ignored --nocapture --test-threads=1 通过。改路径和初始化时机后验证 MCP、代理、版本切换、双真实 HTTP 和清理。cargo test --locked -p flyenv-application --test host_sites apache_and_nginx -- --ignored --nocapture 使用 apache-host-sites.md 的 PHP 版本和安装环境，双 TLS/FPM 通过，59912–59917。独立后审增补旧稿与重复 Timeout 后重跑模块单测与 Clippy 通过。
- node --experimental-strip-types tests/architecture/apache-common.mjs、nsh test tests/ui/ConfigActionsReview.test.tsx --target macos、python3 scripts/check-architecture.py 通过。nsh check 仍只有 Neo4j/Module.tsx:76 TS2339。Rust 构建有已知 rust-objcopy/libLLVM 提示。
- full.template 仅指 macOS 默认文件与读取行为。服务继续在私有运行目录以回环高端口监管，外部 Include、安装级模块和外部目录不会直接执行。编辑器对运行不支持的安装指令变更会拒绝保存。未将该证据外推到任意配置执行、手动导入面板、Linux 或 Windows。
- 后审修复后，已有旧 87 字节主文件的开发宿主走正常启动、停止和配置页，原 SHA-256 文件不动，MD5 主文件及副本各 21658 字节，原版脚本逐字节匹配。python3 tests/ui/verify-host-sites.py --nginx /opt/homebrew/bin/nginx --httpd /opt/homebrew/bin/httpd --openssl /opt/homebrew/bin/openssl 首次因侧栏虚拟化未显示 nav-hosts 超时，增加向上滚动后通过，Apache 60036/60037 实测 HTTP、TLS、编辑、删除及退出。

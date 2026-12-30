# Linux 帮助程序验收

2026-12-28，原版 `c39c72df`，新版起点 `a8715b64` 加本轮工作区。Apple Silicon 上 vfkit、Debian 13 ARM64、系统内核 6.12.117+deb13-cloud-arm64、systemd 257。使用独立临时内存文件系统，禁用联网、磁盘及宿主共享。只有来宾里有一次性的测试用户、sudo 策略与密码。请勿在日用系统手动执行脚本中的来宾指令。进程、证书、hosts、系统服务和用户写入随虚拟机销毁。以下为 v52 工作区阶段实测，后续变动须按下文再跑。

## 实际观察

| 入口 | 验收结果 |
| --- | --- |
| 手工 Hosts | 未安装时，普通可读文件在手工入口仍返回明确的缺少密钥原因。安装后在客机中把文件设为仅 root 可读。普通读取被拒，UID 1000 的正式应用通过签名读取、替换、核准无变化、拒绝旧摘要及再次消费票据，最后还原原始内容。读取没有创建空的站点清单。 |
| 正式应用安装前及安装终端 | 普通启动不要求装 Helper。错误配置失败，不进入提权重试。真实 sudo PTY 中断能释放所有权，下一次输入不回显，恢复接回原会话。安装后验活，重复修复验证同一受管用户及根。 |
| Nginx 和 Numa | Nginx 在 81、18088 均返回 HTTP 正常，Numa API 与 DNS 分别在 53、10553 验证。低端口进程 CapEff 为 0400，切到普通端口为 0。停止后 TCP 不再可连接，DNS 的 UDP 监听已释放。 |
| Apache、Caddy、FrankenPHP、Tomcat | 正式配置保存和服务控制，依次监听 83、84、85、86，UID 1000，仅有 CAP_NET_BIND_SERVICE，HTTP 均为 200。独立模拟监听器用于固定前台参数的反例。 |
| 端口工具 | 上述 8 个端口的签名查询均包含实际监听者。普通用户 PTY 用 sudo 只终止选中的子进程，兄弟进程和监听进程存活。随后将唯一监听描述符交给另一测试进程并选择它，等候信号 9，重新签名查询得到空行，再次绑定同一端口成功。 |
| Pure-FTPd | 系统 D-Bus 和 systemd 专用服务，真实 Pure-FTPd 1.0.50。新增用户登录 230，更换密码后旧密码 530、新密码 230，删除后登录 530。未知启动结果不重放，停止失败保留所有权。 |
| 站点 | 正式启动、开关、编辑、关闭和签名回执。通过站点保存签发并信任受管根，OpenSSL 验证成功，复用原有根。旧根、路径替换、非受管锚和更新失败用私有目录反例覆盖。 |

末轮组合测试结束时应用组 9 项通过，单独安装前与启动开关各 1 项通过。其余分组包含 Go 调度、平台、Nginx、Numa、Pure-FTPd、站点注册和真实同步。最终标记为 `GUEST_DONE status=0`，脚本额外检查每一组及每个正式监听证据。该组使用服务和应用路由。桌面流程单列，其他发行版和发行安装器待验。

关闭服务启动日志的读端后也核对了两个时序。启动内由本次 stderr 给出低端口拒绝时仍识别原因，启动后继续排空 stderr 直至子进程退出。历史日志不能触发本次授权。对应断言是 `a_closed_log_does_not_hide_a_bind_denial_during_startup`、`a_closed_log_still_drains_stderr_after_startup`、`only_this_attempts_stderr_can_request_helper`。

## 复测

从仓库根运行。使用 ARM64 Linux 原生构建机或带目标 libc、OpenSSL 和链接器的交叉环境。将验证过的 Debian 13 arm64/all 软件包按 `tests/parity/verify-helper-linux.py` 的 PACKAGES 列表命名为包名加 .deb。内核包单独传入。此次用经发行签名校验的 InRelease、Packages.xz 和逐包 SHA256 取得。输入目录另放 [Numa 0.25.4](https://github.com/razvandimescu/numa/releases/tag/v0.25.4) 的 Linux arm64 包 numa.tgz、[Caddy 2.10.2](https://github.com/caddyserver/caddy/releases/tag/v2.10.2) 的 Linux arm64 包 caddy.tgz 和 [FrankenPHP 1.14.3](https://github.com/php/frankenphp/releases/tag/v1.14.3) 的 Linux aarch64 程序 frankenphp。脚本核对三者的固定 SHA256。

```bash
# D 是装有这些输入文件的独立绝对路径，VF 是 vfkit 可执行文件。
export GOOS=linux GOARCH=arm64 CGO_ENABLED=0 GOWORK=off
(cd helper-go && go build -mod=readonly -trimpath -o "$D/test-helper" . && go test -c -o "$D/test-go" .)
go build -o "$D/listener" tests/parity/helper-linux-listener.go
export CARGO_PROFILE_TEST_DEBUG=0
build_guest_test() {
    local name="$1"
    shift
    cargo test --no-run --locked --offline --target aarch64-unknown-linux-gnu "$@" --message-format=json |
      python3 -c 'import sys,json,shutil
bins=[j["executable"] for line in sys.stdin if (j:=json.loads(line)).get("executable") and j.get("profile",{}).get("test")]
assert len(bins)==1,bins
shutil.copyfile(bins[0],sys.argv[1])' "$D/test-$name"
}
build_guest_test numa -p flyenv-numa --lib
build_guest_test ftp -p flyenv-pure-ftpd --lib
build_guest_test rust -p flyenv-platform --lib
build_guest_test nginx -p flyenv-nginx --lib
build_guest_test client -p flyenv-hosts --lib
build_guest_test app -p flyenv-application --test helper
python3 -B tests/parity/verify-helper-linux.py --vfkit "$VF" --packages "$D" \
  --kernel-deb "$D/linux-image-6.12.117+deb13-cloud-arm64.deb" --binaries "$D"
```

## Tomcat 信任及自动恢复

在同一套隔离镜像中另验 Tomcat 自动证书。客户机准备系统根列表时仅预置发行版已有的 ISRG Root X1，保留正常系统信任链初始化步骤，无预置 FlyEnv CA。新建自动 SSL 站点、通过已登记的帮助程序导入受管公开根、删除叶文件、重新部署后通过系统信任连接实际 SNI 站点。观察到 `Tomcat SNI verified with system trust after automatic repair` 及 `GUEST_DONE status=0`。没有将来宾证书写入宿主系统。本次组合中应用组 9 项通过，安装前、启动开关、Tomcat 独立分组各 1 项通过。

2026-12-28 再验最新的 v52、Web 和 Tomcat 路径。同一次离线启动中，每轮先清除来宾的测试根，重建来宾系统信任库，再分别重跑实际签发和 HTTPS 访问，排除沿用上一轮证书造成的假成功。控制台分别输出 `Tomcat SNI verified with system trust after automatic repair (save)`、`(sibling)` 与 `(launch)`。前者为主站点保存，中间为编辑另一站点触发补签，最后为显式启动时补签。应用主组 9 项通过。来宾退出前停止测试服务，返回 `GUEST_DONE status=0`。该轮只取服务证据。

## 桌面授权与安装后补写

[实窗记录](helper/)及[独立复核](../../reviews/helper-desktop-post.md)使用 Debian ARM64 每例全新 X11 会话，Xvfb 1200×800，GTK 正式入口与独立进程的系统授权代理。应用以 UID 1000 运行。无需向宿主挂载任何目录，镜像未提供网络设备。测试用户只存在于当次内存文件系统。脚本在窗口归属确认后输入一次性测试凭据，终端还检查 PTY 已停止回显。

- 设置流程在首次站点请求时取消安装。查看末行提示、打开手工终端，在安装中按 Escape 和点击确认都不能提前关闭。输入任何凭据之前，沿[锁定窗口](helper/locked.png)的首行从 (178,266) 向右拖 60 像素。[按 Ctrl+C](helper/terminal-selection.png)后比对来宾剪贴板的七个字符 `[sudo] `，含末尾空格。同一 sudo 进程仍在等待。清除选区后再次按 Ctrl+C，[终端退出](helper/interrupted.png)，没有安装。三帧顶部均保留授权说明。测试还检查前两帧的密码提示在原位，第三帧已移除。再次授权成功，并在已安装时从设置中再次维护。每次确认主进程变更、服务开机启用、进程属主、策略文件、密钥可读以及 socket。
- 成功后选择[横跨自动折行的末尾](helper/terminal-wrapped.png)，仅选上一行的 `p` 和下一行的 `air.`。来宾剪贴板为 `pair.`。改为只选 `pa` 时，修正前得到 `p`、换行、`a`。修正后 Ctrl+Shift+C 只得到 `pa`。原行还有多个 p，不能据首个 p 截断。选择[上一条服务消息及完整结果](helper/terminal-mixed.png)，Ctrl+Shift+C 保留两条消息之间的换行。单独复制 100 字符结果时没有额外换行。原版 XTerm 两个快捷键在三档窗口都分别触发一次复制。再调至同样的 96 列，验证第二行是自动折行，剪贴板得到 `pa`。记录见[选区后审](../../reviews/helper-terminal-selection-post.md)。
- 复测前遇到过两种故障。拖选时外层滚动使说明移出视口，随后即便单行复制成功，跨行时原生控件仍会把软折行复制为换行。当前由安装窗口限定快捷键，在已知连续输出里查找选文。保留真实换行，多处匹配时还需分隔符一致且列数能独立核实软折行。详见[输入与显示的差异](../../modules/helper-terminal.md)。
- 应用确认后，缺 pkexec 和 kdesudo 时通过可交互终端安装。MATE 的实际图形确认成功时没有出现 sudo 终端。MATE 的 Escape 取消没有写入、服务或回退。LXPolkit 的拒绝转交手工终端并可完成安装。126 和 127 是在各自代理上先用独立的 `pkexec --disable-internal-agent /usr/bin/true` 复现得到的退出码。正式应用流程另验窗口、授权进程和实际结果。
- 在安装确认打开后换成新登记，并移走旧的预览文件。对 retry、maintenance、approval、policy 分别核对新主域名及别名，默认启用 IPv6 时，系统文件和预览必须分别有主域名与别名的 127.0.0.1 和 ::1 记录。每个文件共四条，每种只出现一次。缺失、重复、旧预览或服务 PID 未发生预期变化都失败。
- 在确认时将来宾的登记清单改为无效 JSON，成功后看到[独立的补写错误](helper/policy-unsynced.png)。检查服务已启动、系统文件摘要未变、没有生成伪预览，也没有额外的 sudo 或 pkexec。此例覆盖解析失败。
- `policy-readonly` 预先把客机内的系统文件只读挂载，先确认连 root 也写不进去。执行实际安装后进入签名发布，原子替换被拒绝。检查[写入错误](helper/policy-rejected-write.png)、系统文件摘要未变、本地预览已经更新、服务仍在运行。未再次请求授权。
- `policy-lost` 在服务已安装且站点页面可见时停止该服务。第一次进入手工编辑同时看到[读取错误和一次安装确认](helper/outage-prompt.png)。[取消](helper/outage-cancel.png)后未安装也未写文件。由外部重新启动服务，检查[空编辑区](helper/outage-wait.png)与[手动刷新后的正文](helper/outage-refresh.png)。脚本检查前景确认按钮、错误提示和正文的出现及消失。
- `policy-allow` 安装后从站点顶栏打开系统文件，在首行键入注释。[保存确认](helper/manual-confirm.png)分别以 [Escape](helper/manual-cancel.png)、[Tab 后回车](helper/manual-tab-cancel.png)、[方向键后回车](helper/manual-left-cancel.png)取消。再按 [Ctrl+S](helper/manual-keyboard.png)、回车[写入](helper/manual-applied.png)。除首行外的文件内容与保存前摘要相同，本地预览和服务 PID 未变。从侧栏[确认退出](helper/manual-quit.png)，等待应用正常退出，主域名和别名已清除，测试注释和原来主机记录仍在。每次实际截图都检查确认框可见性，避免只验证键盘事件。

复验时额外按 `tests/parity/verify-helper-linux-desktop.py` 中的 PACKAGES 与 POLICY_PACKAGES 提供 Debian 13 arm64 或 all 的包。运行全套或 `--scenario settings` 时另备 `xclip.deb`，只在来宾独立的 X11 会话读取模拟用户输入前选中的提示文字。把 ARM64 GTK 应用命名为 FlyEnv，帮助程序命名为 test-helper。以下 Rust 命令使用与正式打包相同的 NSH 特性，在已具备目标 GTK 开发库和链接工具链的工作区运行。

```bash
nsh build App.tsx --out "$D/frontend"
cargo build --manifest-path .nsh/rust/linux-app/Cargo.toml --no-default-features \
  --features js,editor,highlight,term,svg,websocket,net,zlib,crypto,rich-editor \
  --offline --locked --target aarch64-unknown-linux-gnu
cp target/aarch64-unknown-linux-gnu/debug/nsh-app-flyenv-native-linux-app "$D/FlyEnv"
python3 -B tests/parity/verify-helper-linux-desktop.py --vfkit "$VF" --packages "$D" \
  --kernel-deb "$D/linux-image-6.12.117+deb13-cloud-arm64.deb" --binaries "$D" \
  --screenshots-dir "$D/helper-desktop"
```

### 等待系统授权与退出

修正后的 13 个独立客机全部返回 0，共留下 101 张实窗截图（设置 15 张，其他 12 个场景 86 张）。13 次应用结束后均无 sudo、pkexec 或 polkit-agent-helper-1 残留。`policy-allow` 先取消托盘退出，手工保存后从侧栏确认退出。`policy-quit` 在授权中通过托盘确认退出。其余场景由脚本结束应用。这里没有模拟宿主崩溃或授权后安装脚本执行到一半时退出。

三端选区复核时用同一套 ARM64 输入跑完上述 13 个场景。另修正只拖到下一行首个空格的复制行为后，重跑涉及终端复制的设置场景。归档保留这次的 15 张和其他场景的 86 张。重试安装和再次维护的主进程分别为 525、758，确认前后分别复查 retry.invalid、maintenance.invalid。下表给出验证输入的 SHA-256，便于区分同一轮截图及后续结果。

| 验证输入 | SHA-256 |
| --- | --- |
| FlyEnv | `c82d32d2e1822f405833e419cd2cae6f9a4450e74b528ecfaa2a550c4a7179a7` |
| test-helper | `8f6b7956fe08f68e1ffbab2c4872870c68dc90aca74d8a1372886f27bd74fea6` |
| 13 场景 bundle.nshc | `dcfc3c1f219d41c7e2efdd56abb57e9b9bd0fe284ec21a13c7e388c4830c160c` |
| 设置复测 bundle.nshc | `4eb0d6986b3737a67cc8729a137d73f98d9cc1d8d10fa9b9fcb555a5b612120f` |

首轮 13 个客机的复核发现，新增的 Linux 安装按钮在原版没有对应入口，并且可能在站点补写完成前读到旧内容。已移除该入口及其自动重读。原版 `AppHelper.needInstall` 只在空闲时发送询问。下述重试必须通过用户的再次读取触发。第 302 秒复查原授权进程和窗口，未缩短应用的 300 秒超时。

| 系统仍在等待时的操作 | 实际结果 |
| --- | --- |
| [界面超时](helper/policy-expired.png)后关闭提示，回到 MATE 按 Escape | 等待结束时原进程、原授权框仍在。取消后没有安装、预览、系统文件变更或手动安装 |
| 超时后直接允许 | [成功消息](helper/policy-late-success.png)仍可见。没有补写、没有重发先前的读取。用户[主动刷新](helper/policy-late-refresh.png)才看到内容。系统文件摘要不变 |
| 超时后系统授权还在，此时[重新读取系统 Hosts](helper/policy-pending-read.png) | [原窗口和进程保留](helper/policy-pending-waiting.png)，无重复询问。Escape 后再次读取，只有[确认](helper/policy-pending-again.png)后才有[新授权](helper/policy-pending-new.png)。安装和补写成功后[没有抢先显示旧内容](helper/policy-pending-ready.png)，[手动刷新](helper/policy-pending-refresh.png)可见完整映射 |
| 超时后 LXPolkit 拒绝 | 出现[拒绝消息和手动安装终端](helper/policy-refused-fallback.png)，当时尚无写入。终端[安装完成](helper/policy-refused-recovered.png)后服务和映射有效 |
| [托盘退出](helper/policy-quit-confirm.png)时图形授权仍未结束 | 经应用发布的 D-Bus 菜单触发 Exit，正常退出会结束授权。服务、预览和新映射均不存在 |
| 在手工编辑有改动时选择[托盘退出](helper/manual-tray.png)再[取消](helper/manual-tray-cancel.png) | 取消后继续原编辑流程，原内容仍能保存。后续正常退出只清理受管映射 |

单例复测可在上述桌面命令末尾加 `--scenario policy-pending`。只检查系统授权退出时用 `--scenario policy-quit`。这些结果限定于上文两个授权代理和 ARM64 GTK。

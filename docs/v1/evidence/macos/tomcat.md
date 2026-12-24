# Tomcat 两套发行的正式服务

macOS arm64，产品从 `1507034` 合入主线。Apache Tomcat 9.0.120 和 10.1.63 的官方归档先核对 SHA-512，再解包到测试目录。普通窗口分别用 Oracle Java 21 和 Homebrew OpenJDK 25。历史原版测试、实际版本和下载来源见[前审](../../reviews/tomcat-service-pre.md)。

生产 Rust provider 用实际 Java 21 与两套 Tomcat 运行独立 JSP。端口 49451 和 49452，记录首批两个可用 JVM 47484、47599。真实新候选含一个无法加载的 Server 类，失败后上一代 JVM 重启，原私有 JSP 可读。另留住候选回环端口，重启请求拒绝，旧 PID 和 HTTP 响应保持。应用所有者重开、访问两个目录的独立 JSP、最终确认端口回收。实际用例 1/1，6.91 秒。

四个普通窗口经过选择、`CATALINA_BASE`、保存 `server.xml`、打开 `web.xml`、真实 JSP、 Catalina 输出与诊断。实际窗口首次 9.0.120 JVM 50032、HTTP 50288，10.1.63 JVM 50173、HTTP 50289。正常窗口停机后检查实际访问日志并关闭端口。使用各自的 JDK 重开，两份 JSP 仍返回各自 Tomcat 版本。复跑退出 0。第一轮窗口夹具将数字零直接交给 NSH 谓词，改为显式布尔判断后通过，产品代码未随此修正改变。

```sh
JAVA_HOME=JDK21 FLYENV_TEST_TOMCAT=TOMCAT9:TOMCAT10 \
  cargo test --locked -p flyenv-tomcat --test foreground -- --ignored --nocapture
python3 tests/ui/verify-tomcat.py --archive TOMCAT9_ARCHIVE TOMCAT10_ARCHIVE \
  --sha512 SHA512_9 SHA512_10 --java-home JDK21 JDK25 --screenshots-dir OUTPUT
```

`FLYENV_TEST_TOMCAT` 将两份解包目录按平台 PATH 分隔符连接。用例使用回环与临时文件。Tomcat 单元测试 2/2、Clippy、NSH 检查、两份 Cargo 锁、架构运行时与反例、wire 39 DTO/枚举及 80 个模块操作通过。Homebrew 普通版本页与 MacPorts 路由拒绝已接入，实际软件包写入另验。

[运行 9.0.120](tomcat-running-1.png) · [运行 10.1.63](tomcat-running-2.png) · [server.xml](tomcat-server.png) · [Catalina 输出](tomcat-console.png)

## tomcat.catalina-log · 2026-12-24

原版 Logs.vue Unix 分支与 e1d220d9 的路径一致。起点实窗在 JSP 后 5 秒内找不到 console 编辑器，出现 Access Log 与 Catalina Output。因移除分段与切换目标，按上方 verify-tomcat.py 命令重新运行。两份归档来自 archive.apache.org，对照独立 .sha512 文件通过。macOS arm64 App.tsx 1200×800 四窗退出 0，9.0.120 PID 96723 端口 54218，10.1.63 PID 97304 端口 54219，保存、JSP、直接进入日志看到 org.apache.catalina、无分段及访问编辑器、访问文件仍有 GET、停止和重开均通过。[单页](tomcat-direct-log.png)。不是原版同状态视觉签收。

## tomcat.static · 2026-12-24

起点缺 tab-static，普通窗口等待 5 秒失败。接入 versions 后运行
`JAVA_HOME=$(/usr/libexec/java_home) python3 tests/ui/verify-tomcat-static.py --version 10.1.63 --screenshots-dir OUTPUT`。
独立空根真实 POST、[目录](tomcat-catalog.png)、真实下载并跨页返回、[发布](tomcat-installed.png)、执行 catalina.sh version、自动选中、取消删除、错误短语禁用、确认删除及保留 server.xml 字节通过。未写系统包。后续补原版 AppDir 识别与目录绑定，另验。架构 self-test 与 runtime、nsh check、Tomcat 3 单测通过。ohmyrust doctor 退出 0、audit 0 errors，deps 报 32 组重复依赖，未改依赖。

## 目录、配置与监听 · 2026-12-24

- 新增目录前，foreground 的 selected_external 测试实际得到 unsupported_capability。接入后按首段 foreground 命令实跑，Java 21 读取新目录，server.xml.default 不存在返回 None，手工创建后返回原文。旧修订不能写新目录，MCP provider 返回新路径。临时 OpenSSL 自签证书放在临时根，curl --cacert 访问 HTTPS，HTTP 与 HTTPS 都读到 Selected base。重开读回，替换目录未被写入。证书使用绝对路径，未验相对路径。
- 后审发现运行目录替换风险。增加同一安装选第二目录、错误 Server 类重启，旧 JSP 恢复。移走运行目录再在同名目录写哨兵，停机后读报 NotFound，确认误删。按目录身份清理后上述两项与两版本晚失败恢复 2/2 通过，原 JVM 9488、9886，端口 55249、55250。另以单元反例核实第二安装的数据目录阻止卸载重叠树。cargo test --locked -p flyenv-tomcat --lib 5/5，cargo clippy --locked -p flyenv-tomcat --all-targets -- -D warnings 通过。见[复核](../../reviews/tomcat-post.md)。
- 因首选、目录工具、编辑器和运行配置变化，verify-tomcat.py 增加不点行断言后复跑。首个可用 10.1.63 自动选中，普通四窗 JVM 6249、6947 端口 54913、54914，两版 JSP 与日志、停止重开通过。目录面板使用 JAVA_HOME=JDK21 python3 tests/ui/verify-tomcat-picker.py --distribution TOMCAT10。后台窗口取消两次无写入，无法激活选择器（驱动退出 18）。按驱动前提改前台限定子 PID 与临时根，取消两次、选择、读取 bin 映射及 server.xml 均通过。
- python3 tests/parity/verify-original-renderer.py --views tomcat --screenshots-dir OUTPUT 使用固定原版组件与隔离 store。对照[原版 1200](tomcat/original-service-1200.png)与[原生 1200](tomcat/tomcat-first.png)的英文浅色停止态，版本、顺序、五标签、目录编辑与七表头一致。绝对路径和侧栏其余项不同。原版[800](tomcat/original-service-800.png)、[1440](tomcat/original-service-1440.png)和[测量](tomcat/tomcat-renderer.log)仅作参考。
- python3 scripts/check-migration.py --probe module.tomcat --output docs/v1/evidence/macos/module.tomcat-probes.json 首次 InstalledRows 打开前宿主 SIGSEGV，另两例通过。构建完成后仅加 --only InstalledRows 单独复跑，3/3 通过，未确认崩溃根因。[九组回执](module.tomcat-probes.json)不能代替 Tomcat 入口覆盖。

## 站点与系统包 · macOS arm64

本轮 0962e780 之后的站点接入。版本 10.1.63 来自同一已核验归档。未改系统 hosts、PATH 或系统证书。实窗英文浅色 1200×800。

- `JAVA_HOME=$(/usr/libexec/java_home) FLYENV_TEST_TOMCAT=TOMCAT10 cargo test --locked -p flyenv-application --test tomcat_sites -- --ignored --nocapture`。AppContext 正式扫描、选择、站点桥及控制接口。两个域名同端口 HTTP、同 HTTPS 端口按 SNI 各用自己的 PEM 验证，外部路径含空格和 &，/mapped 和 /pretty 返回 External。新增 WAR 后运行实例重启，/war/index.jsp 返回 External。手写 mapped.xml 冲突时旧站点继续响应，手写文件和 host.json 不变。最初直接种两站点只证实启动；改用桥新增时触发第四站点许可，保留越限拒写和 legacyReview 隔离断言，减少一条夹具后验证正常新增、过期 revision 拒绝、删除、重加和编辑，PHP 行不变。后审后追加自动签发、复用、删除与同目录哨兵，1/1 通过。自签根只在临时根，未安装信任。
- `JAVA_HOME=$(/usr/libexec/java_home) python3 tests/ui/verify-tomcat-sites.py --distribution TOMCAT10 --screenshots-dir OUTPUT`。起初虚拟侧栏未滚回站点导致驱动超时。显式滚回顶端后从 Site 选 Tomcat Projects，实际[抽屉](tomcat/tomcat-site-drawer.png)保存 drawer.test，检查[列表](tomcat/tomcat-site-saved.png)及 host.json。编辑备注，服务行启动后 curl 回环带 Host 取 JSP 为 Site 5。停止，取消删除保留备注，确认删除后[列表](tomcat/tomcat-site-removed.png)和文件均空。因共用入口增加切回 PHP 的 L1 用例，打开并关闭 PHP 新增页，PHP 列表不显示 Tomcat 行，回到 Tomcat 后原记录未变。四步之后新增此检查，五步通过。
- `python3 tests/ui/verify-tomcat-brew.py --screenshots-dir OUTPUT --approved-install --version 10.1.63`。只在本轮用户明确同意安装、卸载和 7 项可能升级后运行。Homebrew 实际[目录](tomcat/tomcat-brew-before.png)无 MacPorts，安装期间切页回连。遇到交互询问，通过该隔离窗口的 nsh test --attach 选中 brew-task-terminal，核对依赖后按 y 和 Enter。终端成功，libexec/bin/catalina.sh version 返回 Apache Tomcat/10.1.63。[取消卸载](tomcat/tomcat-brew-cancel.png)保留文件，确认后[恢复 Install](tomcat/tomcat-brew-after.png)，文件消失。未重跑系统写入。脚本在有交互确认时需要操作者逐项核对并输入。
- `brew uses --installed openjdk` 无结果后卸载新增 openjdk 27.0.1.1。按 brew list --formula --versions 前后差集，tomcat@10 与 openjdk 均已移除，openjdk@25 不变。持久升级 glib 2.90.3、xorgproto 2026.1、libx11 1.8.14、libxrender 0.9.13 和 harfbuzz 15.2.0，原 keg 保留。预演还列出 pcre2 和 jpeg-turbo，实际未变。卸载保留的 /opt/homebrew/etc/tomcat@10 目录和 10 个普通文件均为安装时创建，逐一核对无链接、创建时间及 bottle 内原始字节后仅移除这些文件和空目录。其他 Tomcat 目录未改。
- `python3 scripts/check-wire.py --write --self-test` 82 DTO/枚举、610 方法；`nsh check`、`python3 scripts/check-architecture.py --runtime` 和 `--self-test`、`cargo clippy --locked -p flyenv-tomcat --all-targets -- -D warnings` 通过。单测 7/7，包含手写 TLS 属性与子节点、重复渲染以及 appBase 中 ROOT、目录优先和大写 WAR。默认迁移检查首次因共享组合根摘要变化失败，独立审查按影响复核。首次目标自检报缺少 module.tomcat.json 验收索引。

## 12839597 后的文件发布和确认

- 原版写回 base，故在站点 bridge 集成测试加入 server.xml、mapped.xml、rewrite.config 的真实增删与原生 ROOT 无重复描述符断言。首次编译因发布方法可见性不足，改为 crate 内可见。单测 8/8，集成 1/1。
- 用户要求保存后走已有 hosts 预览确认。实窗测试增加检查合并页已选中，关闭而不写入系统 hosts。新增、切回 PHP、编辑、JSP、确认删除共五段通过。AppContext 测试改验 saveSite 返回原 bin 和 generation，保存后 PID 不变，另行调用 restartSaved 实际加载新 WAR。该调用仅证明后续动作，未冒充系统文件提交成功。协议自检仍为 610 方法。
- 独立后审发现目录替换、CRLF 和过早清理证书。发布增加原 base、父目录及文件身份核验、按既有换行计算待写结果、1 MiB 可重读上限。cargo test --locked -p flyenv-tomcat --lib 10/10，覆盖发布晚冲突、换同名目录或同文文件、CRLF 回退及过大结果。运行中删除自动站点后，证书保留到持有旧快照的最后一个 Launch 释放。tomcat_sites 增加删除后旧站点仍响应、停止后私钥消失，1/1，7.11 秒。严格 Clippy 通过。

## d349d48d 后的菜单和直接消费者

- 站点实窗改用菜单，增加置顶和[链接](tomcat/tomcat-site-links.png)，[访问日志](tomcat/tomcat-site-access.png)显示 drawer.test 的 GET /index.jsp 200。原版 Host/Link.vue 使用 projectPort，未设置时生成不可用的 undefined 链接。未替用户改成 HTTP 端口。Rust 集成新增按真实请求核对日志、删除站点后旧日志令牌失效、排序不动 PHP 行和重复 revision 拒绝，1/1。第一次编译发现跨子模块 registry 可见性，改为 crate 内部后 wire 82 DTO/枚举和 612 方法通过，NSH 检查、严格 Clippy、架构 runtime 和默认迁移检查通过。
- `cargo test --locked -p flyenv-application --test tomcat_mcp --no-run` 后以临时 HOME、CFFIXED_USER_HOME、PATH=/usr/bin:/bin、JAVA_HOME=JDK21、FLYENV_TEST_TOMCAT=Apache 解压目录运行生成的测试程序 --ignored。真实回环 HTTP MCP，get_service_exec_info、list_config_files 与 list_log_files 定位同一 bin、7 个配置及 catalina.out，未创建 base。configRead 后 7 个文件均存在，关闭释放监听。1/1。
- `python3 tests/ui/verify-nginx-progress.py OUTPUT` 仅使用 Tomcat 共用的 StaticVersionsProbe 组件夹具。四帧为[无总量](tomcat/unknown.png)、[仅收到 1 KiB](tomcat/received.png)、[25%](tomcat/known.png)及[校验 100%](tomcat/complete.png)。`nsh test tests/ui/PackageCatalogUpgrade.test.tsx --target macos` 11/11。以上不替代真实网络或升级。启动组实窗第一次在异步弹窗打开前输入失败，增加等待。冷启动版和首选版本分离，改按 StartupTargets.ts 区分冷启动和切换，选用原版 ModuleInstalledItem._onStart 的换版语义。一次开发宿主启动前 SIGSEGV，诊断 122041.ips 主线程 strlen、dyld4 selector，未定位根因。后续分开记录两个版本的偏好、端口、JSP 与 PID。一次业务动作均通过但进度夹具创建临时 TSX 导致宿主重建，按冻结要求作废该次结果。

## 45e8aaa5 之后的日志、二维码和冷启动

- tomcat.consumers 的冷启动与原版选版时序不符。由组控调用服务行动作后运行 `JAVA_HOME=JDK21 python3 tests/ui/verify-tomcat-consumers.py --distributions TOMCAT9 TOMCAT10 --screenshots-dir OUTPUT`。普通 AppKit 同一窗口 10/10，[命名组](tomcat/tomcat-group.png)冷启动 9，侧栏 10，再从组切到 9，首选、JSP、监听、命令行均对应。三个 PID 63349、63508、63669，端口 58847、58849、58847，换版旧端口与最终端口均释放。
- tomcat.site 的 URL、日志目录和 siteQr 契约变化。按上文 verify-tomcat-sites.py 复跑 7/7，新增悬停[二维码](tomcat/tomcat-site-qr.png)及 PHP 表中不含完整网址。两组窗口拒绝重载，前、中、后开发宿主 SHA-256 均为 0c4a77d0c04e2fe2e21a0641939492c2eafc4d394de5104cf5c6d5b8c57e8f03。AppContext 真机 tomcat_sites 通过 1/1，11.34 秒，两个导出参数均返回 PNG 签名，旧修订拒绝，其他站点 ID 同名日志及非日期文件不影响 WAR 访问记录。原版抽屉无日期路径与现实现选取最新日期文件的差异尚未签收。
- L2 同步分支补测。nsh test tests/ui/TomcatHosts.test.tsx --target macos 1/1，模拟写入器分别取消、拒绝、警告时回调为零，仅确认成功为一。SystemHosts.test.tsx 2/2。未修改系统 hosts。wire --write --self-test 匹配 82 DTO/枚举、613 方法，架构 runtime、self-test、严格 Clippy 和 nsh check 通过。
- 后审发现重建受管访问日志节点可能丢失自定义属性。改为仅替换目录并扩充幂等单测，cargo test --locked -p flyenv-tomcat --lib 10/10。共享扩展改动触及六项无独立计划的旧工具，已撤销该改动，沿用 exportBase64File，默认迁移门禁恢复。保留 300 像素导出但建议名为 base64.bin，未验实际面板保存。第 11 轮宿主证据不覆盖上述后两处修订。
- 第 12 轮因受管目录写入和导出接口变化，重跑 nsh check、严格 Clippy 通过。AppContext tomcat_sites 在 10.1.63 复跑 1/1，7.82 秒。新增解码 PNG 核对 IHDR 两维分别为 240 和 300，原站点的重复同步、访问日志和旧站点隔离通过。面板建议名及实际文件保存仍待验证。

## 双向实测索引

每行仅断言列出的观测。修订指该实现的本地提交，复测条件及命令见上文。未覆盖范围见清单 open，各项仍待完整后审。

PARITY module.tomcat tomcat.installed-foreground-jvm tomcat.installed-foreground-jvm.forward 0962e780b1e519e984be14c73f32d5c0c7c69018 foreground 两发行真 JVM 9488、9886 在 55249、55250 运行独立 JSP
PARITY module.tomcat tomcat.installed-foreground-jvm tomcat.installed-foreground-jvm.reverse 0962e780b1e519e984be14c73f32d5c0c7c69018 错误 Server 类导致晚失败后旧 JSP 恢复，候选端口被占用时旧 PID 保持
PARITY module.tomcat tomcat.navigation tomcat.navigation.forward 0962e780b1e519e984be14c73f32d5c0c7c69018 英文浅色 1200 窗从侧栏进入 Tomcat，服务、版本、两配置及日志五标签与原版顺序一致
PARITY module.tomcat tomcat.navigation tomcat.navigation.reverse 0962e780b1e519e984be14c73f32d5c0c7c69018 无手动选版时 10.1.63 行已选中且目录选择按钮可用
PARITY module.tomcat tomcat.discovery tomcat.discovery.forward 0962e780b1e519e984be14c73f32d5c0c7c69018 同一临时 PATH 的 9.0.120、10.1.63 分别发现并可选择
PARITY module.tomcat tomcat.discovery tomcat.discovery.reverse 0962e780b1e519e984be14c73f32d5c0c7c69018 两行以各自 catalina.sh 为键，重开后两份 JSP 分别返回所选精确版本
PARITY module.tomcat tomcat.static tomcat.static.forward 7cc514a34e2eeae84f9afb1a098852a528800730 空根获取静态目录，下载 10.1.63，跨页返回后 catalina.sh version 成功
PARITY module.tomcat tomcat.static tomcat.static.reverse 7cc514a34e2eeae84f9afb1a098852a528800730 取消删除仍在，错误短语不能提交，确认卸载后 server.xml 原文保留
PARITY module.tomcat tomcat.brew tomcat.brew.forward 12839597a6b20116287a4f87ecc5ba6231e7ee63 Homebrew 真实安装 tomcat@10，libexec/bin/catalina.sh 返回 Apache Tomcat/10.1.63
PARITY module.tomcat tomcat.brew tomcat.brew.reverse 12839597a6b20116287a4f87ecc5ba6231e7ee63 取消卸载后文件存在，确认卸载后文件消失且列表恢复 Install，未展示 MacPorts
PARITY module.tomcat tomcat.base tomcat.base.forward 0962e780b1e519e984be14c73f32d5c0c7c69018 原生选目录后按 bin 持久化，重开读回并用该目录提供 Selected base
PARITY module.tomcat tomcat.base tomcat.base.reverse 0962e780b1e519e984be14c73f32d5c0c7c69018 两次取消没有写入，原目录被同名目录替换时拒绝写入替换目录
PARITY module.tomcat tomcat.config tomcat.config.forward 0962e780b1e519e984be14c73f32d5c0c7c69018 实窗保存 server.xml 并查看 web.xml，server.xml.default 从缺失到存在按选中目录返回原文
PARITY module.tomcat tomcat.config tomcat.config.reverse 0962e780b1e519e984be14c73f32d5c0c7c69018 切换外部目录后旧 revision 不能写入新目录
PARITY module.tomcat tomcat.catalina-log tomcat.catalina-log.forward a7f64681f323f25063c3d8b71fc90122607460e1 两版 JSP 后直接打开 Catalina 日志，看到 org.apache.catalina
PARITY module.tomcat tomcat.catalina-log tomcat.catalina-log.reverse a7f64681f323f25063c3d8b71fc90122607460e1 无访问日志分段和访问编辑器，磁盘上的访问日志仍记录 GET
PARITY module.tomcat tomcat.site tomcat.site.forward 043082b443b4ebbdd58c55cfd2ef6242616393f6 同一 HTTPS 端口按 SNI 验证两域各自证书，WAR、Context 及 Rewrite 返回 External
PARITY module.tomcat tomcat.site tomcat.site.reverse 043082b443b4ebbdd58c55cfd2ef6242616393f6 手写 mapped.xml 冲突保留旧服务及记录，其他 ID 和畸形日期日志没有替代本次 WAR 请求
PARITY module.tomcat tomcat.consumers tomcat.consumers.forward 45e8aaa58f57d3ab2e77de15ff4bb633619c808a HTTP MCP 按 bin 枚举七份配置和 catalina.out，configRead 后七文件均存在
PARITY module.tomcat tomcat.consumers tomcat.consumers.reverse 45e8aaa58f57d3ab2e77de15ff4bb633619c808a 单独列举没有初始化 base，关闭后监听地址可以重新绑定

## 7d2e3507 后的缓存、发现和文件 · 2026-12-24

同一 macOS arm64，归档和 JDK21 同上。独立根，不再申请或执行 Homebrew 安卸。

- 原版旧缓存名称未被识别，完好归档也走了 14,815,539 字节网络。仅正常桌面 profile 从 server/cache/static-tomcat-10.1.63.tar.gz 复制，按 transfer 暂存、目录和源身份复查，不覆盖并发目标。独立后审指出临时目录替换后按路径清理风险，改用已有暂存内的 NamedTempFile 后补测，公共暂存若被并发替换时的按路径清理仍不在证明范围。
- `FLYENV_TOMCAT_ARCHIVE=TOMCAT10_ARCHIVE cargo test --locked -p flyenv-tomcat --test legacy_cache -- --ignored --exact cache_copy_and_retry --nocapture` 退出 0。隔离 HOME、FLYENV_DATA_ROOT 及目录列表夹具。完好缓存接收 0 字节，损坏缓存重新接收 14,815,539 字节，原文件不变。符号链接未用作旧缓存，收到真实 131,072 字节时拒绝重复安装并取消，私有归档未发布、安装目录为空。放入已校验归档后重试接收 0 字节并安装。未测复制中途取消。
- 以上方 foreground 命令增加 `--exact discovery_rechecks_changed_jar_and_deduplicates_path`，退出 0。子进程 PATH 首位软链与自定义目录重复仍仅一行，显示 tc9 别名，10 排在 9 前。两发行加副本首次探测 591.83 ms，再次 65.20 ms。损坏副本 JAR 后两行有效、一个 version 错误，134.31 ms。换成 9 的 JAR 后识别新版本，152.20 ms。单次观测，不代表登录环境或性能承诺。
- 同一命令增加 `--exact selected_documents_reject_stale_edits_and_rotated_cursors`，退出 0。外改 web.xml 后拒绝陈旧保存，重读后保存，server.xml 版本未变。Catalina 缺失、长内容、追加、换文件、切版本、清空及越界软链均核对实际文件。旧游标和另一版本不能清空当前文件。

## 站点、面板与行操作 · 2026-12-24

Tomcat 站点变更 c806f7bb，表格与配置 6e92ee02。开发宿主 App.tsx，NSH 拒绝热重载，以下正式窗口各用独立临时根及 JDK21。除单列的托盘用例外，最终窗口宿主 SHA-256 3aef5957cf7056bd9e2da2e58ec6d6903f8e51056ea73d942eacac8b634bbd0b。UI 脚本均传 `--screenshots-dir OUTPUT`。发行目录用上述 TOMCAT9 和 TOMCAT10。

- `JAVA_HOME=JDK21 FLYENV_TEST_TOMCAT=TOMCAT10 cargo test --locked -p flyenv-application --test tomcat_sites -- --ignored --nocapture` 退出 0。用户选择读取[最新实际站点日志](../../approvals/module.tomcat-site-log.json)。固定站点 ID，排除同名异站和不成立的 9999-02-29，新轮转使旧游标清空失败，新游标只清当前文件。默认命名外，手写 Valve 的自定义前后缀和日期格式尚未覆盖。站点读取和写回的同一份快照增加 otherNames，完整编辑表单不扩大重名限制。
- `python3 -B tests/ui/verify-tomcat-sites.py --distribution TOMCAT10 --quick` 通过。先进入站点模块创建归属再放入 PHP 行，避免测试夹具触发已有目录保护。补上备注定位标识后双击原生行，将域名改成 PHP 已占用的 other.test，回退到原网址，文件内容、mtime 不变，不触发 hosts 预览。
- 同脚本 `--qr-panel` 通过。保留原生路径选择，取消两次，确认生成 drawer.test:61027.png。核对 300×300、Vision 解码网址、登记文件不变。原 Finder 驱动遍历多个重复的 AX 子树超时。独立临时文件确认 Finder 使用 AXTextField 的选中项 URL，改为只遍历同标题窗口的 AXChildren 并核对规范化完整路径，实测定位正确。系统 hosts 仅预览关闭。
- `python3 -B tests/ui/verify-tomcat-consumers.py --distributions TOMCAT9 TOMCAT10 --tray` 退出 0，宿主 cea01703d3466f4f2942047a43700cb9c54fc2895b0ac1c848a1d002a046be26。侧栏启 10、隐藏主窗后仍返回 Group 10，PID 2253 端口 60625。限定测试进程托盘停机，端口关闭。后续仅改保存面板注释、配置建议名和表格列，不改托盘和服务路由。
- 同脚本 `--failure` 通过。占用 61166 出现一次[顶部报错](tomcat/tomcat-occupied.png)，手动关闭后未重弹。重试真实 JVM 11448 返回 Group 10。确认监听 PID、测试发行和临时 profile 后发送 TERM，[页面显示退出 143](tomcat/tomcat-exit.png)，无消息副本。重试 JVM 11601 和同一 JSP，再从行内停机，端口释放。意外退出目前在表下显示，通知语义未签收。

## 配置、日志与布局 · 2026-12-24

`python3 -B tests/ui/verify-tomcat-documents.py --distributions TOMCAT9 TOMCAT10 --screenshots-dir OUTPUT` 按下列选项运行。

- `--panels` 实测缺省发行没有 .default，不应据此期待按钮启用。临时放置 server.xml.default，再各取消两次打开和保存，真实导入后另存草稿，[载入默认](tomcat/tomcat-en-default.png)再另存。原版 Tomcat/Config.vue 的 file-ext 为 conf，Conf/setup.ts 建议 apache-custom.conf。修复按 XML 文件名推导建议名的差异后，两份输出逐字节相符，原输入、server.xml 的 mtime 和内容、web.xml 内容未改。未重复操作 web.xml 的系统面板。
- `--locale en` 通过。缺失时定位、刷新、清空禁用，创建后显示，改名重建后[只见新内容](tomcat/tomcat-en-rotated.png)。刷新后定位，Finder 实选 catalina.out，取消保留、确认清空，旧日志及访问文件未变。首版驱动把 Swift 的 /tmp 与 Python 的 /private/tmp 当成不同目录，改为比较规范化 URL。切换驱动期间一次旧 Python 进程导入失败的结果作废。
- `--locale zh-CN` 通过。用公共文件错误 notice 行与中文确认按钮重测。[读拒绝](tomcat/tomcat-zh-CN-denied.png)时一个顶部错误，无第二消息，禁用清空。关闭后两次轮询未重弹。恢复为只读时自动重读，确认清空报错、原文不变。恢复可写后追加中文，截断为[空文件](tomcat/tomcat-zh-CN-empty.png)仍可操作。原版 Log/setup.ts 的 readFileByRoot 在 Fn.ts:310 对 macOS 非 hosts 文件只做普通读取，未提权。Rust 继承明确显示错误和恢复重读，原版重试失败显示空值。保留清空确认与身份检查。[原有搜索刷新授权](../../reviews/file-tools-post.md)适用于共享日志工具组。
- `--frames` 及 `python3 tests/parity/verify-original-renderer.py --views tomcat --screenshots-dir OUTPUT` 退出 0。修复原版夹具误将 bin 目录当安装根，按 Version.ts 和 Fn.fetchPathByBin 去掉末尾 bin，环境匹配仍用 bin。修前 Rust 窄窗丢失备注、环境与别名，路径有裁切。仅 Tomcat 开启 keepColumns。新 [800](tomcat/tomcat-en-folded-800.png)、[1200](tomcat/tomcat-en-expanded-1200.png)、[1440](tomcat/tomcat-en-expanded-1440.png) 与原版同尺寸停止态五标签七列，两行顺序一致。英文及[中文深色](tomcat/tomcat-zh-CN-service-800.png)核对[滚动](tomcat/tomcat-en-scroll.png)时 Alias 移动超过 20 点，Service 和 Action 偏移小于 2 点。原版仅夹具侧栏，路径、阴影和目录编辑图标仍不同。
- `python3 scripts/check-wire.py --write --self-test` 匹配 82 个 DTO 或枚举、613 个模块方法。架构 self-test 与 runtime 通过，Tomcat Clippy 通过。nsh check 新增 TomcatPanel 声明，补方法注释后无该警告。宿主共享层仅新增声明和注册，[七项 L2 复核](tomcat-native-impact.md)保留既有实测，不作独立模块迁移。
- `python3 -B tests/ui/verify-tomcat-consumers.py --distributions TOMCAT9 TOMCAT10 --screenshots-dir OUTPUT --config` 退出 0。运行中不改内容点击保存，文件 mtime 未变，等待 1.6 秒后 PID 12899 端口 61264 仍返回 Group 10，默认文件不存在时恢复按钮禁用。首次保存后直接点 web.xml 未切页。增加布局观测，成功通知范围 x180–1020、y16–80 覆盖 web.xml 标签，关闭通知再切页成功。新 server.xml 已落盘，web.xml 未变，原端口关闭，PID 13008 端口 61272 返回相同 JSP，显式停止释放端口。未证明精确到毫秒的调度、连续编辑或重启失败次数。

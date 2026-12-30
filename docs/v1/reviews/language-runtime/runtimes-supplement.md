# RR6、SWC2 和 SWC3 独立补充前审

review_runtimes。固定原版 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，核对时原版工作树干净。起点 Rust a8715b64e8bbe9b2e6c9ee9defabbe160453200d，相关脏文件以首轮 dirty.json 和 base/ 核验。以下“起点”均指这一冻结状态。覆盖平台为 macOS。以现有 runtimes-pre.md 的三个行为和断言 ID 为索引，本补审不另登记重复 PARITY 行。仅查源码、历史、试例和工作区差异，没有运行构建、服务、应用、测试或访问网络。

## 结论

- **RR6 有条件 PASS**。只向原有需审批的 MCP 生命周期暴露 RoadRunner 独立运行者，窗口继续仅控制项目。不得以项目成功替代独立启动。落地前要隔离网页和 Rust 私有项目数据，保留跨版本并存、同版本重新启动、单实例精确退出及有界回收。未解决这些差异时继续 IN_PROGRESS。
- **SWC2 PASS**。只在原本有独立扫描授权的受管包恢复缺失的 php、php.ini、php-fpm.conf，包含命中缓存前的扫描。保留用户修改和可信归属。外部目录只探测，不改权限、写同级文件或联网。不能据元数据给 Swoole 增加服务进程。
- **SWC3 PASS，补一处安装链缺口**。保留仅缺失才取 Composer、CA，补核单一嵌套二进制提升在公共校验之前完成。不能为适配旧包放宽公共校验。安装 staging 和已发布受管包修复分开判断。
- 冲突遵循 AGENTS.md 原文“涉及既有安全保护、数据保护或强制平台约束的冲突，保留相关保护，明确记录差异及影响，单独处理。” 历史误操作、已有 Rust 保护和 reviewer 建议都不能单独授权新增产品行为。

## RR6 原版证据、边界和起点差异

1. src/main/core/mcpToolMetadata.ts:1–31,79,141 与 MCPServer.ts:350–434。RR 和 Swoole 在 lifecycle 元数据中。start_service、stop_service、restart_service 都标 risky。BaseManager.ts:160–170,680–691 先调 target.init 再调方法。RR 模块确实重写 _startServer。Swoole 无该重写，Base/index.ts:69–75 的默认实现只 resolve(true)，没有服务进程或 PID。不得由此推导 Swoole-FPM、项目组控或伪造启动成功。原版 UI 的 RoadRunner/Index.vue、aside.vue 仅三页和项目组控，独立服务归 MCP。
2. MCPTools.ts:19–30,505–625,628–704。开始和重启先经 runLifecycle 和 pickVersion。指定已启用版本或按已装顺序取首个启用项。空表、禁用或未匹配直接失败，不下载。RR 不在 SINGLE_INSTANCE_SERVICES 中，既不停止其它版本也不写 server.roadrunner.current。同一版本 start 仍走 Base.startService 的本版本预停。restart 持同一个请求许可、同一份选择、同一队列执行 stop 再 start，停止失败不得启动。stop 带版本只停止该版本。省略时 stopRegisteredInstances 覆盖所有本模块登记，并返回各自 stopped 和 failed，无登记才尝试首个安装的 stop。启动组和窗口中的项目不得混入独立服务批停。
3. src/fork/module/Base/index.ts:77–109,413–419,466–504。先检查可执行文件和版本，再按原逻辑对 BrewCellar 下匹配的公式尝试异步 unlink/link，失败非致命。正式 RR 来源仅 Static，仍允许自选目录。此特殊路径若与已有包管理器审批或所有权冲突，保持审批及权限，记录差异，不能给普通已装路径发无依据的 brew 请求。预停后检查应用 PID 目录可写，再初始化独立服务。通用 PID 为 BaseDir/pid/roadrunner.pid，模块 PID 为 BaseDir/roadrunner/roadrunner.pid。进程已成功后的 PID 文件写入失败记录错误或诊断，仍保留活进程登记和退出能力。共享 PID 仅为兼容记录，不能当作完整多实例表或进程身份证明。
4. src/fork/module/RoadRunner/index.ts:32–112,241–265。受管 BaseDir/roadrunner 下依次缺失才建 index.html、.rr.yaml、.rr.yaml.default。HTML 单行标题 RoadRunner is running，含尾换行。两个 YAML 各从 v3 模板生成，默认副本不复制用户修改的主文件。fileserver 127.0.0.1:8080，calculate_etag=true、weak=false、stream_request_body=true，serve 首项 prefix=/、root=.、compress=false、cache_duration=10、max_age=10、bytes_range=true。仅明确启动时写。查询未启动的配置和日志只有路径及 exists，不能诱发文件初始化。配置名 .rr.yaml 与 .rr.yaml.default。日志无版本则空，按 trim 后去空格的版本产生 roadrunner-<v>-start-out.log 和 roadrunner-<v>-start-error.log。
5. src/fork/util/ServiceStart.ts:73–87,464–577,614–640。argv 为 serve、-c、主配置绝对路径、-w、服务根目录，cwd 默认可执行文件父目录。环境从 EnvSync 同步，stdin 忽略，stdout 和 stderr 分文件追加，父句柄在成功或异常都释放。已有不可写 root 所有的普通日志在父目录可写时另存 .previous-<pid>-<时间>，其余不可写目标报错，未向 helper 发 chmod/chown。2,000 ms 内任何退出包括 0 都是失败，活过观察窗后用实际 PID 登记。无 HTTP、端口预检、配置解析或安装请求前置条件，真实 HTTP 仅用作验证。86ff55af 和 c1e56ebc 的修复要求错误码或信号与本次新增 stderr 各一次，历史行保留在文件且不出现在本次错误。scripts/service-start-diagnostics-test.ts:126–185 覆盖静默退出 7、当前错误、旧加新多字节、SIGTERM、ENOENT、写 PID。RR 未设 lowPortService。
6. Base/index.ts:455–463,508–562,585–665、ServiceProcess.ts:173–226,311–429,529–558、ServiceLifecycle.ts:57–109。原版候选来自登记、两个 PID 文件和进程名 rr，按版本路径筛选并处理后代。Unix 使用 SIGINT，默认等待 10,000 ms，复核进程退出后才清理对应 PID。失败保留登记供重试，不能杀外来同名实例，也不能遗失并发替换的新一代。退出先拒新并等待已受理请求，再结算全部已登记实例，某个失败不跳过其他项。历史 e4bd5551、7c6c8128、3642a239 保护终端和按命令快照核对退出，b4b403b8、d57ffddf 协调包变更与服务准入。保留 Rust 已有更强的所有者、进程组、代次和退出保护，禁止复刻名称模糊搜索、按数字 PID 接管以及删除陌生目录的副作用。
7. 数据边界必须单列。原版 src/render/components/LanguageProjects/Project.ts:234–245 把项目存 localForage，程序在 AppDir。Rust 起点 crates/modules/interpreters/src/lib.rs:284–301 与 crates/core/src/language_projects/mod.rs:74–78,458–468 让项目、含 envVar 的 projects.json、packages、probe-home 和版本偏好与 managed_files 共用同一个模块根。直接在该根套用 root=. 并用它作 -w，会把新增私有数据纳入默认发布目录。建议由 RR 专属受管子目录承载公开首页及默认 -w，保持现存配置和日志路径可发现。若改为独立服务根，须同步 managed_files、旧用户配置/默认副本和日志读取，不静默换掉已有用户文件。用真实 RR 检查 root=. 的解析位置及默认 HTTP 可见范围。仅调整 argv 未经实测不能证明隔离。不得把未改动用户配置视为授权发布 Rust 新增私有数据。
8. 起点 crates/modules/mcp/src/catalog.json:191–192,853–854 及 rpc.rs:32–36 保留工具审批。crates/application/src/composition/mcp/services/lifecycle.rs:6–20,59–152,166–250 的 single 集合正确，stop、stop_all、序列和准入可复用。但 217–226 对已运行的同 bin 直接成功，须仅给 RR 按原版执行重新启动。不同 bin 不自动停旧，不为第二个版本改端口。默认同端口竞争由实际 RR 返回。service_status、list_services、list_config_files、list_log_files、get_service_exec_info 还涉及 services.rs:226–326、context.rs:127–137,177–187。核实独立状态、默认运行版本和文件映射，绝不能把项目进程算入独立运行者。
9. 起点 module.service() 默认 None。crates/application/src/registry.rs:143–153 强制 service 能力和 provider 一致。直接开 service() 还会在 routes.rs:102–145 暴露 start、restart、startVersion、restartSaved 等普通桥路由，必须避免绕开原 MCP 审批和旧客户端约束。等价技术选择是由模块提供仅供 MCP 生命周期及状态查询的运行者，其他消费者继续默认旧实现。无论如何需让 registry.rs:346–390 的包管理归属查询、MCP 状态和退出都能看见独立进程。不可改变项目语义、Swoole 或其它解释器。
10. 生命周期建议。crates/modules/interpreters/src/toolchain.rs:46–66,93–116 有 archive.lease 及受管删除约束，lib.rs:376–408 有 known 和指纹重验。每个独立运行者按 bin 及 generation 持有实际子进程和租约，启动前取租约后再重验，待确证退出和完成清理后释放。自选目录已验证的程序也可运行，禁止把受管安装收据作为所有自选程序的新条件。crates/core/src/service.rs:22–61,141–161 支持受管子进程和中断，files.rs:26–45,509–544 及 service_output.rs:33–71 保护普通私有文件、链接和句柄身份。lib.rs:593–599 原有 projects.shutdown 和 archive.shutdown 之外需独立收口，即使一项失败其它仍应执行。停止或注销 MCP 会话与整个应用退出需区分，原始进程登记由应用持有，MCPServer.ts:931–938 只关闭 HTTP 和 transports，不触发已登记的 RR 服务停止。

## SWC2 和 SWC3 原版证据、边界和起点差异

1. src/fork/module/SwooleCli/index.ts:35–121,215–270,273–308。原版仅为 AppDir/swoole-cli 下存在的 bin 初始化。安装完成和每次 allInstalledVersions 都调用 initRuntimeFiles，后者在 this.binVersion 的成功缓存查询之前。macOS 以版本目录为运行目录，先复制 swoole-cli 为 php 并设 0755。仅安装时顺序按缺失取 https://getcomposer.org/download/latest-stable/composer.phar 保存 composer 和 https://curl.se/ca/cacert.pem 保存 cacert.pem，失败逐项非致命。Unix 原版对存在的 composer 设 0755，最后写 php.ini 与 php-fpm.conf。原版扫描同样重写 php 和配置并校正 composer 权限。保留现存受管文件与编辑的保护，扫描仅补三项缺失，不覆盖或 chmod 现有用户文件，既不下载也不迁入外部目录。该差异不能标成 SAME。
2. 原版模板的值与起点 crates/modules/interpreters/src/swoole.ini、swoole-fpm.conf 相符。curl.cainfo 和 openssl.cafile 引用最终版本目录的 cacert.pem，不指临时目录，即使证书缺失也只写应有路径。FPM 的 9001、run/php-fpm.pid、log/php-fpm.log 仅为配置内容，不能据此启动、开端口、撰写 PID 或预建日志。5df76d07 只给 Windows 改成 bin 同级和优先查 bin，b437993d 在探测前保留初始化，不能因缓存命中跳过补缺。eee73d52 为两模块初始实现，963af8ee 改公共目录，c9264299 涉及配置和日志映射。
3. 冻结起点 crates/modules/interpreters/src/discovery.rs:199–222,250–298 过滤归属后直接进入 swoole_probe::probe。应在受管候选取租约并核验实际安装身份后，进入 probe 前补缺。仅凭 source、路径字符串或某目录同名不能写。toolchain.rs:46–61 和 crates/core/src/download/managed_zip.rs:163–220 的 owned_bin 要求 packages/swoole-cli-<v>/swoole-cli、合法版本、规范目录、私有 .flyenv-install.json、来源、目录设备 inode、exe 指纹和可执行位相符。自选目录、导入旧版、目录软链接、回执不匹配、目录替换和已删除目录无权写。避免持有锁期间反向等待卸载。保持扫描期限和取消检查，发布前复核身份，不以已过时的路径跟随链接写外部。
4. 推荐仅在当前可信版本目录内临时写完整内容，再不覆盖发布。若已有普通文件，包括空文件、用户更改或非默认内容，保留内容、mtime、模式及身份。链接、目录、特殊文件、多链接和被替换目标不能当作缺失。php 为二进制副本，不生成软链接或硬链接；0755 仅给新创建的 php。资源补写部分失败时不得用失败写入覆盖已成功的独立项，也不能用缓存伪装完整修复。错误交给已有扫描报告，不拖垮其它版本。原版 Promise.all 不隔离单项初始化异常，现有失败边界应保留。swoole_probe.rs:27–73 同时查 bin 和 ini 指纹，恢复 ini 后应重新核验，后续未变不反复改写。windows/swoole.rs:54–64,82–158 的测试仅作“补缺而不覆盖”的历史参考，不能将其目录前缀规则推广到 macOS。
5. SWC3 的安装与修复分离。冻结 swoole_release.rs:49–73,189–229 在受控私有 staging 生成运行文件，prepare 请求两个资源，失败经 managed_zip.rs:538–544 变为 warning。当前任务中已出现的 companion 缺失判断是新增改动，不计入干净起点。需验证已存在的打包 composer 通过私有校验后是否具备可执行位，原版只在 Unix 设置 0755，在私有安装树可按原版核对，不能借此改写已发布用户文件。保留重定向限制、16 MiB 上限、内容校验、私有临时文件和取消机制。
6. 新发现的真实安装链缺口。原版 :280–294 递归查找文件并复制到根。冻结 crates/shared/src/archive.rs:120–129 只解码到临时树。managed_zip.rs:489–493 在 P::verify 之前先查 root/P::EXECUTABLE。Swoole 的 root 原样返回 tree，promote_binary 却在 swoole_release.rs:189–192 的 verify 中，只有嵌套程序时进不了该方法。本次后续工作区的 extract_source 仍沿用同顺序。建议仅调 Swoole 专属 extract，解码后提升唯一候选，再经过公共私有检查和权限步骤。保留禁止路径逃逸、链接和多候选歧义。旧测试 nested_binary_must_be_unique 直接调用 helper，无法覆盖真实安装顺序。interrupted_download_only_reclaims_private_staging 和忽略执行的 official_install_and_uninstall 分别检查受管回收及 5.1.8 安装、编辑 ini 后扫描保留、确认卸载。本次只查阅。

## 待验断言

| 断言 | 应分开记录的用例和实际观察 |
| --- | --- |
| RR6-F | 经正式 MCP 工具批准，指定已安装版本及省略版本各启动一次。记录选中 bin、cwd、argv、2 秒存活、真实 PID、默认首页内容、两个 PID 文件或保护差异、两个配置及两个追加日志。分别核 list_services、service_status、get_service_exec_info、list_config_files、list_log_files 的运行者和版本。相同版本重复 start 与 restart 均换代。先启动 A，再给自有配置换端口启动 B，两者均在，按版本只停 A，省略版本停全部。登记中途应用退出、正常退出、意外退出和重试均检查回收。 |
| RR6-R | 取消审批、未装、已变更 bin、普通桥调用、配置或日志链接、非空已编辑文件和同目录未知数据逐项验证。冷查询不造服务文件。默认首页可见，但项目、环境哨兵、程序包、缓存均不可由默认 fileserver 读取。真实同端口冲突不抢占 A、不换端口、不写 current。外来同名进程、运行中的 RR 项目、替换后 PID 和停止失败各不误杀、不丢登记。静默退出、多字节旧新 stderr、信号、文件写入失败和退出中启动逐一覆盖。注销 MCP 连接不自动杀应用持有的 RR。窗口无新控件，Swoole 无独立 FPM。 |
| SWC2-F | 真实安装后首次扫描，分别移走 php、php.ini、php-fpm.conf，再全缺，在已命中版本缓存及冷扫描分别恢复。确认二进制内容一致而文件身份独立、0755、模板最终路径和二次扫描不改字节。组合多版本，一项失败不阻断其它独立项。 |
| SWC2-R | 现有用户 ini、FPM 文件与 php 保留，目录、链接、多链接、旧导入、外部同名、回执被替换和扫描中撤销/卸载都不越界写。外部可正常探测。扫描时 Composer 和 CA 故意缺失仍零请求，不设用户文件权限，也不创建日志、PID 或运行 FPM。 |
| SWC3-F | 全流程真实安装器分别喂平铺包、唯一嵌套包，检查根程序、三个运行文件、0755、回执、缓存与重开。依次验证两个资源均缺、各缺一项、先失败后成功，逐个观察请求次序和目标。 |
| SWC3-R | 完整配套包无额外外网。两个嵌套候选、无目标、链接、取消、损坏缓存、失败资源各自保留对应边界。重复扫描不会代替安装下载。已有编辑文件不被覆盖，运行中版本不可因卸载请求被移除。 |

## 起点核验和移交

以下路径均对照首轮起点或冻结脏内容。新引用的相关脏文件应合并进对应原有计划，保留原 SHA 和既有 dirty 项，不能另建同 ID 的计划行。补审具体归属为 RR6 的服务及 MCP 接入、SWC2 和 SWC3 的安装文件与共享所有权。RR6 的主 source 仍为 src/fork/module/RoadRunner/index.ts，建议在行为 source 补入 MCPServer.ts、MCPTools.ts、Base/index.ts、ServiceStart.ts 和 ServiceProcess.ts 的上述完整原版路径。三个行为仍按各自独立证据核验。Rust 历史 c8bc6d9c、597039af、dfab5801 和 3cca3746 等历史分别引入专属安装、项目、MCP 和静态安装变更，历史通过项未升级为本次实测。

已核对起点未改的相关路径

- crates/modules/interpreters/src/swoole_release.rs
- crates/modules/interpreters/src/roadrunner_release.rs
- crates/modules/interpreters/src/discovery.rs
- crates/modules/interpreters/src/toolchain.rs
- crates/core/src/download/managed_zip.rs
- crates/application/src/composition/mcp/services/lifecycle.rs
- crates/application/src/composition/mcp/services.rs
- crates/application/src/composition/mcp/context.rs
- crates/modules/mcp/src/rpc.rs
- crates/modules/mcp/src/catalog.json

已核对起点脏内容的相关路径

~~~json
{
  "crates/modules/interpreters/src/lib.rs": "6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818",
  "crates/modules/interpreters/src/swoole_probe.rs": "a0d9450cdb84a6f1a656ea881bec86923680dd791314221358493a85cb5c999f",
  "crates/modules/interpreters/src/windows/swoole.rs": "f89925a50a87653ef0b36bdb05fbff1fe1d014bb5af78d205e2fcfe24b4fad45",
  "crates/core/src/service.rs": "c289588c79fabcdff00738ef5e7774b6ecb59c5dc2e7747c7b28861c185ced4e",
  "crates/core/src/service_output.rs": "4b715593b90a35366967838d33b186f794163c7f8c4a91bdfd7d673d8f71c7d9",
  "crates/core/src/files.rs": "a3476c04e1a509c20ee96275c1f5f25751a6b09956a4d774c38ca47099b0290d",
  "crates/application/src/routes.rs": "230bc7f77406382804262667ba384648bafb84933402994f9dd9e2466c1bce44",
  "crates/application/src/registry.rs": "2680a5bd0e12a70a577b30eca77adf8f8f21d7a37dfc101eb230d824cb575bcb",
  "crates/module-api/src/module.rs": "3a023fa830bc174dcce1865cedb3caa5b8bc30c2987c1f70aa13de32a2afa7c5",
  "crates/shared/src/managed.rs": "fbbf29a4dc618a18c0cd1e4a4134981bf3380d57134ece9b953af098aa47ebb1",
  "src/modules/RoadRunner/Module.tsx": "4009719bfce2e05b7a84f8d65d86aee61731c26673a35fc69a12c95fad36cc61",
  "crates/platform/src/process.rs": "ed181ff3875607f4bd6cf1f1e3d1f08be9754c8b48c6dfee732ed11d2df745fb",
  "crates/platform/src/version_cache.rs": "79a1b406bbd95c58df327fc98d92a8c4374d2ab50d74c00bd103c03cb9e1f7a1",
  "crates/platform/src/discovery.rs": "a7910868a4c9294e786aefdde34d089954342b680af1bee24e302bac3e8bdc45",
  "crates/platform/src/command.rs": "6ff8a69a094e0c99f3003625d6160eb90731a1a01bd230782b4bc18ec75a6a93",
  "src/modules/SwooleCli/Module.tsx": "3d6360e1921d2c2daf5cabb4d9a4e9d9a0ca0f69975fd5aa4d9d4d085239a21c",
  "crates/core/src/language_projects/mod.rs": "fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243"
}
~~~

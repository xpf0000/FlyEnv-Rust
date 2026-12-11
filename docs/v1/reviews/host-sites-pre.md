# Host 站点增改删与 Nginx HTTP、HTTPS 前审

独立审查者 visual。原版固定 c39c72d，实测平台 macOS arm64。首段可进入实现。范围为普通站点、私有站点清单、实际纳入 Nginx 主配置的虚拟主机、用户自选证书、正常窗口增改删和真实 HTTP/TLS 回应。PHP 路由须与已登记、实际运行的 FPM socket 绑定。[PHP-FPM 前审](php-fpm-pre.md)

## 原版顺序与身份

| 消费入口 | 直接证据与首段约束 |
| --- | --- |
| 新增、编辑、移除 | `src/render/components/Host/{Index,Edit,ListTable}.vue`。默认 80/443，关闭 SSL；站点有稳定 ID。表单支持根目录、按行别名、主端口/高级端口、手选 cert/key、动态 PHP 或静态。输入 localhost:端口会同步主 HTTP 与未被单独编辑的服务器端口，保存时取规范化 hostname。新增静态站点先提示未选择 PHP。删除有可取消确认。原版手动新建初值为毫秒时间戳，批量 park 使用字符串 ID；持久化和迁移须保留两种身份。 |
| 私有清单与顺序 | `src/render/util/Host.ts` 先确认数据目录，worker `src/fork/module/Host/index.ts::handleHost` 读取 host.json → 新增时核验授权 → 对新增/编辑做重复检查。新增依次处理 rewrite、自动证书、Caddy、FrankenPHP、Nginx、Apache、目录权限、可选 park，插在置顶项之后，再写清单。编辑以 old.id 找行，普通路径增量改配置；缺 Nginx/Apache/FrankenPHP 文件或 SSL 开关变化会删除旧产物后重建。移除先清理各生成文件和 CA/id，再从清单删该 ID。原版只在新增且已有三站时要求授权。私有新版清单若无许可证接入，应保留显式的产品边界。 |
| 提交以后 | 回调先触发 `reloadWebServer`，再替换列表数据、更新筛选结果、异步写 hosts、通知成功。已运行且未执行动作的 Apache、Nginx、Caddy、Tomcat 会分别尝试重启。只有新增后全表恰一站、没有已触发的重启时，才按 Caddy→Nginx→Apache 选择已安装的服务启动，另按站点 phpVersion 触发 PHP。原版这些异步错误不撤回已保存数据。新版应区分清单写入、Nginx 应用、HTTP 探测的实际结果，保留失败诊断和重试。暂停、重启、切换同类服务或离开页面时须按原运行代次重新核对。 |
| Nginx 主配置 | Unix `src/main/utils/ServerPath.ts` → `NginxConf.ts::SetupNginxConfig` 仅当 common/conf/nginx.conf 缺失时解包 nginx-common.zip，替换 #PREFIX# 和 #VHostPath#，并写同内容 .default。macOS 包内 `common/conf/nginx.conf:67` 在 http 内 include #VHostPath#/*.conf。现有自定义主配置不经这个初始化分支。Rust 旧出厂 `crates/modules/nginx/src/nginx.conf` 只含 18088 回环示例，新根在受管目录初始化时发布。旧根只在校验确切旧出厂字节和文档修订后迁移。自定义主配置、已主动删除、无受管 include、include 重复/注释、手工写坏均须分别验。读回站点元数据不能证明 Nginx 加载了虚拟主机。 |
| 配置与历史 | 修复 #700 的 26f18f30 同时改 UI、Host、SSL、多个 Web 服务与日志。vhost/nginx/&lt;id&gt;.conf、vhost/rewrite/&lt;id&gt;.conf、vhost/logs/&lt;id&gt;{,.error}.log 以及默认 CA/&lt;id&gt; 均用 ID。普通编辑保留自定义 vhost 内容，按别名、根、证书、端口、PHP 与 rewrite 的变化更新；SSL 模板同时提供 HTTP 和 HTTPS，启用 SSL 不能让 HTTP 消失。模板支持用户 VhostTemplate 覆盖。原版静态站点移除默认 PHP include；启用 PHP 选用 enable-php-&lt;num&gt;.conf。 |

## 判重、文件争用与模块边界

- 只有另一 ID 的普通/PHP 站点名称相同，且该服务器的一对 HTTP 端口相等，或双方都启用 SSL 且有同一服务器的 HTTPS 端口相等，才触发原版重复检查。各服务器分别比较，旧 FrankenPHP 端口回退 Caddy。不同域名可共用监听端口，同名不同端口可共存。别名未纳入该检查；用 HTTP 别名冲突或同一地址兼作明文和 TLS 的例子验证实际路由。外部进程持有端口是另一种失败，本次实测 nginx -t 成功、真正 bind 失败，外部监听继续存活。
- `HostFile.ts` 能读旧明文数组、原版 RSA 编码清单，写入时补缺省 type 为 php，坏内容保存在 host.back.json 并抛错。原版 `migrateVhostToId` 重建后会移除未知 conf/log 并写 .id-migrated；`delVhost` 也会额外删旧域名路径。用私有夹具实证某站旧名字等于另站 ID 时，原清理能删掉另一站的 conf。新版只清理能证明属于目标 ID 的受管文件，保留重名冲突、共享 docroot、自定义配置、用户证书和外部 symlink 目标。原版 `setDirRole` 递归 chmod 所选项目父目录，普通站点首段应只读项目和手选证书。迁移旧格式应使用明确指定的数据副本，并验证中断重入；全新清单具备 CRUD 不等于完成迁移。
- Rust Host owner 以站点 ID、预期修订和已验证的草稿提交；两份独立窗口/进程只能有一个旧修订获准。写入先检查 ID/路径、域名/别名与端口、TLS 对、目标归属和持久化条件。路径含空格为正常输入；无效换行、引号、Nginx 指令字符或不可访问证书须返回明确错误。由 owner 决定产物路径、旧文件回收和回滚，不接受客户端传入任意删除目标。发布清单、站点配置与 rewrite 的中断需要可恢复，一次操作部分成功、后续 reload 失败应能安全重试。
- Nginx owner 持有 bin/配置和本次受管 master 的代次，PHP owner 提供已扫描及运行的 FPM 实例 socket 与身份。Host 只请求这些能力，不按版本字符串猜 socket、不接受任意 PID。确认前重查文件归属，真实静态请求、TLS 主机名和动态 fpm-fcgi 返回分别验收。历史 072bd1b2、6d56c61a 与 96a8f0bf 分别涉及启动同步、相同 hosts 跳写、helper 边界；系统 hosts 与 DNS、系统证书信任、其他服务器、park、反向代理、自定义模板、完整旧目录迁移另行验收。

## 可复跑的最小验收

[原版执行脚本](../../../tests/parity/verify-original-host-sites.mjs)直接加载固定原版 makeNginxConf、updateNginxConf、delVhost、HostFile 和判重/预览方法，并读取原 macOS 模板。临时根、两个真实文档目录、单次证书和无特权端口由测试创建，监听限定回环。判重路径给意外进入生成器安装了终止钩子，避免原版 chmod 递归；执行时无需启动桌面、helper 或系统服务。Go 用例只在内存里协调字符串。

```sh
original=../FlyEnv
"$original/node_modules/.bin/tsx" --tsconfig "$original/tsconfig.json" tests/parity/verify-original-host-sites.mjs "$original" /opt/homebrew/bin/nginx /opt/homebrew/bin/openssl
(cd "$original/src/helper-go" && go test -run '^TestManagedHosts' -count=1)
```

本次 Nginx 1.27.5、OpenSSL 4.1.0：两个同名端口分别返回 alpha、beta；同一站 HTTP 与受信任 TLS 均返回 alpha。更名并复用另站 docroot 后，新域名 HTTP、别名 TLS 返回 beta，自定义指令与独立 rewrite 保留。按 ID 删除后旧监听关闭，另站仍服务，项目目录和用户手选证书均存在。旧名争用用例复现另一 ID 文件被误删，原版重复名+端口请求在生成开始前被拒，纯回环别名的私有 hosts 预览为空。原版六个 Go hosts 单测在 Go 1.26.11 通过，覆盖换行、幂等、重复块和含糊标记。

产品后审须从正式 App.tsx 的新增、编辑、取消/确认删除、重开窗口分别取得清单、响应正文、证书名、受管 PID 和运行代次；补同域不同端口、不同域同端口、被占端口、TLS 损坏、并发同 revision、局部发布失败、编辑中变更选择。先让两个真实 FPM 响应不同身份，停止其中一个后，另一个及静态站仍能独立访问。[PHP-FPM 实机基线](php-fpm-pre.md)

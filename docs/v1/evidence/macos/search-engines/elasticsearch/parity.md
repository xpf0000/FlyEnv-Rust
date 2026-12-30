# Elasticsearch 正反向核对

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。新版起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d，受测内容包括启动时已有变更和本次工作区修改。

[运行步骤、边界和原始结果](checks.md) · [逐项范围](../../../../reviews/search-engines-pre.md)

## elasticsearch.installed-development-node

原版 六页按安装取三配置和单日志，启动传 ES_HOME、ES_PATH_CONF 和 PID 文件，Unix 存活五秒。

保护边界 原六页及五秒前台，发行目录使用所属 JDK 和配置。保留起点的私有 launcher.log 诊断。保留 JVM 归属、私有快照和目录身份检查，已登记的私有开发节点沿用原配置。缺少整个 config 目录时保留起点的显式确认入口，绝不自动创建匿名数据库。探测失败时保留旧备注和安装身份检查。未验证路径不写环境或别名，不允许停掉正常实例去启动失效项。10 秒实测可能早于 JVM 排空，沿用原有 60 秒期限。保留既有 A7.3 对运行进程的监管与按需扫描。原版显现会取安装列表，隐藏时尝试停止。新版显示偏好只改变入口，未以此停服或再次扫描。

PARITY module.elasticsearch elasticsearch.installed-development-node elasticsearch.installed-development-node.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗切换 9.6.0 与 8.19.27，分别读三份配置及单日志。HTTPS 节点通过发行启动器、同包 JVM 和独立 PID 启动，前台观察五秒，停机重开后仍可查两份索引。无版本行的提示、四项备注键、刷新、菜单和顺序实测通过。启动组可按路径保存和重开该行。停止使用 TERM，超时后仍可对原 PID 重试。在设置页开服务、隐藏单项、恢复和隐藏整类后核对 showItem、PID 和退出清理。

PARITY module.elasticsearch elasticsearch.installed-development-node elasticsearch.installed-development-node.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 正常发行目录无 MacPorts、Homebrew、默认恢复或开发模式开关。移走整个 config 后，先取消初始化并核对私有目录为空，再确认并检查生成的私有配置。发行配置路径、JAR、JDK 及 PID 都按当前安装验证，替换启动器、Java 或主 JAR 后扫描身份失效。已保存的路径匹配失败版本时，默认阻断后续成员，勾选继续后依次执行。未覆盖有效选择，环境请求均拒绝。重试后收回进程，保留所选安装。隐藏保持原进程和监测，恢复时沿用同一 PID。

## elasticsearch.static-release-archives

原版 仅 Static，冷查一次，提平官方包并按 bin 探测，缓存与安装状态分别更新。

保护边界 按原地址和层级发布，JDK 只还原包内合法许可文件链接。保留安全解包、归属复验、禁止删除非空索引及旧私有目录兼容。

PARITY module.elasticsearch elasticsearch.static-release-archives elasticsearch.static-release-archives.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 空缓存收到 10 个 mac.arm 版本，第二次读取未重写缓存。8.19.27 官方包安装后检出 bin/elasticsearch、同版 JAR 和签名仍有效的 jdk.app，回到 Static 可移除。

PARITY module.elasticsearch elasticsearch.static-release-archives elasticsearch.static-release-archives.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 仅 Static，越界、错层和冒名 JDK legal 链接不能解包。短语大小写错误不删，含索引的 data 目录受保护，空发行版删除后保留下载缓存。

## elasticsearch.protected-local-profile

原版 沿用发行配置、启动器与数据，按归属停 JVM，不重置身份或下载 JDK。

保护边界 保留发行配置与受保护数据，禁止普通保存降级安全或未确认接管外部数据。原有私有开发环境继续执行更严格的回环和进程确认。

PARITY module.elasticsearch elasticsearch.protected-local-profile elasticsearch.protected-local-profile.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 隔离文件域 8.19.27 的 60504/60505 和 9.6.0 的 60619/60620 同时覆盖 HTTPS 与 transport TLS。认证拒绝、带凭据建索引及原目录重开读取均成功。每次写完等 800 毫秒，到期时合并停止或等待新代启动成功后再次停止。更晚提交的保存按编辑器跟进。配置与日志的着色依据原版编辑器参数。

PARITY module.elasticsearch elasticsearch.protected-local-profile elasticsearch.protected-local-profile.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 点号及嵌套 YAML 禁止通过普通编辑关闭原有认证和 TLS。停止只回收本次进程组。旧私有节点控制流另测候选失败恢复，没有引入 JDK 下载或密钥重置。普通服务失败不自动重试，显式操作或换代不重放旧请求。仅 opensearch.yml 走 YAML，高亮使用可见文本标记。其他配置和全部日志使用 INI，文件内容未因显示而改写。

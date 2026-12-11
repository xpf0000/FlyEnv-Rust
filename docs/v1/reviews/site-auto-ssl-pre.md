# 站点自动证书的独立源码前审

固定原版 `c39c72d`。本次定位 Edit.vue、Host.ts、SSL.ts、Host/index.ts 和三平台 Helper；阅读固定源测试，没有调用安装、钥匙串、DNS、系统证书查询或信任写入。

- 编辑器默认关闭 HTTPS 与自动证书。开启 HTTPS 后显示自动模式；手动模式要求同时选证书与私钥，编辑器只检查有路径。写配置前 `updateAutoSSL` 比较包含主域、去重排序别名的集合。自动模式刚开启、域名集合发生变化、证书或私钥缺失／文件消失会触发重新签发。单纯改协议端口、目录、别名顺序不会刷新叶子。同一稳定 Site ID 归属同一证书目录，外部手动文件和相邻站点必须保留。
- `SSL.ts` 在应用 CA 目录使用一套 FlyEnv-Root-CA，站点用 CA/<id>/CA-<id>.crt 和 .key。两平台原版各用 RSA 2048、SHA256、3650 天，根含 CA:TRUE、签证书和 CRL 用途；叶子为 CA:FALSE，将主域／全部别名写为 DNS SAN，另加 IP SAN 127.0.0.1。Windows 使用应用私有 OpenSSL 和每次显式 cwd。批量建站共享首次根、序列号文件，#700 将所有签发串行且失败后队列仍可继续。固定代码先删旧站点证书目录再生成，期间工具失败会中断上一份证书；新版需在独立候选完全签好、验明链／域／公私钥匹配后再发布，保留旧在线监听。登记到磁盘无需读出密钥内容给桥或窗口。
- 原版判断复用主要靠文件是否存在，未验证根是否和磁盘私钥匹配、既有叶子期限／SAN 是否仍有效、同名受信根是否为本次根。Unix Helper 在有界 256 KiB 的普通文件中解析公开证书、要求 CA 与固定 CN，并把验证的公开字节保存至独立快照。查找同名证书时仍可能只比 CN。只返回本次可信公钥证书指纹和实际验证终态，避免把同名陈旧根、丢失的配对秘钥或已存在 .crt 误作成功。
- Unix Helper 闭合路由只接受安装数据根 server/CA 下固定名称，macOS System.keychain 使用固定 security，Linux 按平台受管 CA 目录调用对应系统更新程序；Windows 先查，再用 Helper 定位的系统 certutil 将固定公共根加入 Root。取消后磁盘已有根，重试仍先查询。Windows 类型化 Helper 取消/失败向外传递，其他普通证书工具错误有返回 false 的路径，Host.ts 在 false 时会关闭 autoSSL；Unix 异常向调用方传播。私有签发成功、系统信任成功及浏览器的实际信任状态需要单独记录。现阶段无授权系统信任不能显示已受系统信任。
- 写站点、增量更新和批量均可进入；需覆盖相邻站点共享同根但叶子序列不同、并发第一签、改名后旧证书仍有效到新计划应用、完全未编辑的手工证书和权限拒绝。固定 Unix 测试 `TestUnixCARejectsArbitraryPathsAndNames`、`TestUnixCARejectsInvalidPublicFileBeforeImport` 验证在系统导入前拒绝；这两项不证明系统实际信任。本次未执行系统级路径。

固定入口为 `src/render/components/Host/Edit.vue`、`src/fork/Fn.ts::hostAlias`、`src/fork/module/Host/{Host,SSL,index}.ts`、`src/helper-go/{unix_ca,unix_ca_test,darwin_ca,linux_ca}.go` 及 `src/helper-go/module/host.go`。Windows 显式工作目录和并发修订见 SSL.ts #700 注释；`96a8f0bf` 收紧 macOS Helper 边界。

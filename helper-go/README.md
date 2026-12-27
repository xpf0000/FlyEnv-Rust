# FlyEnv 常驻帮助程序

本目录独立维护自 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `src/helper-go`。原有跨平台实现和许可证一并保留。当前站点扩展仅在 macOS 验收。安装资源在本仓库 `crates/platform/src/helper/`，安装入口为 `crates/platform/src/elevation.rs`。不需要检出相邻仓库。

在本目录使用 Go 1.24.5 或兼容版本和 macOS SDK。

```sh
CGO_ENABLED=1 go test ./...
CGO_ENABLED=1 go test -race . -run TestSite
go vet ./...
CGO_ENABLED=1 go build -mod=readonly -trimpath -o dist/flyenv-helper .
```

macOS 归档脚本默认从本目录构建本机架构，使用本地 ad hoc 签名验证归档。正式应用安装入口仅接受原团队 Developer ID 签名的 flyenv-helper。正式签名产物通过 `scripts/archive-macos.py --site-helper <path>` 指定。归档本身不会安装或重启系统服务。

## 从当前项目运行开发版

在 macOS 本机运行 `nsh run --target macos` 时，调试构建通过 [平台构建脚本](../crates/platform/build.rs) 将本目录的 Go 代码离线编译到 Cargo 的输出目录，生成本地签名，并将 SHA-256 编入 Rust 客户端。需要本机 Go、SDK 和已缓存的 Go 依赖。准备失败时见 Cargo 构建警告。整个构建过程不会安装系统服务。

需要核对特定开发产物时，仍可以在仓库根显式指定编译期摘要，使用固定的 dist 路径。

```sh
(cd helper-go && CGO_ENABLED=1 go build -mod=readonly -trimpath -o dist/flyenv-helper .)
codesign --force --sign - --identifier flyenv-helper helper-go/dist/flyenv-helper
export FLYENV_DEV_SITE_HELPER_SHA256="$(shasum -a 256 helper-go/dist/flyenv-helper | cut -d' ' -f1)"
nsh run --target macos
```

开发模式沿用原版 AppHelper 的显式开发授权路径。开发版本先把通过摘要验证的字节写入 /private/tmp 下的私有临时文件，避免管理员进程直接读取 macOS 受保护的桌面或文稿目录。安装前和管理员暂存后分别比对摘要，运行时的环境和桥参数均不能另选程序或摘要。第一次启用系统 hosts、保存系统文件或开启 DNS 时，如需安装，先确认替换原服务、绑定当前数据根，再请求系统授权。也可在 DNS 面板单独安装。健康的同根 v51 复用现有授权。切换根会改变服务绑定，避免对临时调试根执行长期安装。发布构建忽略开发摘要，校验应用、原团队、协议和 Helper 签名。

## 站点协议 v51

沿用 `com.flyenv.helper`、`/private/var/run/flyenv-helper/helper.sock` 和 `#X-HOSTS-BEGIN#`、`#X-HOSTS-END#`。使用已安装的 UID、数据根、请求鉴权及原受保护写入边界。站点客户端用健康响应的 `siteNetworkRevision = 2` 识别网络部分成功回执，用 `siteCARevision = 1` 识别新版站点根证书接口。早期 v51 可能只支持其中部分操作。Rust 公共客户端位于 `crates/platform/src/helper.rs`。

- `host.trustSiteAuthority` 只接受一项公开根证书 DER 的小写 SHA-256 指纹。Helper 在绑定数据根读取 `hosts/certificates/authority/FlyEnv-Root-CA.crt`，核对所有者、单文件、指纹、签名、有效期和 CA 约束后，将单张公开快照交给系统工具。旧版 `server/CA` 接口不变。
- macOS 站点页显式保存自动 SSL 时才检查是否需要信任。可按需安装缺失的默认目录服务或更新已绑定同一目录的服务。系统若要求交互，应用仅在已核验的后台无交互错误后为已入库的同一张根申请系统授权。保留用户和管理员已有的信任设置。真实根信任会影响系统对该根签发的证书的判断，实测须有单独授权。

- `host.siteNetwork` 接收完整的已登记域名集合与三个开关。inspect 仅读取。系统 hosts 忽略通配名。分域 DNS 为 .test 共享一条规则，其余主域和别名单独配置，通配名使用去掉星号的后缀。仅在 127.0.0.1 的 1053 端口处理 TCP 和 UDP。外来 resolver 保留并报告冲突。退出撤销本次托管资源，常驻服务保留。
- 响应的 `dnsApplied`、`hostsApplied` 独立报告应用结果。客户端保存成功的开关，部分失败会提示并允许重试。客户端持有本次自动托管块的 `hostsReceipt`，Helper 重启后可按回执核对内容再清理。外部改动不随退出覆盖。
- 应用和 Helper 同时重启、或更换绑定根后，若没有上次回执，只有完全相同的托管块可以自动接续。遇到旧块与登记不符，先打开 hosts 文件，核对合并预览，确认应用站点条目后再启用。取消会保留原文件。
- `host.commitSiteHosts` 在文件锁内检查预览摘要、设备、inode、有效期和结果摘要。Rust 消费一次性确认，变更成功后通过原 Helper 接口刷新 DNS。
- 真实系统测试见 `crates/application/tests/site_network.rs`。仅在单独批准的可丢弃注册根运行，测试会改动系统解析与 hosts，需要事先备份并在结束后恢复原有配置。

### 已有的 macOS test 规则

常规安装不授权覆盖其他 resolver，即使内容为回环地址。仅当管理员单独授权机器上指定的原规则，Helper 才会识别预置在 `/private/var/db/com.flyenv.helper.site-test` 的凭据。客户端无创建或修改凭据的接口。该目录由 root 持有，权限 0700，`consent` 为 0600 的单链接文件。记录绑定安装 UID、规范化数据根、resolver 目录和原文件的身份、创建时间与组。原文件须归 root 所有、模式为 0644、仅一条 nameserver 127.0.0.1 及换行。任何额外配置都不在授权范围内。

检查状态不会搬动文件。启用且登记包含 test 时，先验证所有规则并绑定 UDP 和 TCP。再用 macOS 原子交换将原件保存在上述目录的 `test` 中。停用、删除最后一个对应域名或正常退出时换回原件。进程重启可通过凭据和归属标记复核。若第三方替换了规则，先由管理员检查当前条目和备份，保留双方文件。不要直接删除备份目录。隔离回归见 `darwin_site_test_route_test.go`。

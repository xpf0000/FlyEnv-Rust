# FlyEnv 常驻帮助程序

本目录独立维护自 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `src/helper-go`。原有跨平台实现和许可证一并保留。Unix 安装资源在 `crates/platform/src/helper/`，Windows 安装与授权在 `crates/platform/src/windows_helper/`。不需要检出相邻仓库。

在本目录使用 Go 1.24.5 或兼容版本和 macOS SDK。

```sh
CGO_ENABLED=1 go test ./...
CGO_ENABLED=1 go test -race . -run TestSite
go vet ./...
/bin/sh build-darwin.sh "$(go env GOARCH)" dist/flyenv-helper
```

macOS 调试构建和本地归档共用 [构建脚本](build-darwin.sh)，沿用原版的 CGO、SDK 和 macOS 12.0 部署目标。Apple Silicon 使用 `arm64`，Intel 使用 `amd64`。最低部署目标仅指帮助程序。用 `xcrun vtool -show-build dist/flyenv-helper` 核对产物。

归档默认构建本机架构。也可从仓库根目录使用 `python3 scripts/archive-macos.py --site-helper <path>` 指定已签名的 flyenv-helper。脚本校验架构、程序标识和签名，保留源文件属性，在归档副本上清除隔离标记并设为 0755。外层应用仍为本地 ad hoc 签名。正式安装要求应用和帮助程序均由原团队使用 Developer ID 签名。归档不会安装或重启系统服务。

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

macOS 图形授权独立使用 [FlyEnv.app](../docs/v1/modules/helper-macos-prompt.md)。它和 `com.flyenv.helper` 各有自己的签名。调试构建在 Cargo 的输出目录生成提示小程序，生产包内的位置为 `Contents/Helpers/FlyEnv.app`。重签发行包时先签提示小程序和常驻程序，再签外层应用。保留提示标识 `com.flyenv.native.poc.helper-prompt` 和发布属性 `FlyEnvHelperAuthorization=production`。本地归档的 ad hoc 签名不满足正式安装条件。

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


## 原生协议和跨平台验证

macOS 延续 v51。Linux 和 Windows 原生构建使用 v52。旧方法仍保留原参数检查。新增参数只在 [机器契约](contract/helper-contract.json) 的对应平台生效。Linux 受管低端口前台进程以用户身份运行，常驻程序仅为这次启动授予端口绑定能力。站点 CA 使用固定文件及公开 DER 指纹。Windows 的系统 hosts 读写与普通权限操作共用文件身份和期望摘要。

Windows 的 `tools.readFileByRoot` 和 `tools.writeFileByRoot` 分别识别旧参数、固定系统 hosts 和 PHP 文件变体。PHP 只针对原账户默认数据根下的已识别安装。主配置可读写，.default 只读，日志只读或清空。写入用原文件身份与摘要校验。旧客户端、脚本和原生客户端受相同的消息长度约束。Windows 登录项、Shell 和系统信任使用各自固定的动作参数。

用 `GOWORK=off GOPROXY=off go test ./...` 检查当前平台。Linux 和 Windows 发布使用 CGO_ENABLED=0 和目标 GOOS、GOARCH。跨平台重建与实测记录见 [Linux 隔离测试](../docs/v1/evidence/linux/helper.md)、[Windows](../docs/v1/evidence/windows/helper.md) 和 [macOS](../docs/v1/evidence/macos/helper.md)。真实替换系统任务、写入 hosts 或信任根证书请先确认已获授权。

Windows 的原生选择动作只处理用户通过系统面板选择的文本导入和当前图片预览的下载。默认数据根、原账户、文件或目录身份及格式都要核对。PHP 文档还会传入点击的 CGI 相对路径。请求参数、回执及上限见 [协议说明](contract/README.md) 和 [Windows 复核记录](../docs/v1/evidence/windows/helper.md)。

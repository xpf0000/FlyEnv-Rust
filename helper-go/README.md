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

在仓库根执行以下命令即可准备本机调试构建。命令本身不安装系统服务。

```sh
(cd helper-go && CGO_ENABLED=1 go build -mod=readonly -trimpath -o dist/flyenv-helper .)
codesign --force --sign - --identifier flyenv-helper helper-go/dist/flyenv-helper
export FLYENV_DEV_SITE_HELPER_SHA256="$(shasum -a 256 helper-go/dist/flyenv-helper | cut -d' ' -f1)"
nsh run --target macos
```

开发模式沿用原版 AppHelper 的显式开发授权路径。仅调试构建在编译时读取上述摘要，只接受仓库内固定路径的本机程序。安装前和管理员暂存后分别比对摘要。用户在站点的域名解析面板确认安装并通过系统授权，才会替换原服务并绑定当前数据根。切换数据根会改变服务绑定，避免对临时调试根执行长期安装。发布构建忽略开发摘要，校验应用、原团队、协议和 Helper 签名。

## 站点协议 v51

沿用 `com.flyenv.helper`、`/private/var/run/flyenv-helper/helper.sock` 和 `#X-HOSTS-BEGIN#`、`#X-HOSTS-END#`。使用已安装的 UID、数据根、请求鉴权及原受保护写入边界。旧版 v50 缺少两个站点操作。Rust 公共客户端位于 `crates/platform/src/helper.rs`。

- `host.siteNetwork` 接收完整的已登记域名集合与三个开关。inspect 仅读取。系统 hosts 忽略通配名。分域 DNS 为 .test 共享一条规则，其余主域和别名单独配置，通配名使用去掉星号的后缀。仅在 127.0.0.1 的 1053 端口处理 TCP 和 UDP。外来 resolver 保留并报告冲突。退出撤销本次托管资源，常驻服务保留。
- `host.commitSiteHosts` 在文件锁内检查预览摘要、设备、inode、有效期和结果摘要。Rust 消费一次性确认，变更成功后通过原 Helper 接口刷新 DNS。
- 真实系统测试见 `crates/application/tests/site_network.rs`。仅在单独批准的可丢弃注册根运行，测试会改动系统解析与 hosts，需要事先备份并在结束后恢复原有配置。

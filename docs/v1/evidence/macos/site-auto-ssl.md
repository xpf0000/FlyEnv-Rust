# 站点自动签发证书

2026-12-11，macOS arm64。通过真实 AppContext 在 Nginx 1.27.5 和 1.28.0 分别完成同一工作流，两个实际进程均使用私有数据根与高端口。启用生成证书后，私钥权限为 0600。测试用应用生成的公开 CA 校验真实 HTTPS 和别名。

重复保存沿用原证书。变更别名重新签发叶证书，根 CA 字节和站点 ID 保持。将 CA 私钥路径临时换成外部夹具的链接后，保存拒绝并保留原修订，外部文件和原 HTTPS 响应均保持。恢复后退出回收端口，应用重开看到同一份登记和 CA 回执。旧站点的原 CA 文件在另一个测试目录模拟，域名没有变化时保留验证过的旧证书与私钥路径。

测试先于产品代码执行，并因缺少正式 CA 路由失败。实现后，两套 Nginx 的专项测试各通过 1/1。Hosts 的 TypeScript、Clippy 与 wire 39 类型、70 操作和漂移反例通过。

```sh
FLYENV_TEST_NGINX=NGINX cargo test --locked -p flyenv-application --test host_sites \
  generated_site_certificate -- --ignored
```

[固定原版独立前审](../../reviews/site-auto-ssl-pre.md)

## 普通 macOS 窗口

Nginx 1.27.5 和 Apache 2.4.66 通过正常窗口的站点表启动。添加时启用自动证书，窗口显示复制公开 CA 路径的入口，手工证书和私钥字段随模式隐藏。保存后 Nginx 与 Apache 两个真实 HTTPS 监听分别在 60400 和 60403，通过应用 CA 校验。编辑主域和别名后两处继续返回同一站点内容，稳定 ID、旧叶证书文件和兄弟站点保留。取消删除后 HTTPS 仍可访问，确认删除后撤去该站对应监听，退出关闭剩余隔离端口。

```sh
python3 tests/ui/verify-host-sites.py --generate-certificate \
  --nginx /opt/homebrew/bin/nginx --httpd /opt/homebrew/bin/httpd \
  --openssl /opt/homebrew/bin/openssl --screenshots-dir /tmp/flyenv-site-auto-ssl-reviewed
```

[签发表单](site-auto-ssl-add.png) · [别名编辑](site-auto-ssl-edit.png) · [运行站点](site-auto-ssl-running.png)

系统钥匙串授权、复制到系统剪贴板、旧 CA 的显式导入、其他平台与独立同态视觉后审待验。

macOS 本机信任状态查询已以正式 AppContext 与真实 Nginx 1.27.5 回归。独立新数据根显示未生成，签发后系统证书验证器返回未受信。将根证书换成指向外部文件的符号链接时请求拒绝，外部字节保留。测试只用公开 DER 快照执行 `security verify-cert`，未写入信任设置。[实现边界](../../modules/site-certificates.md)

合并后的正常窗口复跑同一命令。签发前点击「检查 macOS 信任」显示先保存站点，签发后显示 macOS 尚未信任此根证书。实际 Nginx HTTPS 63640 与 Apache HTTPS 63643 仍能用显式 CA 校验、执行别名切换并回收。窗口 9 段操作均通过。实际系统授权、已受信结果、正向默认浏览器校验仍待验。[信任检查窗口](site-auto-ssl-trust.png)

## 签名包的 Nginx 与 Caddy HTTPS

2026-12-12，macOS arm64 签名预检 `eae1a62`。在私有站点记录中设置回环高端口，打开真实 Site 编辑器，点击自动证书和「检查 macOS 信任」。首次保存前显示先保存站点。保存后确认生成根 CA 和站点叶证书，根私钥和叶私钥均为 `0600`。

Nginx 1.27.5 与 Caddy 2.8.4 分别在 59026、59028 返回实际 HTTPS 200。客户端用应用公开根证书校验域名与证书链，并逐字节比较两次握手返回的 DER 与站点登记的叶证书。无改动保存时两处继续使用同一叶证书。通过 LaunchServices 打开测试实例，用真实 AppKit 键盘向编辑器输入 `alias-certificate.test`。保存后站点 ID 和根证书保持，旧叶文件保留。两个 HTTPS 入口对原域名和新别名均返回新证书及实际正文。

系统部分通过原生界面执行只读信任查询，签发后和重开后均报告该根未受信。重开读回相同的证书登记。退出回收两个引擎的全部私有监听，脚本退出 0。[预检包身份与签名](release-preflight-eae1a62.md)

```sh
python3 tests/ui/verify-packaged-site-tls.py --app "$app" \
  --nginx /opt/homebrew/bin/nginx --caddy /opt/homebrew/bin/caddy
```

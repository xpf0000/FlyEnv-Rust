# 站点自动签发证书

2026-12-11，macOS arm64。通过真实 AppContext 在 Nginx 1.27.5 和 1.28.0 分别完成同一工作流，两个实际进程均使用私有数据根与高端口。启用生成证书后，私钥权限为 0600。测试用应用生成的公开 CA 校验真实 HTTPS 和别名。

重复保存沿用原证书。变更别名重新签发叶证书，根 CA 字节和站点 ID 保持。将 CA 私钥路径临时换成外部夹具的链接后，保存拒绝并保留原修订，外部文件和原 HTTPS 响应均保持。恢复后退出回收端口，应用重开看到同一份登记和 CA 回执。旧站点的原 CA 文件在另一个测试目录模拟，域名没有变化时保留验证过的旧证书与私钥路径。

测试先于产品代码执行，并因缺少正式 CA 路由失败。实现后，两套 Nginx 的专项测试各通过 1/1。Hosts 的 TypeScript、Clippy 与 wire 39 类型、70 操作和漂移反例通过。原生表单实拍、系统 Keychain、Windows/Linux 与旧 CA 的显式导入继续验收。

```sh
FLYENV_TEST_NGINX=NGINX cargo test --locked -p flyenv-application --test host_sites \
  generated_site_certificate -- --ignored
```

[固定原版独立前审](../../reviews/site-auto-ssl-pre.md)

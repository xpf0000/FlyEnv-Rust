# Caddy 与 FrankenPHP 的正式 Site HTTP

2026-12-11，macOS arm64。配置、运行目录、监听、证书样本和网站内容均来自临时目录。正常窗口只测试普通权限的回环 HTTP。原版与现有两套管道的对照见[固定源独立调查](../../reviews/caddy-franken-sites-pre.md)。

```sh
python3 tests/ui/verify-caddy-sites.py --caddy /opt/homebrew/bin/caddy \
  --frankenphp "$HOME/Library/PhpWebStudy/app/frankenphp/1.12.2/frankenphp" \
  --screenshots-dir OUTPUT
cargo test --locked -p flyenv-application --test host_sites caddy_and_frankenphp_serve -- --ignored
```

正式窗口六段全部通过。用户在 Site 的新增表单写入三个端口，磁盘中的 Caddy 59597 与 FrankenPHP 59598 与编辑结果一致。从正常侧栏分别选定并启动两种引擎。实际 Caddy HTTP 读取了私有静态页，直接请求 PHP 源文件返回 404；FrankenPHP 在另一端口实际执行并返回自己的 SAPI。返回 Site 时两个引擎都在运行。窗口退出后四个私有监听均关闭。首次宿主构建遇到空间不足；后续脚本已按控件出现后再核对运行状态完整复跑。系统浏览器没有被测试自动打开。

在 AppContext 中运行两对 Caddy 2.8.4/2.11.2、FrankenPHP 1.10.1/1.12.2 与 PHP-FPM 8.3.32/8.4.23，同端口两个域名各自响应。PHP-FPM 和嵌入 PHP 返回正确 SAPI；回环代理保留真实查询串。Caddy 上的新端口被测试监听占用时旧 PID 和响应保留，另一个引擎的 PID 也保持。稳定 ID 的真实访问日志可读，移除时只处理已被当前代释放的所属文件。换成软链会报告待重试，同时另一个引擎的删除和兄弟站点已正常完成。去除软链后实际重试通过，保留别名目标原文件。Wire 39 DTO/枚举、65 个模块方法及反例通过。

活动站点链接的逐站归属收据正在独立复查。新实现的 HTTPS、签发与信任、系统分配低端口、自定义旧模板以及其他平台继续验收。

[新增站点](caddy-frankenphp-site-edit.png) · [实际双引擎](caddy-frankenphp-site-running.png)

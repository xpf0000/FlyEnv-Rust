# macOS arm64 · Nginx 发行归档

对照原版 Base/index.ts 793–850。原版缓存解包异常会移除归档和安装目录，下载流错误同样清理，下载完成后解包失败仍留完整归档。沿用 Rust 起点的私有目录、不可覆盖发布和错误隔离保护。原版缓存解包完成后未重新以 bin 存在作为成功条件，当前受管安装保留既有发布保护，缺执行文件失败。静态页的取消按钮及其视觉差异在 static-ui 单列。

- [实际下载](switch-cache.md)使用 cargo test --locked -p flyenv-application --test workflow live_install -- --ignored --nocapture，截断缓存后重新取得 1825696 字节新包，链接拒绝。cargo test --locked -p flyenv-nginx cached_install 在错误回调中验证归档错误抓取一次，权限错误零次。原版对异常统一重试，当前只重试归档错误，不因权限故障删除可用文件，不删除被替换的对象。
- [三段窗口](../module.nginx.md)使用 python3 -B tests/ui/verify-static-release.py --screenshots-dir OUTPUT。1fd389ca 后的完整实窗与 python3 -B tests/ui/verify-nginx-cancel.py 持有连接用例覆盖取消和重试。此后没有改该生产路径。
- cargo test --locked -p flyenv-nginx cache_failures 首轮五种情况通过。增强流校验再加缺 bin 反例后，前者通过，后者误期望 io。核对 crates/shared/src/error.rs 把 NotFound 映射为 missing，仅修正错误码，cargo test --locked -p flyenv-nginx valid_archive_without_nginx 通过。临时目录内 /usr/bin/tar 创建只有 README 的合法 XZ，经 install_release 未发布或重取。网络夹具仅在测试使用回环 HTTP 及真实 write_download，生产 HTTPS 客户端未变。Clippy 和架构检查通过。

PARITY module.nginx nginx.goal.install nginx.goal.install.forward 540dac20d185e9852ed42a067a9caa89fa4d7806 实窗 1.28.0 与 1.27.4 完成发布，逐一验证版本输出、可执行文件及发行收据。

PARITY module.nginx nginx.goal.install nginx.goal.install.reverse 540dac20d185e9852ed42a067a9caa89fa4d7806 只有 README 的合法缓存解包后返回 missing，安装目录为空，归档原字节保留。

PARITY module.nginx nginx.goal.cache-retry nginx.goal.cache-retry.forward 540dac20d185e9852ed42a067a9caa89fa4d7806 坏缓存仅调用一次抓取，新包无论首次或重下均不再循环。流声明 1024 字节仅写入 partial，报 network 后无缓存或安装残件。

PARITY module.nginx nginx.goal.cache-retry nginx.goal.cache-retry.reverse 540dac20d185e9852ed42a067a9caa89fa4d7806 解包中替换缓存文件保留 replacement，替换父目录报 ownership，外部 private 未变，两者均零次抓取。

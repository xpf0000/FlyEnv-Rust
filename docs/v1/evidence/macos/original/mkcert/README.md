# MkCert 原版 macOS 验证

固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。macOS 15.0.1 arm64。原版 OneEnv 的 app=mkcert、os=mac、arch=arm 返回一项 [v1.4.4](https://github.com/FiloSottile/mkcert/releases/download/v1.4.4/mkcert-v1.4.4-darwin-arm64)。直接下载的文件本地 SHA256 为 c8af0df44bce04359794dad8ea28d750437411d632748049d08644ffb66a60c6，GitHub 此旧标签未列发布摘要。--version 输出 v1.4.4，-CAROOT 与隔离环境一致。

在原版目录下将 HOME、CFFIXED_USER_HOME、CAROOT 和 TMPDIR 分别指向本轮空的临时目录，MKCERT_TEST_BIN 指向该二进制。执行 `./node_modules/.bin/tsx --test test/mkcert-batch.test.ts`，[四项通过，零跳过](batch.txt)。第一项调用真实二进制为两项有效域名签名并保留中间失败项旧文件。其余测试使用临时文件或隔离控制器及模拟终端，不代表真实终端安装验证。测试后未留下 PEM，未执行 -install。原仓库状态干净。

[双语原版视觉与下拉动作实测](VISUAL.md)

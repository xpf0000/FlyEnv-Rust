# macOS arm64 集成包预检 0a0ffb2

从干净独立工作树 `0a0ffb26c5bcf2bd17c20358713202b8691ef73a` 构建。NSH 0.8.1（98b97b1）、Rust 1.100.1、macOS arm64。应用元数据沿用当前 `com.flyenv.native.poc` 和 `0.1.0` build 1。该本地预检包包含 SDKMAN 集成时的实装业务，V1 全范围验收继续进行。

`dist/v1-preflight-0a0ffb2/FlyEnv-Native-PoC-macOS-arm64.zip` 为 21,736,021 字节，SHA-256 `e393c654bfd8526a048edad39566a6d03c149aa6d2d7317c04dbd31477e81ebe`。ZIP 完整性、许可证及第三方声明条目、解包后应用的本地 ad hoc 签名和 Mach-O arm64 检查通过。解包后用独立数据根启动三次，窗口出现时间为 826.6、197.6、211.9 ms，作为启动冒烟采样。

第四次启动通过 macOS 原生辅助功能控件在 Nginx 服务表选择真实 Homebrew 1.27.5。用应用刚初始化的私有目录写入测试配置，实际进程 92297 在回环端口 50520 返回 HTTP 200 与测试正文并落日志。点击应用退出并确认后，应用以 0 退出，Nginx PID 与监听均消失。再次打开同一隔离根目录，服务表恢复确切选择，配置字节一致，再次正常退出。该流程也在上一预检包复跑通过。配置编辑交互另外见正常窗口证据。[公共配置回归](config-restart.md)

```sh
nsh package --target macos --arch arm64 -o dist/v1-preflight-0a0ffb2
python3 scripts/archive-macos.py --dist dist/v1-preflight-0a0ffb2
unzip -tq dist/v1-preflight-0a0ffb2/FlyEnv-Native-PoC-macOS-arm64.zip
python3 tests/ui/verify-packaged-nginx.py --app UNPACKED_APP --nginx NGINX_BIN
```

最后一项通过本机 macOS 辅助功能授权驱动解包后的应用。签名发行、全模块、旧资料、性能比较及其他平台的验收仍由 V1 清单跟踪。

## A8.6 启动对照尝试

留存 A8.6 发行程序 SHA256 再核对为 `33033fd8f060786db37f5fbcb8188728e21532e77dc547106dd77ed8da895258`。将此预检 ZIP 解包并复查签名，计划与同机 A8.6 每版五轮交替比较。两个程序使用独立数据根与相同引导确认，比较首窗和第一条实际 Nginx 1.27.5 可选行。

```sh
python3 scripts/version-measure/compare-windows.py \
  --before 'dist/a86-release/FlyEnv Native PoC.app' \
  --after UNPACKED_APP --before-label A8.6 --after-label V1-preflight-0a0ffb2 \
  --after-onboarding --rounds 5 --output WINDOWS_CSV
```

本机锁屏。两次诊断都观察到旧版窗口出现，但外部辅助功能未取得版本行或退出确认控件。命令退出 1，CSV 只有表头，有效配对为 0。两次测试程序已回收，重复解包目录已清理。此前的三个首窗冒烟样本各属于单包启动。

`fd793df` 通过同范围实际 Nginx 工作流后，本页所述旧 ZIP 已清理。本页保留历史证据和重建命令。后续的 A8.6 对照在较新包上解锁完成。[新包实测](release-preflight-fd793df.md) · [同机发行窗口对照](window-fd793df/README.md)

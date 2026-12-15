# Http Serve macOS arm64 包内验收

干净提交 8017d89f316e47205c2589a4809e951e8e290aa1，macOS 15.0.1（24A348）arm64，NSH 0.8.1。本机 ad hoc 签名，标识 com.flyenv.native.poc，0.1.0 build 1。 [本地预检 ZIP](../../../../dist/v1-preflight-macos-8017d89/FlyEnv-Native-PoC-macOS-arm64.zip)

ZIP 为 25,669,730 字节，SHA-256 87e9e008e541c9509e6421fbbcf75288d0ba70147d2e608885c8583251b96c61。全 ZIP CRC 检查通过，包含 631 份许可证。解包的 arm64 执行文件 51,998,800 字节，SHA-256 ec0d69e8b468ba692c1521f88e90d2f5524516b2eac2397f221d346c0e586c7c，与打包文件一致，系统严格深度签名验证通过。

在解包后的正常应用中，空态和顶部 Add 都实际打开系统 NSOpenPanel。PID 88297 分别选择两个私有目录，取消两次都保留原设置和端口。真实 HTTP 端口 62786/62792 返回各自目录的内容。首轮 PID 88075 的 Add 取消成功，随后的面板定位未完成。两次独立启动／停止／重开也通过，停止一条时另一条继续返回自己的内容，重开保存两目录且均为停机。两个对应源文件原字节保留。系统助手使用 LaunchServices 私有进程，所有测试进程与重复解包件均已回收。 [验证摘录](http-serve/packaged-results.txt)

包内已定位正确回环链接，受控鼠标和 AX 输入在这轮未取得它的下载按钮。真实 SavePanel、300 像素导出、覆盖、Finder 与浏览器仍需单独验收。原生开发窗口的二维码按原尺寸生成并已由 Vision 解码。 [AppKit 窗口证据](http-serve/README.md)

```sh
nsh package --target macos --arch arm64 -o "$output"
python3 scripts/archive-macos.py --dist "$output"
python3 -B "$evidence/verify-archive.py" "$output" "$unpacked"
patch -o "$scratch/controls.swift" tests/ui/packaged-application.swift "$evidence/packaged-controls.patch"
/usr/bin/swiftc "$scratch/controls.swift" -o "$scratch/controls"
python3 -B "$evidence/verify-http-serve-packaged.py" --repo "$PWD" \
  --app "$unpacked/FlyEnv Native PoC.app" --helper "$scratch/controls"
```

以上范围为 Http Serve。可单独加 --registered 验证已保存路径的启动、停止和重开。另存相关尚未通过的诊断用例由 --qr 开启。

# macOS arm64 集成包预检 6319a55

2026-12-12，macOS 15.0.1 arm64、NSH 0.8.1、Rust 1.100.1。git archive 取固定提交 `6319a55dcd14dd2510a6f1f7b8def3749072e0aa`，树 `290ce2be784587fa054dad40567fb3ada495fa30`。全新源码、独立空 Cargo 目标目录，构建前后三个锁文件逐字节不变。范围为本地关于页、首次启动、外观恢复及已安装 etcd 服务。设置字体、在线 etcd 版本库和后续 Homebrew 改动均晚于此次构建。

| 文件 | 实测 |
| --- | --- |
| `dist/v1-preflight-macos-6319a55/FlyEnv-Native-PoC-macOS-arm64.zip` | 21,818,162 字节，SHA-256 `f4232eab09c5492dda37cdf4403ab6398a23a6324d91db7cf68eb2199bf9caba`。1,092 项 CRC 检查通过，含 621 个许可证文件。 |
| `FlyEnv Native PoC.app/Contents/MacOS/FlyEnvNativePoC` | 44,487,264 字节，SHA-256 `f9d2e04b74869cae468ce51d3388148cf84e0119d2ec36d5c565b370a2f66ee6`。arm64 Mach-O，com.flyenv.native.poc，0.1.0 build 1，本地签名。 |

第一次运行通过解压和签名校验，但校验脚本把可执行文件放在 -verify_arch 后面，lipo 把文件名当作架构名，退出 1。临时目录已回收。验证正确的参数顺序后从相同源码重新构建，以下命令均退出 0。NSH 打包报告三条不支持 @font-face 的警告。该包未公证、未发布，未达到完整 V1 验收条件。

```sh
nsh check
nsh package --target macos --arch arm64 -o "$package_dir"
python3 scripts/archive-macos.py --dist "$package_dir"
ditto -x -k "$zip" "$unpacked"
codesign --verify --deep --strict "$app"
lipo "$app/Contents/MacOS/FlyEnvNativePoC" -verify_arch arm64
python3 tests/ui/verify-packaged-onboarding.py --app "$app" --check-about --check-language-write-rejection --check-appearance-load-recovery
```

从 ZIP 独立解包启动。首次多选、写锁拒绝、重试、重开后的 Node.js 预设、损坏显隐文件恢复、定制入口及全选均通过。进入设置关于页，读到实际版本 0.1.0 和主页、仓库、支持三条链接。三个目标地址的逐值核对见[受控窗口测试](settings-about-local.md)。本次没有向外发送反馈。拒写后重试和冷启动损坏设置恢复均通过，中文、深色、绿色及恢复后的托盘样式正确。旧签名包尚无关于页签的失败断言及同状态截图见[独立后审](../../reviews/settings-about-post.md)。

## 签名包内的 etcd

独立实测者 `packaged_etcd_post`，使用私有目录和已安装二进制的副本。首轮按 AXTitle 查找使用 accessibilityLabel 的占位页按钮失败，未启动服务。用例修订 `d741cb0` 改为通过正常“服务”页签和辅助功能标签操作，同一 ZIP 再次解压实测通过。

```sh
python3 tests/ui/verify-packaged-etcd.py --app "$app" --bins "$ETCD36" "$ETCD37"
```

第一次启动的 3.6.14、3.7.1 进程分别为 86397、86472。第二次以相反顺序启动，进程为 86589、86670。两轮分别从回环端口 53919、53920 检查服务和 peer 监听。每次均读回本版本的 KV，停止后释放两端口。最后一次运行中替换隔离二进制，旧行 Stop 未能误停服务，独立 Stop 正确释放进程 86670。两次应用退出正常，两个日志页可读。签名包此次未测日志轮转。开发窗口和后端的其他失败用例见[已安装服务验证](etcd-service.md)。

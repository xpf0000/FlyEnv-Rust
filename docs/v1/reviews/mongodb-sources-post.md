# MongoDB 软件源独立后审

以 c39c72d 的 MongoDB、Homebrew 和 MacPorts 实现为原版依据，独立复核 66a4931、ab17c94、6b14fe1 中模块注册、目录读取、行操作、终端准入和实际窗口。macOS arm64 的两项来源通过。[原版与历史](mongodb-sources-pre.md) · [平台截图及命令](../evidence/macos/mongodb-sources.md)

独立运行正常 AppKit 的 system 与 controlled 两种模式。系统 Homebrew 发现 8 项官方服务器公式，现有 tap 在读取元数据时被 Homebrew 拒绝信任，界面报告相同诊断。系统 MacPorts 显示 mongodb 6.0.7，点击安装后核对确认中的两行 /usr/bin/sudo /opt/local/bin/port 命令并取消。受控工具前缀包含空格与单引号，通过注册模块和真实终端完成官方 tap 取消/确认、两个来源各一次安装和卸载、返回码与最终状态刷新。固定路径的系统 sudo 实际执行、系统包写入及改变 tap 信任均在这次实测之外。

首轮发现自定义 MacPorts 前缀按当前用户运行，旧界面却确认和复制 sudo port。6b14fe1 从目录回执提供经过发现的程序路径和提权模式，Rust 在变更锁内再次定位、校验程序和行身份。独立重跑直接核对带引号路径的两行确认及 MacPorts 的 clean 和 --follow-dependents，5 项 NSH 来源/剪贴板回归通过。保留系统前缀提权和自定义前缀当前用户这两个各自的行为；带版本的行与安装状态过期会拒绝操作，其他模块不能声明任意 tap。

运行 cargo test --locked -p flyenv-core --lib package_manager 得到 9/9，通过真实 PTY 的 mongodb_packages 1/1，package_catalog 默认 2/2。依赖系统数据的忽略项在独立 AppKit 中以只读方式核对了 MongoDB 的两个来源。可见的缓存结果、局部查询警告和进程非零退出仍有独立状态。窄窗及系统两源图由正常窗口产生。Linux 实机、Windows 静态下载、真实系统安装/卸载及升级前停服尚须各自验收。

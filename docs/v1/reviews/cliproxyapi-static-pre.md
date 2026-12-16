# CLIProxyAPI Static macOS 独立前审

## 原版 c39c72d

- src/fork/module/Base/index.ts 715–753 的 _fetchOnlineVersion 通过共享代理、无凭证、30 秒超时 POST https://api.one-env.com/api/version/fetch 。参数 app=cliproxyapi、os=mac、arch 为 x86_64 对应 x86，其他 mac 对应 arm。取响应 JSON 的 data 数组，失败为空。src/shared/app.d.ts 157 定义 url、version、mVersion。未请求 one-env，不推断实际目录版本。
- src/fork/module/CliProxyAPI/index.ts 保留返回 URL 与 version，补 name=CLIProxyAPI-<v>，zip=Cache/cliproxyapi-<v>.tgz，appDir=AppDir/cliproxyapi/<v>，bin=appDir/cli-proxy-api。下载、安装分别按 zip、bin 存在判断。src/render/util/Brew.ts 缓存非空结果一小时，命中重查文件。src/render/core/Module/ModuleStaticItem.ts 复制 URL，防重复点击，模块持有下载任务，进度 code 200、终态 0，已安装走删除对话框。VersionManager/static/setup.ts 操作后刷新列表和本地版本。
- Base.installSoft 先尝试缓存，失败清理再按 row.url 代理 GET 流式写本地 tgz，有 total 才报百分比。src/fork/util/Zip.ts unpack 对 tgz 与 tar.gz 均原样 tar -xzf 到 appDir，零层剥离。CliProxyAPI._installSoftHandle 后调用 Fn.ts binXattrFix 处理目标二进制隔离属性（416f6c7b）。缓存分支解包返回即可 resolve(true) 存在误报风险，迁移以实际目标为准。
- cbfdd104、a9fe07d5 和 043533fa:scripts/version-manager-static-installed-sync-test.ts 验同版本不同路径独立、重复同步稳定、有效软链接与断链、缺 bin 为 false、单项探测抛错保留前值且不阻断其他项。这针对已安装检测，不能据此允许归档内软链接。

## 官方包实测

[公开 API](https://api.github.com/repos/router-for-me/CLIProxyAPI/releases/tags/v7.2.113) 显示 published_at 2026-08-01T05:16:08Z、draft=false、prerelease=false。只用 curl -qfsSL 取 browser_download_url，Python hashlib 比较字节数和 API digest，并确认两包散列出现在 [checksums.txt](https://github.com/router-for-me/CLIProxyAPI/releases/download/v7.2.113/checksums.txt) 中。清单 1094 字节，SHA256 803dc8aa119fe99b77521d04c0ef3b77114d1117dd7bb762021f67f593109651。Python tarfile.open(r:gz) 遍历成员仅读头部字节，不写出成员，不运行程序。已删除临时包和校验清单。

| [官方发布](https://github.com/router-for-me/CLIProxyAPI/releases/tag/v7.2.113) | 压缩字节 | SHA256 | 二进制字节 | Mach-O 前 8 字节 |
|---|---:|---|---:|---|
| CLIProxyAPI_7.2.113_darwin_aarch64.tar.gz | 19058065 | b0b4c56d4c6fd95766f00df875f35539f38e4d9898b02989cfe41efa10989f93 | 57814610 | cffaedfe0c000001 |
| CLIProxyAPI_7.2.113_darwin_amd64.tar.gz | 20606335 | 4cebc0a3270beadfbc4a6c375c3b2c9a99433a43252770350f8c9d07916db97d | 62689080 | cffaedfe07000001 |

两包均为五个根层普通文件，顺序相同。cli-proxy-api 0755，LICENSE 1116、README.md 27977、README_CN.md 26116、config.example.yaml 33755 字节均 0644。

## 提取与验证

保留原版目录协议。官方 v7.2.113 对应版本 7.2.113，macOS arm64 对应 darwin_aarch64，x86_64 对应 darwin_amd64。URL 的 tar.gz 和本地 tgz 同格式。安全解包至临时空目录，拒绝路径越界、重复覆盖、链接及特殊文件。必须有唯一根层普通可执行 cli-proxy-api，核验架构，随包文档与示例留在版本目录，不写运行配置。缺目标、嵌套伪目标、截断包、错架构、校验失败均不得发布为已装。失败清理仅限本次临时文件。未验证安装或运行。

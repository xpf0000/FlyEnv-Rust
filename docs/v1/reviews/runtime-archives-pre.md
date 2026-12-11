# Maven、Elasticsearch 与 MinIO 的发行归档

固定原版的共同来源为 `Base._fetchOnlineVersion`。请求只携带模块名、OS 和架构。三个模块各自生成本地缓存、目标目录和实际可执行路径。macOS arm64 按 `os=mac`、`arch=arm` 查询时，本机配置的代理路径对三个只读请求均返回 HTTP 403。仅对这一公开地址复测直连，三个请求均返回 HTTP 201、JSON `code=200`。每行有 `mVersion`、`version`、`versionSort` 和 `url`，响应无归档摘要字段。应用仍需按用户所选网络方式报告目录查询失败。

```sh
for app in maven elasticsearch minio; do
  curl --noproxy api.one-env.com --fail --silent --show-error --max-time 15 \
    -H 'Content-Type: application/json' \
    --data "{\"app\":\"${app}\",\"os\":\"mac\",\"arch\":\"arm\"}" \
    https://api.one-env.com/api/version/fetch
done
```

本轮目录返回 Maven 两行，3.10.3 与 3.9.16 都指向 Apache CDN。Elasticsearch 十行指向 Elastic 的 Darwin aarch64 发行归档。MinIO 七行指向 `pgsty/silo` 的历史 MinIO 归档，含实际已测的 20260417000000.0.0 和 20260618000000.0.0。实时列表会随发布变化，固定测试版本使用当次归档校验值。

同一 curl 请求另查原版的 `win/x86` 与 `linux/arm`，六个请求均返回 HTTP 201 和 JSON `code=200`。Windows 的 Maven 和 Elasticsearch 返回 ZIP，MinIO 返回 `windows_amd64.tar.gz`。原版 Windows 的 `zipUnpack` 使用 7-Zip，并在解开压缩 tar 后继续提取内层归档，后续接入需按真实格式验收。Linux arm 的 Elasticsearch、MinIO 分别返回 `linux-aarch64.tar.gz` 与 `linux_arm64.tar.gz`，Maven 仍为同一跨架构 tar.gz。这里核对的是目录与下载地址，Windows 和 Linux 的解包、运行与卸载仍待实机。

| 模块 | 原版入口和验收 |
| --- | --- |
| Maven | Java 内的 Maven 版本库包含静态包。原版区分 Windows `mvn.cmd` 与 Unix `mvn`，提平归档的发行根目录。真实 Apache 3.9.11 的 SHA512 和 `mvn --version` 已复跑。需保留用户选定 JDK，发布前确认二进制、归档摘要与目标目录。[Apache 发行归档](https://archive.apache.org/dist/maven/maven-3/3.9.11/binaries/) |
| Elasticsearch | 版本页开放静态包。Unix 为 `static-elasticsearch-<version>.tar.gz` 和 `elasticsearch/v<version>/bin/elasticsearch`，Windows 是 ZIP 和批处理入口。官方归档包含实际 launcher、JDK、模块和库。验收需覆盖完整发行内容和合法目录边界，移除软件时需核实独立索引及用户数据归属。[归档安装](https://www.elastic.co/guide/en/elasticsearch/reference/8.19/targz.html) · [数据及日志路径](https://www.elastic.co/guide/en/elasticsearch/reference/8.19/path-settings-overview.html) |
| MinIO | 版本页有静态包与 Homebrew，MacPorts 隐藏。原版按目录 `minio-<version>` 和实际服务程序定位，Unix 安装后设置可执行位。目录提供方、归档格式、完整发行标记与可信摘要需用真实发行核对，现有两个已安装版本的业务证据见模块文档。 |

静态下载继续使用公共任务的取消、摘要核对、私有解包、原子发布和可信安装身份。错误、取消、网络目录恢复、重开后发现及精确卸载各自需要正常产品证据。独立复核仍在排队。

## MinIO 测试发行和归档身份

用 `go version -m` 核对已安装测试程序的 Go 模块、提交和工作树标记。两个提交与 PGSTY 社区分支同名 GitHub Release 对应。该分支后来更名为 `pgsty/silo`，历史两个 GitHub Release 现位于更名后的仓库。MinIO Inc. 的社区仓库公布仅源码分发，历史二进制仍可查阅。PGSTY 的发布记录提供这两版的 macOS arm64 归档和 SHA256。[MinIO Inc. 社区分发说明](https://github.com/minio/minio#source-only-distribution) · [PGSTY 项目说明](https://github.com/pgsty/silo)

| 服务页面实际身份 | 程序的 Go 版本和提交 | PGSTY 公布的 macOS arm64 归档 SHA256 |
| --- | --- | --- |
| `RELEASE.2026-04-17T00-00-00Z` | Go 1.26.2，`f48dbe777d0e066d2e74d5e671a8ca21c2ec1664` | `6d1cb7fe844fcc0a99b14a10fa7ab05c72deac792944185ac57d99600d256eb5` [发布资产](https://github.com/pgsty/silo/releases/expanded_assets/RELEASE.2026-04-17T00-00-00Z) |
| `RELEASE.2026-06-18T00-00-00Z` | Go 1.26.4，`3e61b1d3a55c67340214ed6dc4612a7e2abc877d` | `58c0464c4c2b91a2840f6abe1a7a5154dac658825b4d6fa0811d8c816e830a92` [发布资产](https://github.com/pgsty/silo/releases/expanded_assets/RELEASE.2026-06-18T00-00-00Z) |

2026-12-12 从 GitHub Release API 完整下载资产 `398512764` 和 `451020469`，分别为 32,762,799 和 32,824,858 字节。两份下载均通过表中 SHA256。原版目录直连实测返回同一发行资产。

在 macOS arm64 从固定原版加载 `src/fork/util/Zip.ts::unpack`，采用 `Base._installSoftHandle` 在 Unix 使用的解包入口，实际执行系统 `tar`，输出到两个带空格的私有路径。每份得到 `LICENSE`、`README.md` 和权限为 `0755` 的 `minio`。两份 `minio --version` 均返回表中的发行与提交；内部程序的 SHA256 与正常窗口 S3 测试所用的两份安装逐字一致。[实际 S3 和重开](../evidence/macos/minio-service.md)

| 发行 | `minio` 文件字节数 | `minio` SHA256 |
| --- | --- | --- |
| 20260417000000.0.0 | 98,463,874 | `a373f1f76614045915efe881e8229e44fb68d9ab25c226f1da27933f5e2b9028` |
| 20260618000000.0.0 | 98,684,994 | `be40e44d5ffd6806ef402e7bde5d8c52dbfecb20b22554f17ecfc9ffc936f0f5` |

直接复核可先以 `shasum -a 256` 校验归档，再用 `tar -xOf ARCHIVE minio | shasum -a 256` 复算内部文件，并在私有目录解包运行 `minio --version`。原版下载端点曾遇到传输超时，改用同一发布的 GitHub 资产 API 后完整返回。正式 Rust 静态下载安装、取消及卸载仍待接入验证。

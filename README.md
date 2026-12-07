# NekoDrop

> [!WARNING]
> **安全公告 / Security notice (2026-12-08)**
>
> `neko-drop[.]com` 并非本仓库公布的官方发布渠道。据 [Issue #270](https://github.com/Hisakazu333/NekoDrop/issues/270) 报告，该网站疑似冒用项目名称并提供未经核验的 Windows 安装包。请勿下载或运行其文件，也不要为此绕过 SmartScreen 或授予管理员权限。
>
> NekoDrop 官方安装包请仅从 [GitHub Releases](https://github.com/Hisakazu333/NekoDrop/releases) 下载，并核对对应版本的 `SHA256SUMS.txt`。如已运行可疑安装包，请停止使用，断开网络并进行安全检查。
>
> `neko-drop[.]com` is not an official distribution channel listed by this repository. [Issue #270](https://github.com/Hisakazu333/NekoDrop/issues/270) reports suspected impersonation and an unverified Windows installer. Do not download or run files from that site, bypass SmartScreen, or grant administrator privileges to those files.
>
> Download official NekoDrop installers only from [GitHub Releases](https://github.com/Hisakazu333/NekoDrop/releases) and verify them against the release's `SHA256SUMS.txt`. If you have already run a suspicious installer, stop using it, disconnect from the network, and investigate the device.

[![CI](https://github.com/Hisakazu333/NekoDrop/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoDrop/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

NekoDrop 是 NekoLink 的第一个桌面落地项目。

NekoLink 想解决的问题不是“再做一个传文件按钮”，而是让多台本地设备之间有一套稳定的通信底座：设备身份、可信配对、加密会话、可校验资料包、本机应用接入和 transport 边界。NekoDrop 先用 macOS / Windows 桌面传输把这套底座跑起来。

当前 beta 能直接使用的是桌面传输：两台电脑打开 NekoDrop，选择文件、文件夹或资料包目录，对方确认后开始传输。同一局域网自动发现；不同网络时，接收端可以在设置页打开跨网收件（iroh），把生成的跨网连接码发给对方。自动发现失败时，也可以用连接码或 `IP:端口` 发送。

后续的 session、skill、workspace、agent profile、应用配置迁移，应该走 NekoLink 的 bundle 和 local bridge，而不是把协议写死到某一个第三方应用里。具体应用只做适配层；底层协议保持应用无关。

## 这个项目不是什么

- 不是云盘，也不保存用户文件到中心服务器。
- 不是只服务某一个插件或第三方应用的私有同步器。
- 不是自己重写加密算法、NAT 打洞库或远程桌面协议。
- 不是收到资料包就自动改本机配置的同步工具。

NekoDrop 当前先把桌面端可确认、可校验、可恢复的传输做好。NekoLink 在这个基础上继续承接跨设备资料包、本机应用接入、后续 transport 和 Agent 协作。

## 当前能用

当前 beta 主线是 macOS / Windows 桌面传输：

- macOS 和 Windows 桌面应用
- 发送单文件、多文件和文件夹
- 附近设备自动发现
- 连接码和 `IP:端口` 兜底
- 跨网收件（iroh）：设置页可选 `off` / `direct` / `relay`。`direct` 纯打洞直连，零第三方参与；`relay` 走 n0 公共中继，仅转发密文，连接元数据对中继可见
- 发送队列：设备忙线时自动排队，队列重启不丢，失败自动重排一次
- 发送暂停 / 继续：暂停后从断点续传，不从头重传
- 发送限速：设置里可按 KB/s 封顶，0 为不限
- 文本快送：输入框打字后 ⌘↩（Windows `Ctrl+↩`）直发，接收端自动进剪贴板（可在设置关闭）
- 拖拽直发：把文件拖到主页设备列表的设备行上松手即发
- 按设备归档：开启后收到的文件自动放入「接收目录/设备名/」
- 应用内更新检查：有新版本时在设置页提示（不自动下载）
- 接收端确认后再写入本地
- 可信设备配对和设备管理
- 可信设备自动接收只在已认证加密 session 且长期公钥匹配时生效
- 传输进度、速度、预计剩余时间和当前文件
- 大目录 offer 支持
- SHA-256 完整性校验
- 发送和接收取消
- 失败历史、重试和继续发送
- 断点续传：接收端基于 `.nekodrop-part` 只补传剩余字节
- 手动资料包创建、发送和收到后暂存查看
- sidecar CLI：`plan` / `receive` / `receive-iroh` / `send` / `text`，无 UI 环境也能收发
- macOS DMG（Apple Silicon / Intel）和 Windows NSIS 安装包发布流水线

完整状态看 [docs/STATUS.md](docs/product/STATUS.md)。README 只写能从当前代码和文档里验证的能力。

## NekoLink 走到哪一步

仓库里的 NekoLink 代码已经不只是占位，但也还没有到“跨平台 Agent 网络”的阶段。

| 模块 | 当前状态 |
| --- | --- |
| 桌面传输 | 已接入，当前主要可用能力 |
| encrypted `session.control` | 已接入控制消息，`file.offer` / `file.accept` / `file.decline` 已走加密 session |
| replay-aware control reader | 已接入 offer / decision 控制消息读取路径 |
| 文件 payload 加密 | encrypted session 路径已接入加密 file frames；旧 plain 路径仍保留兼容 |
| 可信设备 key pinning | 已接入；如果对方在可信设备里，authenticated session 必须匹配保存的长期 public key |
| 传输安全状态 | 收件结果和历史会显示已认证加密、已加密或兼容明文；旧历史没有该字段时不猜测 |
| bundle manifest | 已有协议模型、校验、checksums、permissions、staging 和导入计划 |
| 手动资料包 | 已有创建、发送入口、收到后的暂存查看、冲突提示、删除、过期清理和手动导入到本机导入区；legacy plain 只按普通文件保存，不进入导入 staging |
| 自动导出 session / skill / workspace | 未接入 |
| 本机接入 local bridge | 已有协议模型、localhost runtime、权限 scope、只读 handler、设置页自测、授权码确认、限时授权持久化、授权列表、撤销、待执行动作和最近结果状态 |
| local bridge 真实发送 / 导入执行 | 部分接入；bundle.send 可进入桌面发送主线，bundle.import 可导入本机导入区；动作状态可通过 `events.poll` 和 `actions.results` 观察 |
| 远程工作区 | 实验中：已配对设备可在局域网内浏览、编辑和管理目标端用户目录，并启动目标系统默认 shell；shell 命令以目标端用户权限运行 |
| iroh transport | 已接入：基于 iroh 1.3.0（QUIC + NAT 穿透 + n0 中继），桌面收件可选直连打洞或 n0 公共中继两种模式，iroh 双向流桥接为同步 TcpStream，复用既有加密 session / file frame 栈；TCP 仍是局域网默认主线 |
| 手机端和 Agent 指令通道 | 未接入 |

远程工作区当前是局域网实验能力，不支持 PTY、vim/top 等全屏交互程序或 iroh 跨网远程控制。目标端 shell 使用当前用户权限，配对可信设备即获得该终端访问权；文件面板默认打开用户主目录，也可切换到目标端其他目录。桌面传输和可选的 iroh 跨网收件已经可用，但还不能说已经支持手机互通、远程 Agent 调用或自建中继网络。中继模式下连接元数据对中继可见；CLI 的 iroh 接收不处理配对，只建议在受控环境使用。

## 适合的场景

- Mac 和 Windows 之间传安装包、素材、日志、压缩包或项目目录
- 同一 Wi-Fi 或同一路由器下传大文件
- 不想用 U 盘、网盘、聊天软件中转
- 想在本地设备之间保留可确认、可校验、可恢复的传输记录
- 想为后续 session、workspace、skill、agent profile 迁移准备统一的资料包和接入层

## 不适合的场景

- 云盘同步
- 远程桌面
- 游戏联机隧道
- 手机端互传
- 自动同步全部配置、token、密钥或隐私目录

这些方向会影响 NekoLink 的接口设计，但还不是当前 beta 功能。

## 下载

发布包放在 [GitHub Releases](https://github.com/Hisakazu333/NekoDrop/releases)。当前版本 v0.1.1 提供三个安装包（macOS 两种架构 + Windows）：

| 文件 | 适用 |
| --- | --- |
| `NekoDrop_0.1.1_aarch64.dmg` | MacBook（Apple Silicon） |
| `NekoDrop_0.1.1_x64.dmg` | Intel Mac |
| `NekoDrop_0.1.1_x64-setup.exe` | Windows 10 / 11（x64） |

安装包目前未签名。安装前请确认文件来自本仓库的 GitHub Releases，并核对 SHA-256；如来源或校验值不符，或系统报告恶意软件，请勿运行，不要绕过安全警告。自动更新未启用，应用内只做新版本提示。

下载后建议核对 SHA256（Release 附带 `SHA256SUMS.txt`）：

```bash
shasum -a 256 NekoDrop_0.1.1_aarch64.dmg
```

Windows 用 PowerShell：

```powershell
Get-FileHash .\NekoDrop_0.1.1_x64-setup.exe -Algorithm SHA256
```

## 使用

1. 在两台电脑上打开 NekoDrop
2. 同一局域网会自动发现附近设备；不同网络时，接收端在设置页打开跨网收件（iroh）并复制跨网连接码
3. 在发送页选择文件或文件夹
4. 选择附近设备，或粘贴接收端连接码（含跨网连接码）
5. 接收端确认
6. 等待传输完成和校验通过

附近设备没有出现时，让接收端复制连接码，发送端粘贴后发送。

## 常见问题

### 附近设备不出现

先检查这些地方：

- 两台设备是否在同一个局域网
- Windows 网络是否设为专用网络
- macOS 是否允许本地网络访问
- VPN、代理、虚拟网卡是否改变了局域网地址
- 访客网络、校园网或公司网络是否隔离了设备
- 路由器是否屏蔽 mDNS / DNS-SD

短期处理方式：用连接码，或者输入 `IP:端口`。

### Windows 路径出现乱码

NekoDrop 已经把 Windows 文件选择脚本改成 UTF-8 输出。遇到乱码路径时，不要继续发送那条路径，重新从文件选择器选择文件。

如果问题重复出现，优先检查系统区域设置、终端编码和第三方脚本是否改写了路径字符串。

### 大文件能不能传

可以传大文件和文件夹。当前已有扫描状态、进度、速度、历史记录、取消、暂停 / 继续断点续传和发送限速。

后续还会继续打磨失败恢复，例如更清楚的重试、继续发送和备用码路径。

### 现在能不能跨网络

可以，但有边界。接收端在设置页打开「跨网收件」后会生成一张 iroh 连接码，不同网络的设备凭这张码也能发进来：

- `direct`：QUIC 打洞直连，零第三方参与；部分严格 NAT 下打洞可能失败
- `relay`：经 n0 公共中继转发，只转发密文，但连接元数据（谁在连谁）对中继可见
- 默认 `off`；同局域网自动发现和发送仍然走 mDNS + TCP 主线

跨网入口是可选的第二 transport，不替换局域网主线。transport 可以换，上层的身份、session、bundle 和 local bridge 语义不跟着变。

## 桌面工作区

- 左侧工具栏进入传输、设备、历史、远程工作区、设置和收件箱。已配对且在线的设备可从工具栏直接选择或拖放发送。
- 传输页把文件、文本与发送目标放在一起。选附近设备或粘贴对方的收件码，确认目标后发送。底部队列提供暂停、继续和重试。
- 右侧接收端始终显示监听状态、收件码、来件确认、接收进度和结果。收件设置仍支持跨网直连和中继。中继经 n0 公共中继，只转发密文，连接元数据对中继可见。

## 本地开发

准备依赖：

```bash
npm install
```

构建前端：

```bash
npm run build
```

运行 Rust 测试：

```bash
cargo test --workspace
```

启动桌面开发模式：

```bash
npm --workspace apps/desktop run tauri:dev
```

不要只打开 Vite 浏览器页验证桌面功能。文件选择、接收服务、系统权限、托盘、安装包和本地网络行为都要在 Tauri 桌面运行时里测。

## 打包

macOS DMG：

```bash
./scripts/package-desktop.sh --dmg
```

Windows 安装包：

```powershell
npm run package:windows -- -Bundles nsis
```

输出目录：

```text
release/desktop/<timestamp>/
```

发布前记录这些信息：

- 安装包路径
- SHA256
- 操作系统版本
- 分支和 commit
- 实机传输结果

## 仓库结构

```text
apps/
  desktop/              Tauri 桌面端和 React UI
  sidecar/              无 UI 的 CLI 收发端（含 iroh 跨网接收）

crates/
  nekolink-protocol/    NekoLink 协议类型、session、bundle、local bridge 模型
  nekodrop-core/        设备、manifest、pairing、transfer 领域模型
  nekodrop-network/     mDNS、连接码、TCP、transport 抽象
  nekodrop-service/     发送和接收流程
  nekodrop-storage/     文件写入、checksum、partial/resume、bundle staging

docs/
  product/              产品定义、当前状态、路线图
  dev/                  开发指南、架构、协议、安全、规范
  testing/              发布前手工测试矩阵与记录模板
  examples/             local bridge 通用样例
  bundle-samples/       session / skill / workspace 样例数据
  archive/              历史规划与设计稿

scripts/                打包和审计脚本
```

仓库根目录遵循常见开源布局：[README](README.md)、[CHANGELOG](CHANGELOG.md)、[CONTRIBUTING](CONTRIBUTING.md)、[CODE_OF_CONDUCT](CODE_OF_CONDUCT.md)、[LICENSE](LICENSE)、[THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)。

Adapter 边界写在 [adapter 规范](docs/dev/ADAPTER_SPEC.md)。

## 后续路线

短期优先级：

1. 上层 adapter 真实样例：用通用接口跑 session、skill、workspace 的导出、发送、暂存、导入和回滚
2. bundle 冲突策略：同名资料先拒绝覆盖，后面补重命名、跳过和上层合并
3. local bridge 事件流：现在已有 `events.poll` 短等待和动作生命周期事件，后面再补真正事件订阅

中长期方向：

- 跨网 transport 深化：自建 relay 服务器、更多 NAT 场景覆盖（iroh 已作为第二 transport 接入，当前使用 n0 公共中继）
- Android、iOS、OpenHarmony 和 Linux 客户端
- 跨设备 Agent 节点协作
- 应用状态和工作区在多设备之间迁移
- 游戏联机、陪玩或远程协作这类上层能力

这些能力会基于 NekoLink 做，不会写死到某一个第三方应用里。

## 贡献

先读 [CONTRIBUTING.md](CONTRIBUTING.md)。

适合先做的小 PR：

- 修文档过期状态
- 补协议、storage、路径安全测试
- 改平台错误提示
- 修打包脚本
- 给已有 bug 写复现测试

大功能先开 issue 或草案。特别是 bundle 导入策略、上层 adapter、local bridge 事件流、跨网 transport 深化、手机端和 Agent 指令通道。

合并前常用检查：

```bash
cargo fmt --all -- --check
cargo test --workspace
npm run build
npm audit --omit=dev
npm run security:audit
git diff --check
```

## 文档

文档索引见 [docs/README.md](docs/README.md)。常用入口：

- [当前状态](docs/product/STATUS.md) · [路线图](docs/product/ROADMAP.md)
- [开发指南](docs/dev/DEVELOPMENT.md) · [架构](docs/dev/ARCHITECTURE.md) · [模块边界](docs/dev/MODULES.md)
- [协议](docs/dev/PROTOCOL.md) · [安全模型](docs/dev/SECURITY.md) · [Bundle 规格](docs/dev/BUNDLE_SPEC.md)
- [测试矩阵](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md)
- 历史规划与设计稿在 [docs/archive/](docs/archive/)，仅作参考。

## 许可

Apache License 2.0。见 [LICENSE](LICENSE)。

第三方依赖和声明见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

# NekoLattice

<p align="center">
  <img src="docs/assets/nekolattice-logo.webp" alt="NekoLattice" width="420" />
</p>

**Languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

> **品牌迁移 / Renaming:** 原 NekoDrop 更名为 NekoLattice，原 NekoLink 通信底座更名为 NekoLattice Core，对外协议称 NekoLattice Protocol。品牌迁移不改变现有协议与设备身份。旧版 v0.1.1 安装包仍使用原名；GitHub 仓库已更名为 [Hisakazu333/NekoLattice](https://github.com/Hisakazu333/NekoLattice)，原仓库的发布历史与贡献记录保留。详见[迁移说明](docs/dev/BRAND_MIGRATION.md)。

**面向人和 AI Agent 的开源跨设备通信与个人分布式计算基础设施。**

*Open-source infrastructure for cross-device communication and personal distributed computing.*

在 macOS 和 Windows 之间直接传输文件、文件夹、文本和结构化资料包；在可信设备之间访问远程工作区、编辑文件和运行终端命令。局域网自动发现，跨网络可选 iroh / QUIC 直连或中继，不需要云盘中转。

NekoLattice 是 **NekoLattice Core 通用设备通信技术底座的独立桌面实现**，也是 NekoPapa 桌面 AI Agent 与 NekoBuddy 移动端后续跨设备协作的基础。三款产品共用同一套设备身份、传输协议、安全会话和操作契约，而不是分别开发三套互传系统。

[![CI](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Hisakazu333/NekoLattice)](https://github.com/Hisakazu333/NekoLattice/releases)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)](#平台支持)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

[下载](#下载与安装) · [核心能力](#核心能力) · [全景架构](#全景架构) · [Agent 接入](#agent-与应用接入) · [长期愿景](#长期愿景personal-computing-fabric) · [技术路线](#技术路线) · [开发文档](#开发与文档) · [参与贡献](CONTRIBUTING.md) · [更新日志](CHANGELOG.md)

> [!CAUTION]
> **安全公告 / Security notice (2026-12-08)**
>
> `neko-drop[.]com` 并非本仓库公布的官方发布渠道。据 [Issue #270](https://github.com/Hisakazu333/NekoLattice/issues/270) 报告，该网站疑似冒用项目名称并提供未经核验的 Windows 安装包。请勿下载或运行其文件，也不要为此绕过 SmartScreen 或授予管理员权限。
>
> NekoLattice 官方安装包请仅从 [GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) 下载，并核对对应版本的 `SHA256SUMS.txt`。如已运行可疑安装包，请停止使用，断开网络并进行安全检查。
>
> `neko-drop[.]com` is not an official distribution channel listed by this repository. [Issue #270](https://github.com/Hisakazu333/NekoLattice/issues/270) reports suspected impersonation and an unverified Windows installer. Do not download or run files from that site, bypass SmartScreen, or grant administrator privileges to those files.
>
> Download official NekoLattice installers only from [GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) and verify them against the release's `SHA256SUMS.txt`. If you have already run a suspicious installer, stop using it, disconnect from the network, and investigate the device.

## 一套技术，三种产品

| 产品 / 技术 | 负责什么 | 接入状态 |
| --- | --- | --- |
| **NekoLattice Core / Protocol** | 通用设备通信协议：身份、配对、加密会话、传输、Bundle 与操作消息 | 协议及核心传输已在 NekoLattice 落地 |
| **NekoLattice** | 独立桌面传输工具、设备管理、远程工作区与本机应用接入 | 桌面互传已接入；远程工作区实验中 |
| **NekoPapa** | 桌面 AI Agent：理解任务、规划步骤、调用工具与执行工作 | 规划复用 NekoLattice Core / NekoLattice 技术底座；本仓库尚未完成产品接入 |
| **NekoBuddy** | 移动端 AI 学习与陪伴：个人设备入口、移动端交互与任务协作 | 规划复用 NekoLattice Core 通用传输技术；本仓库尚未实现移动端互通 |

NekoLattice 不绑定某个模型、Agent 框架或私有应用数据格式。未来其他应用也可以通过 Adapter / Local Bridge 接入相同的通信技术。模型推理、任务规划、学习与陪伴逻辑由上层产品负责；NekoLattice Core 不承担这些职责。

## 核心能力

| 能力 | 当前实现 | 状态 |
| --- | --- | --- |
| 文件与文件夹互传 | 多文件、目录清单、拖拽直发、接收确认、SHA-256 校验 | 已接入 |
| 文本快送 | 文本直接发送、接收端可选自动复制剪贴板 | 已接入 |
| 附近设备发现 | mDNS / DNS-SD，连接码与 IP:端口兜底 | 已接入 |
| 跨网络传输 | iroh / QUIC NAT 穿透；可选 n0 公共中继 | 已接入（跨网收件） |
| 可信设备网络 | 长期设备身份、配对、公钥绑定、可信自动接收 | 已接入 |
| 可靠传输 | 持久化发送队列、限速、取消、暂停 / 继续、断点续传、重试与历史 | 已接入 |
| 远程工作区 | 浏览、创建、编辑、重命名、删除文件；目标端 Shell | 实验中，仅按局域网场景设计 |
| NekoLattice Bundle | session / skill / workspace / agent profile / config snapshot 的结构化打包、校验、暂存、导入和撤回 | 部分接入 |
| Local Bridge | 本机授权、Bundle 发送/导入/撤回、状态查询、事件轮询 | 部分接入 |
| Headless CLI | 无界面传输计划、收件、发件、文本快送 | 已接入 |
| Agent 跨设备任务 | 能力发现、授权后的任务调用、进度、结果、取消 | 规划；不等同于现有远程 Shell |
| NekoLattice MCP | 为第三方 MCP 客户端提供受控的跨设备能力发现、Agent 任务委托及结果查询 | 规划；尚无可用 MCP 服务 |
| NekoPapa / NekoBuddy 互通 | 桌面 Agent 与移动端之间的任务、资料及上下文接续 | 规划 |

完整实现范围、限制与验证状态见 [STATUS.md](docs/product/STATUS.md)。上述状态以当前源码为准，不代表 v0.1.1 安装包已包含所有开发中的功能。

### 为什么不仅仅是文件传输

- **数据通道**：把文档、日志、代码、构建产物、素材和结构化任务资料送到目标设备。
- **操作通道**：在可信设备之间操作远端文件系统与终端，未来扩展为具有明确权限的 Agent 工具调用。
- **上下文通道**：用可校验的 Bundle 迁移 session、skill 和工作区片段，不要求不同应用使用同一数据库。
- **结果通道**：让调用方看到传输、导入或操作的真实状态，未来统一任务进度、失败恢复与结果返回。

## 长期愿景：Personal Computing Fabric

NekoLattice Core 的长期目标不只是让 Agent 能够远程操作电脑，而是让用户拥有的多台设备形成一个**个人分布式计算环境**。文件、应用、算力、硬件与工作状态可以按权限跨设备使用，用户和 Agent 都能受益。

| 探索方向 | 可能的使用场景 |
| --- | --- |
| 统一工作空间与虚拟文件系统 | 在一台电脑按需访问其他设备上的项目、素材与文件版本 |
| 分布式搜索 | 在设备本地检索文档、代码与知识库，只返回授权范围内的结果 |
| 应用能力共享 | 调用另一台电脑上的专用软件、转换工具或构建环境 |
| 硬件与算力共享 | 将推理、渲染或构建交给适合的设备；按需使用存储与外设 |
| 跨设备自动化 | 下载、文件变化、设备状态等事件触发其他设备的授权任务 |
| 状态接力与环境迁移 | 在手机或另一台电脑继续任务、恢复工作上下文 |
| 个人数据保险库 | 加密备份、版本管理、恢复验证与设备丢失后的数据恢复 |
| 设备能力插件 | 用标准描述与权限契约开放应用及硬件能力 |
| 临时协作空间 | 通过限时授权共享指定资源、工具与任务，不开放整台设备 |
| 跨设备交互与状态 | 授权通知、单应用窗口交互、设备可用能力与任务状态 |

以上是长期技术探索，不是当前版本功能或已承诺的交付计划。现有 NekoLattice 仍可作为独立传输产品使用；NekoPapa（桌面 Agent）与 NekoBuddy（移动端）是共享底座的上层产品，不是互通的必要前提。

详见 [长期技术愿景](docs/product/VISION.md)，已确定的阶段目标仍以 [ROADMAP.md](docs/product/ROADMAP.md) 为准。

## 全景架构

NekoLattice Core 负责通用通信语义，具体产品通过适配层接入；现有桌面传输和实验远程工作区作为协议的实际使用方。

```mermaid
flowchart TD
    ND["NekoLattice · 桌面互传 / 远程工作区"]
    NP["NekoPapa · 桌面 AI Agent（规划接入）"]
    NB["NekoBuddy · 移动端（规划接入）"]
    APP["其他应用 / 自动化脚本"]
    UI["Tauri 2 / React 19"]
    BR["Local Bridge / Adapter（部分接入）"]
    SDK["移动端与 Agent 接入层（规划）"]
    ND --> UI
    NP -.-> BR
    NB -.-> SDK
    APP --> BR
    subgraph NL["NekoLattice Core 通用通信底座"]
        ID["设备身份 / 可信配对"]
        SES["认证加密会话 / 消息信封 / 能力声明"]
        DATA["文件与文本 / Bundle"]
        OPS["远程工作区（实验） / 通用任务操作（规划）"]
        TRANS["Transport 抽象"]
        ID --> SES
        SES --> DATA
        SES --> OPS
        DATA --> TRANS
        OPS --> TRANS
    end
    UI --> ID
    BR --> ID
    SDK -.-> ID
    TRANS --> TCP["mDNS + TCP · 局域网"]
    TRANS --> IROH["iroh / QUIC · 跨网收发"]
    IROH --> DIRECT["NAT 穿透直连"]
    IROH --> RELAY["可选 n0 公共中继"]
```

实线表示已存在的模块或连接路径，虚线表示计划接入。远程工作区当前仅使用 TCP；图中共享 Transport 表示目标架构，不意味着现有远程操作已经支持 iroh。

### 技术栈与模块边界

| 层 | 当前技术 / 实现 | 职责 |
| --- | --- | --- |
| 桌面交互 | Tauri 2、React 19、TypeScript、Vite、Tailwind CSS | 设备、发送任务、收件箱、历史、远程工作区 |
| 本机接入 | Local Bridge、Adapter、Rust sidecar | 应用调用、授权、动作状态、无界面收发 |
| 协议 | `nekolink-protocol` | Envelope、Capability、身份、会话、Bundle 和 Bridge 契约 |
| 领域 | `nekodrop-core` | 设备、配对、传输及配置模型 |
| 网络 | `nekodrop-network` | mDNS / DNS-SD、TCP、iroh、控制帧与文件帧 |
| 编排 | `nekodrop-service` | 传输计划、发送/接收流程、限速、文本暂存 |
| 存储 | `nekodrop-storage` | 文件写入、校验、断点、历史、Bundle 暂存与导入 |
| 远程执行 | Tauri Rust 宿主的 `remote_access` | 实验性远端文件系统与 Shell 操作 |

设计原则：应用无关的消息格式、可替换的 Transport、显式能力与权限、可观察的状态、接收方自主控制。详见 [架构](docs/dev/ARCHITECTURE.md) 和 [模块边界](docs/dev/MODULES.md)。

### 网络与传输模式

| 模式 | 使用范围 | 说明 |
| --- | --- | --- |
| 局域网 TCP | 默认 | mDNS 发现；也可使用连接码或 IP:端口 |
| iroh `direct` | 不同网络的文件收发 | QUIC NAT 打洞，不启用公共中继；严格 NAT 下可能失败 |
| iroh `relay` | 直连受限的文件收发 | 可经 n0 公共中继转发密文；连接元数据对中继可见 |
| iroh `off` | 默认设置 | 不启动跨网收件，不影响局域网传输 |
| 自建中继 / 移动端 Transport | 规划 | 尚未接入，不作为当前可用功能 |

传输层负责建立连接；应用层统一处理身份、会话、文件和 Bundle。不是把每种网络环境都重新写成一套应用协议。

### 身份与加密

- 稳定设备 ID、Ed25519 长期公钥及指纹；配对时建立可信设备关系。
- X25519 密钥协商、HKDF-SHA256 派生会话密钥、签名身份绑定及 AEAD 加密控制消息和文件帧。
- 可信会话校验已保存的长期公钥；控制消息读取路径有重放窗口，文件帧绑定传输 ID、路径和偏移。
- SHA-256 校验文件完整性；部分文件通过 `.nekodrop-part` 按偏移补传。
- 历史中区分已认证加密、普通加密与兼容明文。旧明文路径仅用于普通文件手动接收，不授予可信身份或敏感 Bundle 导入权限。

详见 [协议](docs/dev/PROTOCOL.md) 与 [安全模型](docs/dev/SECURITY.md)。

## Agent 与应用接入

### 通用资料包

| Bundle 类型 | 传输内容 | 应用侧职责 |
| --- | --- | --- |
| `session` | 会话摘要与接续所需资料 | 确认格式并导入会话 |
| `skill` | 技能描述、源码、资源 | 审核与安装，不自动执行 |
| `workspace` | 用户明确选择的工作区片段 | 映射路径、处理冲突 |
| `agent_profile` | 角色配置、能力声明、非敏感偏好 | 解释并合并应用配置 |
| `config_snapshot` | 非敏感配置快照 | 版本迁移及恢复 |

```text
bundle.json       类型、版本、来源、文件清单
files/            实际载荷
checksums.json    完整性校验
permissions.json  权限及导入声明
```

现有流程支持暂存、检查、导入计划、拒绝覆盖 / 重命名 / 跳过冲突、导入凭据与本机导入区保守撤回。敏感 Bundle 只有通过已认证加密会话才允许进入导入流程；上层应用负责自身的数据迁移和事务回滚。默认不应打包 token、私钥、账号凭据或整个隐私目录。

[Bundle 规范](docs/dev/BUNDLE_SPEC.md) · [五类样例](docs/bundle-samples/)

### Local Bridge / Adapter

本机应用可以通过仅绑定 loopback 的 `POST /bridge/request` 接入 NekoLattice，而非直接暴露公网控制 API。

| 接口 | 当前用途 |
| --- | --- |
| `devices.list` | 查询设备 |
| `bundle.detail` | 查询资料包与导入状态 |
| `bundle.send` | 请求发送 Bundle |
| `bundle.import` | 请求导入 NekoLattice 本机导入区 |
| `bundle.rollback` | 请求撤回本机导入区的导入 |
| `transfer.status` | 查询传输状态 |
| `events.poll` | 短等待事件轮询 |
| `actions.results` | 查询指定动作的状态及结果 |

调用方需要经用户确认取得相应的限时授权；权限可撤销。请求支持动作幂等键、队列状态及结果查询。当前通用 Adapter 示例已覆盖导出、授权、发送、观察、导入及撤回；真实 NekoPapa / NekoBuddy Adapter 仍待接入。

[Adapter 规范](docs/dev/ADAPTER_SPEC.md) · [可运行的通用示例](docs/examples/generic-adapter/)

### 远程工作区（实验性）

已配对设备可通过认证加密的 `AgentCommand` / `AgentResult` 控制消息浏览和操作另一台电脑的文件，或启动目标系统默认 Shell。

> [!IMPORTANT]
> 远程工作区默认关闭。目标电脑的用户在设置中开启，并用本机文件夹选择器选定共享文件夹后，才会监听 TCP 45822；配对本身不授予任何访问权，控制端无法指定或看到其他路径。文本编辑上限为 256 KiB。远程终端是单独开关：以目标端当前用户权限运行，没有逐命令批准，也不受共享文件夹约束。只对完全可信的设备开启，不要向公网暴露该端口。
>
> 当前使用 stdin/stdout 管道而非 PTY，不支持 vim、top 等全屏终端程序，也未接入 iroh 跨网远程控制。细粒度操作权限、任务隔离和完整操作审计是正式 Agent 接入前需要完成的工作。

### NekoLattice MCP（规划）

计划提供免费开源、在用户设备本地运行的 MCP Server，让支持 MCP 的第三方 Agent 调用已配对设备上明确注册和授权的工具、资源与 Agent。NekoLattice Core 提供设备身份、认证会话和跨设备传输；MCP 是标准接入层，不替代远程权限、任务执行与隔离机制。

```mermaid
flowchart LR
    A["第三方 MCP 客户端"] -.-> M["NekoLattice MCP（规划）"]
    M -.-> P["能力发现 / 权限 / 任务管理（规划）"]
    P -.-> C["NekoLattice Core"]
    C -.-> B["可信设备上的 Agent / 工具（规划）"]
```

首个候选闭环：查询可信设备与已注册 Agent → 用户授权指定任务 → 远端执行 → 查询进度、取消及接收结果。默认不开放任意远程 Shell，不授予设备配对之外的隐含执行权限。MCP 服务拟免费，不代表第三方模型 API、设备运行及中继均免费。该能力尚未实现，当前没有 MCP 安装命令或可调用服务。

### 未来的跨设备 Agent 场景

下列为规划中的端到端应用，不是当前已经上线的功能。

| 场景 | 目标流程 |
| --- | --- |
| 手机继续电脑上的任务 | NekoBuddy 取得明确授权的任务摘要或资料 → NekoPapa 接续任务 → 返回进度及结果 |
| 桌面 Agent 调用另一台电脑 | NekoPapa 选择可信节点与所需能力 → 用户授权 → 目标设备执行受控操作 → 返回结果 |
| 工作区迁移 | 选择项目片段 → 导出 Bundle → NekoLattice Core 传输 → 目标应用预览与导入 |
| 人工与 Agent 协作 | 用户在 NekoLattice 确认文件与操作 → Agent 观察动作结果 → 根据真实反馈继续任务 |

```mermaid
sequenceDiagram
    participant A as NekoBuddy / NekoPapa
    participant B as 接入层
    participant L as NekoLattice Core
    participant D as 可信目标设备
    A->>B: 提交任务 / 资料请求
    B->>B: 能力检查与授权（规划）
    B->>L: 操作消息或 Bundle
    L->>D: 认证会话与传输
    D->>D: 受控执行（规划）
    D-->>L: 进度 / 结果 / 错误（规划）
    L-->>B: 返回状态
    B-->>A: 展示结果或继续任务
```

现有资料传输、Bundle 和远程工作区是这个闭环的基础，尚不具备完整的跨产品任务调度能力。

## 平台支持

| 平台 | 产品入口 | 当前状态 |
| --- | --- | --- |
| macOS Apple Silicon / Intel | NekoLattice 桌面端 | 已提供 DMG |
| Windows 10 / 11 x64 | NekoLattice 桌面端 | 已提供 NSIS 安装包 |
| Linux / 无 UI 环境 | Rust sidecar CLI | 可从源码构建；无正式 Linux 桌面安装包 |
| Android / iOS / HarmonyOS 等移动平台 | NekoBuddy（规划） | 具体平台接入范围以实际实现为准 |
| NAS / 其他 Agent 节点 | 通用协议与适配层（规划） | 未完成产品接入 |

NekoLattice 不是 AirDrop、Quick Share 或 LocalSend 的原生互操作实现，当前互传要求对端运行兼容 NekoLattice Core 的客户端或 CLI。

## 下载与安装

**唯一官方安装包渠道：[GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases)。** 当前已发布版本（旧品牌 NekoDrop）[v0.1.1](https://github.com/Hisakazu333/NekoLattice/releases/tag/v0.1.1)：

| 文件 | 适用设备 |
| --- | --- |
| `NekoDrop_0.1.1_aarch64.dmg` | Apple Silicon Mac |
| `NekoDrop_0.1.1_x64.dmg` | Intel Mac |
| `NekoDrop_0.1.1_x64-setup.exe` | Windows x64 |

目前官方安装包未签名，应用内仅提示更新，不自动下载或安装。下载安装前核对 Release 内的 `SHA256SUMS.txt`；如来源或校验不符、系统报告恶意软件，请勿运行。

macOS：

```bash
shasum -a 256 NekoDrop_0.1.1_aarch64.dmg
```

Windows：

```powershell
Get-FileHash .\NekoDrop_0.1.1_x64-setup.exe -Algorithm SHA256
```

### 快速开始

1. 两台电脑打开 NekoLattice，确认接收目录和网络访问权限。
2. 在设备列表发现对方并配对；或使用接收端连接码、IP:端口。
3. 选择文件、文件夹或文本，拖到目标设备或点击发送。
4. 接收方确认，等待传输及完整性校验结束。可信自动接收仅在认证会话、公钥匹配时生效。
5. 不同网络时，在接收端设置中选择跨网收件模式并分享 iroh 连接码。

设备发现失败时，检查 Windows 专用网络、macOS 本地网络权限、VPN/虚拟网卡、路由器设备隔离和 mDNS；随后尝试连接码。

### 性能与实测

支持大目录、断点续传、流式解密和传输限速。不同设备、磁盘、网络环境下的吞吐不同；本仓库尚无足够完整、可复现的跨平台实机测速记录供 README 给出统一峰值速度。欢迎按 [实机测试矩阵](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) 提交测试记录，注明版本、平台、文件规模、网络、吞吐与校验结果。

## 技术路线

| 阶段 | 目标 | 当前进度 / 下一步 |
| --- | --- | --- |
| 1. 可信设备通信 | 身份、配对、会话、发现、可靠传输 | 主线已接入；收窄明文兼容、完善密钥存储与网络实测 |
| 2. 通用数据交换 | 文件、文本、Bundle、导入与回滚 | 基础已接入；完善版本兼容、真实应用 Adapter |
| 3. Agent 操作层 | 远程文件、命令、工具、权限、结果 | 远程工作区实验中；下一步隔离文件/终端权限、操作级批准和审计、超时/取消 |
| 4. NekoPapa 桌面接入 | Agent 使用通用传输与可信操作接口 | 规划；先实现一个真实可验收的跨设备任务闭环 |
| 5. NekoBuddy 移动接入 | 移动端发现、配对、资料交换、任务接续 | 规划；遵守各移动平台的应用沙箱与系统授权 |
| 6. 跨设备协作 | 能力发现、任务分发、状态恢复、统一 SDK / MCP 接入 | 规划；不以任意远程命令替代受控的 Agent 操作协议 |

发布安全与以上阶段并行推进：GitHub Artifact Attestations、Windows Authenticode 签名、macOS Developer ID 签名及公证、签名更新、官方产品网站和统一下载入口。目前尚未交付这些发布安全改进；具体见 [安全事件 #270](https://github.com/Hisakazu333/NekoLattice/issues/270)。

[详细路线图](docs/product/ROADMAP.md)

## 开发与文档

```bash
npm ci
npm run build
cargo test --workspace
npm run tauri dev
```

无界面 CLI：

```bash
cargo run -p nekodrop-sidecar -- --help
```

CLI 提供 `plan`、`receive`、`receive-iroh`、`send`、`text`。CLI 的 iroh 接收不处理配对，仅建议在受控环境使用。桌面功能应在 Tauri 宿主及真实设备上验收，不能仅用 Vite 浏览器预览代替。

| 文档 | 内容 |
| --- | --- |
| [产品定义](docs/product/PRODUCT.md) | 产品职责、目标用户、现有与未来边界 |
| [当前状态](docs/product/STATUS.md) | 实现事实及限制 |
| [路线图](docs/product/ROADMAP.md) | 分阶段技术目标 |
| [长期愿景](docs/product/VISION.md) | 个人分布式计算环境与技术探索 |
| [架构](docs/dev/ARCHITECTURE.md) · [模块](docs/dev/MODULES.md) | 分层、Rust crate 与调用关系 |
| [协议](docs/dev/PROTOCOL.md) · [安全](docs/dev/SECURITY.md) | 消息、会话、身份、信任和安全边界 |
| [Bundle](docs/dev/BUNDLE_SPEC.md) · [Adapter](docs/dev/ADAPTER_SPEC.md) | 应用数据交换与接入契约 |
| [开发指南](docs/dev/DEVELOPMENT.md) | 环境、构建、打包及测试 |
| [测试矩阵](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) | 实机互传与发布验收 |
| [品牌迁移](docs/dev/BRAND_MIGRATION.md) | 新品牌、历史兼容与发布验收 |
| [更新日志](CHANGELOG.md) · [文档索引](docs/README.md) | 版本变更与完整文档 |

macOS 打包：`./scripts/package-desktop.sh --dmg`；Windows 打包：`npm run package:windows -- -Bundles nsis`。

## 安全、隐私与贡献

NekoLattice 不要求云盘账号，不在中心服务器保存用户传输文件；启用公共中继时须接受连接元数据可见这一边界。设备身份私钥的 OS Keychain / Credential Manager 存储、密钥轮换仍待完善。

发现缺陷请提交 [Issues](https://github.com/Hisakazu333/NekoLattice/issues)，提供版本、操作系统、复现步骤和脱敏日志；不要上传私钥、令牌或未经脱敏的个人数据。涉及未公开安全漏洞时，优先联系维护者，避免公开可直接利用的细节。

### 参与开源贡献 / Contributing

NekoLattice 欢迎公开 Issue、Fork 和 Pull Request，也欢迎长期参与协议、网络、Rust 系统工程、跨设备应用与测试的开发者。参与为自愿、无薪的开源合作，不要求全职，不授予核心仓库写入或发布权限。

- 从 [good first issue](https://github.com/Hisakazu333/NekoLattice/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22) 或 [help wanted](https://github.com/Hisakazu333/NekoLattice/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22help%20wanted%22) 选择任务；较大的设计先开 Issue 讨论。
- Fork 仓库，从上游 `develop` 创建主题分支，向 `develop` 提交 PR。请先读 [贡献指南](CONTRIBUTING.zh-CN.md) 与 [工程约定](AGENTS.md)。
- 所有上游 PR 的最终合并、版本发布及权限管理仅由仓库所有者 [@Hisakazu333](https://github.com/Hisakazu333) 负责。参见 [治理规则](GOVERNANCE.md)；安全问题按 [安全报告流程](SECURITY.md) 私下提交。

External contributions are welcome via forks and pull requests to `develop`. This is voluntary, unpaid open-source collaboration. Only the repository owner, @Hisakazu333, may merge upstream pull requests or publish official releases.

## 许可

[Apache License 2.0](LICENSE)。第三方组件保留各自授权，见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

NekoLattice（原 NekoDrop）为独立项目，与其他同名项目或未经授权的下载网站无隶属或官方认可关系。NekoPapa、NekoBuddy 等上层产品的授权与发布政策各自独立，不因共享 NekoLattice Core 通信技术而自动适用本仓库的许可证。

[![Star History Chart](https://api.star-history.com/svg?repos=Hisakazu333/NekoLattice&type=Date)](https://star-history.com/#Hisakazu333/NekoLattice&Date)

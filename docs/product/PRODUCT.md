# NekoLattice Product Definition

原 NekoDrop 桌面产品称 NekoLattice；原 NekoLink 技术底座称 NekoLattice Core，对外通信协议称 NekoLattice Protocol。现有内部兼容标识保留。

## 产品定位

NekoLattice 是面向人和 AI Agent 的跨设备通信、数据传输与远程操作桌面产品。它是 NekoLattice Core 通用通信技术底座的独立实现，同时为 NekoPapa（桌面 AI Agent）和 NekoBuddy（移动端 AI 学习与陪伴）后续的设备协作提供基础。

| 组件 | 职责 |
| --- | --- |
| NekoLattice Core | 应用无关的设备身份、可信配对、认证会话、传输、Bundle 和操作契约 |
| NekoLattice | 桌面文件传输、设备管理、远程工作区与本机接入 |
| NekoPapa | Agent 任务理解、规划、工具使用与桌面执行；规划接入通用通信底座 |
| NekoBuddy | 移动端学习与陪伴、个人设备入口；规划接入通用通信底座 |

共享协议与接入方式，不共享上层产品的业务数据库或默认授权。真实跨产品接入尚未完成，详见 [当前状态](STATUS.md)。

## 目标用户与任务

- 同时使用 Mac 和 Windows 的个人、学生和开发者：传输文件、文件夹、文本、素材和构建产物。
- 多设备用户：在确认可信设备后访问远程工作区、管理文件与恢复传输。
- Agent 与应用开发者：通过 Bundle 和 Local Bridge 接入设备、资料和动作状态。
- 后续 NekoPapa / NekoBuddy 用户：经授权迁移上下文、协作任务、接收执行结果。

## 产品原则

- Local first：局域网不要求云盘账号，跨网收件可选。
- Explicit trust：认证身份与能力授权分离；远程工作区默认关闭，由目标端开启并选择共享文件夹，远程终端单独开启；按文件夹授权与目标端确认是后续目标（#297）。
- Application neutral：协议不绑定特定 Agent、模型或应用数据库。
- Recoverable：传输可重试、续传；导入有计划、冲突策略和凭据。
- Observable：状态、校验结果、失败原因可见；不可用能力明确返回限制。
- User control：敏感资料必须显式授权，默认不交换凭据和私钥。

## 当前范围与未来边界

现有桌面传输仍是独立可用的产品主线；远程工作区属于实验功能，Bundle / Bridge 已有部分实现。NekoPapa 桌面与 NekoBuddy 移动接入、通用 Agent 任务协议、SDK / MCP 属于规划。

不做云盘式中心文件存储，不把本仓库变成模型推理服务或通用聊天产品，也不默认允许静默远程执行、同步全部应用配置或凭据。

## 桌面 MVP 体验（既有主线）

### First Launch

- app asks for device name
- app asks for receive folder
- app starts local discovery
- app shows this computer's local status

### Device Discovery

- nearby devices appear automatically
- each device shows name, platform, online state, and trust state
- untrusted devices require pairing before receiving files

### Pairing

- sender starts pairing
- receiver sees a confirmation dialog with device name and short code
- both sides store trusted device keys after confirmation

### Sending

- user drags files or folders onto a trusted device
- receiver confirms the incoming transfer unless auto-accept is enabled for the trusted device
- sender and receiver both show progress
- completed file is verified by checksum

### Receiving

- incoming transfer dialog shows sender, file count, total size, and destination folder
- user can accept, decline, or change destination
- after completion, user can reveal in Finder or Explorer

## Main Pages

### Home

Purpose: fast sending.

Content:

- big drop zone
- nearby trusted devices
- current network state
- quick actions: choose files, choose folder, send clipboard

### Devices

Purpose: discovery and trust management.

Content:

- nearby devices
- trusted devices
- pending pairing requests
- device details
- forget device

### Transfers

Purpose: observe active and past transfers.

Content:

- active transfers
- completed transfers
- failed transfers
- retry and resume
- reveal received files

### Settings

Purpose: local app behavior.

Content:

- device name
- receive folder
- tray/background mode
- launch at login
- receive confirmation behavior
- discovery toggle
- trusted device defaults

# NekoLattice Roadmap

这份路线图只写接下来怎么走。真实完成状态以 [STATUS.md](STATUS.md) 为准。

## 统一产品技术路线（2026-12-08）

NekoLattice Core 是共享的应用层通信技术；NekoLattice 是独立的桌面传输和远程工作区实现，NekoPapa 是桌面 AI Agent 上层产品，NekoBuddy 是移动端入口。NekoPapa 与 NekoBuddy 后续复用同一设备身份、配对、Transport、Bundle 及操作协议，不另造互传栈。当前真实产品接入尚未完成。

| 阶段 | 当前基础 | 交付目标 |
| --- | --- | --- |
| 可信通信 | TCP / iroh、Ed25519 身份、认证加密、可恢复传输 | 收窄明文兼容，系统安全存储与密钥轮换，真实网络验收 |
| 数据交换 | Bundle、staging、导入凭据、Local Bridge | 真实应用 Adapter、版本与冲突处理、导入事务与撤回 |
| Agent 操作 | 实验远程工作区、AgentCommand / AgentResult | 独立操作授权、最小权限、批准、隔离、审计、超时/取消及可信结果；不能把配对等同于正式 Agent 执行授权 |
| NekoPapa | 共享桌面技术基础 | 完成首个端到端 Agent 跨设备任务：请求、授权、执行、结果、失败恢复 |
| NekoBuddy | 通用协议与资料包规范 | 移动端发现、配对与传输；通过系统授权接续桌面任务，遵守平台沙箱 |
| 协作网络 | 现有 transport 抽象和动作状态 | 节点能力协商、任务生命周期、SDK / MCP 接入、自建中继与移动网络适配 |

并行建设可信发布：构建来源证明、Windows 代码签名、macOS 签名及公证、签名更新和官方产品下载入口。当前尚未完成。已发布安装包与当前源码能力以 Release 和 [STATUS.md](STATUS.md) 分别为准。

下文保留既有技术里程碑及实现细节；涉及未接入的 Agent command，指通用上层 Agent 任务协议，不否定已有实验远程工作区控制帧。

## 当前阶段

NekoLattice 已经有一个可用的 macOS / Windows 桌面互传主线：

- 局域网 TCP 文件和文件夹传输
- mDNS / DNS-SD 自动发现
- 连接码兜底
- 可信设备配对
- 接收确认
- SHA-256 校验
- 传输进度、速度、ETA、当前文件
- 发送/接收取消
- partial/resume 基础
- 失败历史、继续发送、重试、备用码入口
- 大目录 offer 支持
- 桌面端状态刷新减负
- macOS DMG 和 Windows 安装包打包脚本

这个阶段的目标不是继续堆 UI，而是把 NekoLattice Core 的安全会话和后续上层数据传输能力接稳。

## 已完成：Encrypted Session Desktop Wiring

目标：让桌面真实传输主线开始使用 NekoLattice Core 加密控制消息。

已经接入：

- 保持当前 TCP 文件传输主线可用。
- 在发送端建立 `session.hello`。
- 在接收端返回并校验 `session.ready`。
- 基于 X25519 shared secret 和 HKDF 派生 session key material。
- 让 `file.offer`、`file.accept`、`file.decline` 走 encrypted `session.control`。
- 给 offer / decision 控制消息读取路径接入 replay window。

已经接入：

- encrypted session 发送/接收路径的文件 payload 已切成加密 file frames。
- file frame AAD 绑定 transfer_id、manifest_path、offset 和 plain_size。
- encrypted session resume 仍按 partial offset 补传剩余 payload。
- 桌面主线已经交换并验签 `session.identity`。
- 可信设备的 authenticated session 会钉到记录里的长期 public key。

仍未完成：

- legacy plain file stream 的迁移或拒绝策略继续收口
- key rotation、OS keychain / credential-manager 存储和跨平台身份策略
- 自建 relay server（n0 公共中继已随 iroh transport 接入）
- Agent command
- 真实上层应用自动导出 / 导入 skills、session、workspace
- 手机端互通

## 已完成：Encrypted File Stream 接收端 streaming 解密

目标：把加密文件流从“整文件解密后写入”改成适合大文件长期使用的接收路径。

已经接入：

- 接收端改成 streaming 解密，不再为单文件完整 payload 分配内存。
- storage 按普通 reader 写入文件，network 层按需读取和解密 encrypted file frames。
- encrypted frame 的 path、offset、AAD 篡改仍会失败。
- encrypted file frame 已补齐接收路径的乱序、重放、截断和超长 chunk 测试。

后续范围：

- 明确 legacy plain file stream 的兼容策略和迁移策略。
- checksum 继续作为落盘后的完整性校验。

## 已完成：Session Identity Binding 桌面主线

目标：把 encrypted session 从“ephemeral 会话加密”推进到“可绑定长期设备身份”的路径。

已经接入：

- `nekolink-protocol` 可以从 verified handshake 生成 initiator / responder identity binding。
- binding 的 canonical payload hash 绑定 session_id、设备 ID、fingerprint、session ephemeral key 和 handshake_hash。
- 桌面端持久化 Ed25519 signing seed。
- `session.ready` 后交换 signed `session.identity`。
- 验签失败或可信设备 public key 不匹配会拒绝 session。
- device_identity 跨版本迁移和异常路径测试已覆盖。

后续范围：

- key rotation 和撤销策略。
- macOS Keychain / Windows Credential Manager 或 DPAPI。
- legacy plain 兼容路径继续收窄。

完成标准：

- 控制消息和文件内容都不再依赖明文局域网信任。
- 失败恢复、取消和历史记录行为不倒退。

## 随后：NekoLattice Bundle

目标：给上层数据传输建立统一包格式，不把 skills、session、agent profile 当作普通散文件乱传。

规格文档：[BUNDLE_SPEC.md](../dev/BUNDLE_SPEC.md)。当前已有协议模型、校验、staging、手动创建、收到后查看、删除、过期清理、导入计划、冲突策略、导入到 NekoLattice 本机导入区和保守撤回。通用 adapter 样例已经覆盖导出、local bridge 请求、adapter-owned 目标导入和 adapter 私有 receipt 撤回；真实上层应用 adapter 还没有接入。

候选包类型：

- `skill`
- `session`
- `workspace`
- `agent_profile`
- `config_snapshot`

包结构方向：

```text
bundle.json
files/
checksums.json
permissions.json
```

`bundle.json` 至少应包含：

- bundle id
- bundle type
- schema version
- source app
- created_at
- sender device identity
- file list
- total bytes
- compatibility hints

完成标准：

- 可以用现有 NekoLattice/NekoLattice Core 通道发送一个 bundle。
- 接收端能预览、校验、拒绝、保存。
- local bridge 能授权请求发送、导入和查询动作结果。
- 导入行为必须由上层应用显式触发，不能收到就自动改本机配置。

## 随后：本机 Local Bridge

目标：让本机应用通过受控服务调用 NekoLattice Core，而不是每个应用都自己实现网络协议。

方向：

```text
local application
  -> local bridge API
  -> NekoLattice Core session
  -> paired device
```

本阶段要解决：

- 当前优先做真实上层 application adapter，其次收紧 bridge event stream 和 adapter transaction / migration contract
- 更完整的事件订阅，不只依赖短等待轮询
- 本机接入 UI 对待授权、待执行和失败原因的展示
- 真实上层应用 adapter，让应用按通用样例导出、发送、接收、导入和回滚
- 导入到第三方应用后的事务、冲突和回滚契约

不做：

- 本机应用绕过 NekoLattice Core 直接连对方设备
- 未确认自动导入 session / skills
- 把 token、密钥或隐私文件默认纳入同步

## transport：iroh / Relay / P2P

iroh 已作为第二 transport 接入 `nekodrop-network` 的 transport 抽象（[iroh_transport.rs](../../crates/nekodrop-network/src/iroh_transport.rs)，基于 iroh 1.3.0）。接入方式是桥接而不是替换：iroh 双向流桥接为同步 TcpStream，TCP 仍是局域网默认主线，上层协议栈原样复用。

已经接入：

- transport 抽象按 `TransportKind` 分发 TCP / iroh，`Endpoint` 支持 iroh node id、relay url 和直连地址列表。
- 接收端两种模式：纯直连（QUIC + NAT 穿透，禁中继）和 n0 公共中继（仅转发密文，连接元数据对中继可见）。
- 桌面收件按设置 `off` / `direct` / `relay` 启动 iroh 收件，并生成独立的 `transport=iroh` 连接码，与 TCP 收件共用同一入站处理体。
- sidecar 提供 `receive-iroh`（不做配对确认，仅建议受控环境使用）。
- iroh 全链路已有 service 层 e2e 测试（连接码 → 发送 → 接收落盘 + SHA-256 校验）。

仍未完成：

- device_id 与 iroh node id 的显式绑定：当前 iroh node id 只用于传输寻址，身份校验仍走既有 session identity 栈。
- 自建 relay server：relay 模式当前依赖 n0 公共中继。
- 更多真实 NAT / 网络环境下的实机验证和跨网收件体验收口。
- iroh 之外的独立 P2P transport。

完成标准：

- 同一套 NekoLattice Core session 和 bundle 能跑在 TCP 或 iroh 上。
- 上层 NekoLattice / NekoPapa / NekoBuddy 不依赖具体 transport 细节。
- iroh 失败时能回退到明确错误或 TCP / 连接码路径。

## 暂不进入范围

- 云盘式文件存储
- 账号系统
- 默认跨公网 relay
- 自动同步用户全部配置
- 自动执行远端 Agent 指令
- 未加密 session 的 skills/session 传输
- 未确认导入的 session / skills / agent profile

## 文档维护

- 新功能合并后先更新 [STATUS.md](STATUS.md)。
- 路线图只能写阶段目标和边界。
- README 只写用户能理解的能力和方向。
- 协议细节写入 [PROTOCOL.md](../dev/PROTOCOL.md)。
- 安全边界写入 [SECURITY.md](../dev/SECURITY.md)。

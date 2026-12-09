# NekoLattice

<p align="center">
  <img src="docs/assets/nekolattice-logo.webp" alt="NekoLattice" width="420" />
</p>

**Languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

**Open-source infrastructure for cross-device communication and personal distributed computing, for people and AI agents.**

Transfer files, folders, text and structured bundles directly between macOS and Windows. Access remote workspaces, edit files and use a terminal on trusted devices. Discover peers on the LAN; optionally use iroh / QUIC direct connections or relays across networks, without a cloud drive.

NekoLattice is the standalone desktop implementation of **NekoLattice Core**, a shared communication foundation also intended for NekoPapa (desktop AI agent) and NekoBuddy (mobile AI learning and companionship). They share device identities, transport, secure sessions and operation contracts rather than building three incompatible stacks.

[![CI](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Hisakazu333/NekoLattice)](https://github.com/Hisakazu333/NekoLattice/releases)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)](#platforms)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

[Download](#download-and-installation) · [Capabilities](#capabilities) · [Architecture](#architecture) · [Agent integration](#agent-and-application-integration) · [Vision](#vision-personal-computing-fabric) · [Roadmap](#roadmap) · [Development](#development-and-documentation) · [Contribute](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

> **Renaming:** Formerly NekoDrop; the NekoLink communication foundation is now NekoLattice Core / Protocol. The brand change does not change existing wire formats or device identities. The published v0.1.1 installers retain their old names. The repository has been renamed to [Hisakazu333/NekoLattice](https://github.com/Hisakazu333/NekoLattice); history and contributions remain intact. See [migration notes](docs/dev/BRAND_MIGRATION.md).

> [!CAUTION]
> **Security notice (2026-12-08).** `neko-drop[.]com` is not an official distribution channel. [Issue #270](https://github.com/Hisakazu333/NekoLattice/issues/270) reports suspected impersonation and an unverified Windows installer. Do not download or run files from that site, bypass SmartScreen, or grant administrator privileges to those files.
>
> Download only from [GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) and check the corresponding `SHA256SUMS.txt`. If you have already run a suspicious installer, stop using it, disconnect from the network and investigate the device.

## One foundation, three products

| Product / technology | Responsibility | Integration status |
| --- | --- | --- |
| **NekoLattice Core / Protocol** | Device identity, pairing, encrypted sessions, transport, bundles and operation messages | Protocol and core transport used by NekoLattice |
| **NekoLattice** | Desktop transfer, device management, remote workspace and local application integration | Desktop transfer implemented; remote workspace experimental |
| **NekoPapa** | Desktop AI agent: task understanding, planning, tool calls and execution | Planned use of the shared foundation; actual product integration not complete |
| **NekoBuddy** | Mobile AI learning and companionship: mobile interaction and task collaboration | Planned use of shared transport; mobile interoperability not implemented |

NekoLattice is independent of any model, agent framework or private application data format. Other applications may integrate through adapters and the Local Bridge. Model inference, task planning, learning and companionship remain the responsibility of upper-layer products, not NekoLattice Core.

## Capabilities

| Capability | Current implementation | Status |
| --- | --- | --- |
| File and folder transfer | Multiple files, directory manifests, drag and drop, acceptance, SHA-256 | Implemented |
| Quick text transfer | Send text; optional clipboard copy on receipt | Implemented |
| Nearby discovery | mDNS / DNS-SD; connection code or IP:port fallback | Implemented |
| Cross-network transport | iroh / QUIC NAT traversal; optional n0 public relay | Cross-network receiving implemented |
| Trusted device network | Persistent identity, pairing, pinned public key, trusted auto-accept | Implemented |
| Reliable transfers | Persistent send queue, rate limits, cancel, pause/resume, offset resume, retries and history | Implemented |
| Remote workspace | Browse, create, edit, rename and delete files; target shell | Experimental, LAN only |
| NekoLattice Bundle | Package, verify, stage, import and roll back session / skill / workspace / agent profile / config snapshot | Partial |
| Local Bridge | Local authorization, bundle send/import/rollback, status and event polling | Partial |
| Headless CLI | Transfer planning, send, receive, text | Implemented |
| Cross-device agent tasks | Capability discovery, authorized tasks, progress, results, cancellation | Planned; not the current remote shell |
| NekoLattice MCP | Controlled remote capability discovery, delegation and results for third-party MCP clients | Planned; no available MCP server |
| NekoPapa / NekoBuddy interoperability | Tasks, artifacts and context handoff | Planned |

See [STATUS.md](docs/product/STATUS.md) for actual scope, limitations and verification. Source-tree capabilities are not necessarily included in the v0.1.1 binaries.

### More than file transfer

- **Data channel:** documents, logs, source code, build artifacts, assets and structured task data.
- **Operation channel:** remote filesystem and terminal on trusted devices; future scoped agent tool calls.
- **Context channel:** verifiable bundles for sessions, skills and workspace fragments without sharing a database.
- **Result channel:** observable transfer, import and operation outcomes; future unified task progress, recovery and results.

## Vision: Personal Computing Fabric

The long-term goal is to turn a user's own devices into a personal distributed computing environment. People and agents can use files, applications, computation, hardware and work state across devices subject to permissions.

| Research direction | Example |
| --- | --- |
| Unified workspace and virtual filesystem | Access projects, assets and file versions on other devices on demand |
| Distributed search | Search documents, code and knowledge bases on-device and return only authorized results |
| Application capabilities | Invoke specialized software, conversion tools or build environments on another computer |
| Hardware and compute | Delegate inference, rendering or builds to suitable devices; access storage and peripherals |
| Cross-device automation | File changes, downloads or device events trigger authorized actions |
| Handoff and environment migration | Resume a task or context on a phone or another computer |
| Personal data vault | Encrypted backups, versioning, recovery verification and recovery after device loss |
| Capability plugins | Expose application and hardware features through standard descriptions and authorization |
| Temporary collaboration | Time-limited access to selected resources, tools and tasks, not the entire device |
| Interaction and state | Authorized notifications, single-application window interaction, device capability and task state |

These are exploration areas, not delivered features or committed schedules. NekoLattice remains a standalone transfer product; NekoPapa and NekoBuddy are upper-layer products, not prerequisites. See [VISION.md](docs/product/VISION.md) and [ROADMAP.md](docs/product/ROADMAP.md).

## Architecture

NekoLattice Core provides common communication semantics. Products connect through adapters; desktop transfer and the experimental remote workspace exercise the protocol.

```mermaid
flowchart TD
    ND["NekoLattice · Transfer / remote workspace"]
    NP["NekoPapa · Desktop agent (planned)"]
    NB["NekoBuddy · Mobile (planned)"]
    APP["Other apps / automation"]
    UI["Tauri 2 / React 19"]
    BR["Local Bridge / Adapter (partial)"]
    SDK["Mobile and agent integration (planned)"]
    ND --> UI
    NP -.-> BR
    NB -.-> SDK
    APP --> BR
    subgraph NL["NekoLattice Core"]
        ID["Identity / trusted pairing"]
        SES["Authenticated encrypted sessions / envelopes / capabilities"]
        DATA["Files / text / bundles"]
        OPS["Remote workspace (experimental) / tasks (planned)"]
        TRANS["Transport abstraction"]
        ID --> SES
        SES --> DATA
        SES --> OPS
        DATA --> TRANS
        OPS --> TRANS
    end
    UI --> ID
    BR --> ID
    SDK -.-> ID
    TRANS --> TCP["mDNS + TCP · LAN"]
    TRANS --> IROH["iroh / QUIC · cross-network"]
    IROH --> DIRECT["Direct NAT traversal"]
    IROH --> RELAY["Optional n0 public relay"]
```

Solid lines represent existing modules or paths; dashed lines indicate planned integration. The remote workspace currently uses TCP only. Shared transport in the target architecture does not imply that remote operations already support iroh.

### Stack and module boundaries

| Layer | Implementation | Responsibility |
| --- | --- | --- |
| Desktop | Tauri 2, React 19, TypeScript, Vite, Tailwind CSS | Devices, sending, inbox, history, remote workspace |
| Local integration | Local Bridge, Adapter, Rust sidecar | Calls, authorization, action state, headless transfer |
| Protocol | `nekolink-protocol` | Envelopes, capabilities, identity, sessions, bundle and bridge contracts |
| Domain | `nekodrop-core` | Devices, pairing, transfers, configuration |
| Network | `nekodrop-network` | mDNS / DNS-SD, TCP, iroh, control and file frames |
| Orchestration | `nekodrop-service` | Plans, send/receive flows, rate limits, text staging |
| Storage | `nekodrop-storage` | Writes, verification, resume, history, bundle staging/import |
| Remote execution | `remote_access` in Tauri Rust host | Experimental remote filesystem and shell |

Design principles: application-independent messages, replaceable transports, explicit capabilities and permissions, observable state, receiver control. See [architecture](docs/dev/ARCHITECTURE.md) and [modules](docs/dev/MODULES.md). Internal identifiers retain legacy names for compatibility.

### Network modes

| Mode | Scope | Notes |
| --- | --- | --- |
| LAN TCP | Default | mDNS discovery; code or IP:port fallback |
| iroh `direct` | Cross-network file transfer | QUIC NAT traversal without public relays; restrictive NAT may fail |
| iroh `relay` | When direct transfer is restricted | Optional n0 public relay forwards ciphertext; connection metadata is visible to the relay |
| iroh `off` | Default setting | Cross-network receiving disabled; LAN unaffected |
| Self-hosted relay / mobile transport | Planned | Not currently integrated |

The transport establishes connections. The application layer handles identities, sessions, files and bundles consistently across transports.

### Identity and encryption

- Stable device ID, long-term Ed25519 public key and fingerprint; pairing establishes trust.
- X25519 key agreement, HKDF-SHA256 session keys, signed identity binding, AEAD-encrypted control messages and file frames.
- Trusted sessions check the saved long-term public key; control messages use a replay window, and file frames bind transfer ID, path and offset.
- SHA-256 file integrity checks; partial files resume by offset using `.nekodrop-part`.
- History distinguishes authenticated encryption, ordinary encryption and legacy plaintext. Legacy plaintext is limited to manual receipt of ordinary files; it conveys neither trusted identity nor sensitive bundle import rights.

See [protocol](docs/dev/PROTOCOL.md) and [security model](docs/dev/SECURITY.md).

## Agent and application integration

### Bundles

| Type | Content | Application responsibility |
| --- | --- | --- |
| `session` | Session summary and continuation data | Verify format and import session |
| `skill` | Skill description, source and assets | Review and install; no automatic execution |
| `workspace` | Explicitly selected workspace fragment | Map paths and resolve conflicts |
| `agent_profile` | Profile, capabilities and non-sensitive preferences | Interpret and merge configuration |
| `config_snapshot` | Non-sensitive configuration snapshot | Migrate versions and restore |

```text
bundle.json       type, version, origin, manifest
files/            payload
checksums.json    integrity checks
permissions.json permissions and import declarations
```

Current flows support staging, validation, import planning, reject/rename/skip conflicts, import receipts and conservative rollback within the local import directory. Sensitive bundles require an authenticated encrypted session to enter staging/import. Upper-layer apps handle their own migrations and transactional rollback. Do not bundle tokens, private keys, account credentials or entire private directories by default.

[Bundle specification](docs/dev/BUNDLE_SPEC.md) · [Five examples](docs/bundle-samples/)

### Local Bridge / Adapter

Local applications can call the loopback-only `POST /bridge/request` endpoint; it is not a public remote-control API.

| Endpoint action | Purpose |
| --- | --- |
| `devices.list` | List devices |
| `bundle.detail` | Inspect bundle/import state |
| `bundle.send` | Request bundle sending |
| `bundle.import` | Import into the local NekoLattice import directory |
| `bundle.rollback` | Request rollback of that import |
| `transfer.status` | Transfer status |
| `events.poll` | Short-wait event polling |
| `actions.results` | Action state and result |

User-confirmed, time-limited and revocable authorization is required. Requests support idempotency keys, queued state and result queries. A generic adapter example covers export, authorization, send, observe, import and rollback; actual NekoPapa / NekoBuddy adapters are not integrated.

[Adapter specification](docs/dev/ADAPTER_SPEC.md) · [Runnable generic example](docs/examples/generic-adapter/)

### Remote workspace (experimental)

Paired devices can use authenticated encrypted `AgentCommand` / `AgentResult` messages to browse and manipulate remote files or start the target system's default shell.

> [!IMPORTANT]
> Remote workspace is off by default. The target computer only listens on TCP port 45822 after its user turns it on in Settings and chooses a shared folder with their own folder picker; pairing alone grants no access, and the controller cannot choose or see other paths. Text editing is limited to 256 KiB. The remote terminal is a separate switch: it runs with the target user's privileges, without per-command approval and without the shared-folder constraint. Turn it on only for fully trusted devices; never expose this port to the public internet.
>
> The shell uses stdin/stdout pipes, not a PTY; full-screen programs such as vim and top and terminal resizing are not supported. Remote control over iroh is not integrated. Fine-grained permissions, isolation and operation auditing are prerequisites for formal agent integration.

### NekoLattice MCP (planned)

A free, open-source, locally running MCP server is planned so third-party MCP-capable agents can call explicitly registered and authorized tools, resources and agents on paired devices. NekoLattice Core supplies identity, authenticated sessions and transport. MCP is an integration layer, not a replacement for remote permissions, task execution or isolation.

```mermaid
flowchart LR
    A["Third-party MCP client"] -.-> M["NekoLattice MCP (planned)"]
    M -.-> P["Discovery / permissions / tasks (planned)"]
    P -.-> C["NekoLattice Core"]
    C -.-> B["Agent / tools on trusted device (planned)"]
```

First candidate workflow: discover trusted devices and registered agents → authorize a task → execute remotely → query progress, cancel or receive results. No unrestricted shell by default and no implicit execution permission from pairing alone. A free MCP server does not make third-party model APIs, device operation or relays free. No MCP server or installation command is available today.

### Future cross-device agent scenarios

| Scenario | Target workflow (planned) |
| --- | --- |
| Continue a computer task on mobile | NekoBuddy obtains authorized summary/artifacts → NekoPapa resumes → progress and results |
| Desktop agent uses another computer | NekoPapa selects trusted node/capability → user authorizes → controlled execution → result |
| Workspace migration | Select project fragment → export bundle → NekoLattice Core transfer → preview/import in target app |
| Human and agent collaboration | User confirms files and operations in NekoLattice → agent observes actual outcomes → continues task |

```mermaid
sequenceDiagram
    participant A as NekoBuddy / NekoPapa
    participant B as Integration
    participant L as NekoLattice Core
    participant D as Trusted device
    A->>B: Task / artifact request
    B->>B: Capability check and authorization (planned)
    B->>L: Operation message or bundle
    L->>D: Authenticated session and transfer
    D->>D: Controlled execution (planned)
    D-->>L: Progress / result / error (planned)
    L-->>B: Return state
    B-->>A: Show result or continue
```

Existing transfer, bundles and remote workspace are foundations, not a complete cross-product task scheduler.

## Platforms

| Platform | Entry point | Status |
| --- | --- | --- |
| macOS Apple Silicon / Intel | Desktop | DMG available |
| Windows 10 / 11 x64 | Desktop | NSIS installer available |
| Linux / headless | Rust sidecar | Build from source; no official Linux desktop installer |
| Android / iOS / HarmonyOS | NekoBuddy (planned) | Actual support depends on implementation |
| NAS / other agent nodes | Protocol / adapter (planned) | No product integration yet |

Not a native AirDrop, Quick Share or LocalSend implementation. Transfers require a compatible client or CLI on the peer.

## Download and installation

**Official installers: [GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) only.** Published version [v0.1.1](https://github.com/Hisakazu333/NekoLattice/releases/tag/v0.1.1) retains the former NekoDrop brand.

| File | Platform |
| --- | --- |
| `NekoDrop_0.1.1_aarch64.dmg` | Apple Silicon Mac |
| `NekoDrop_0.1.1_x64.dmg` | Intel Mac |
| `NekoDrop_0.1.1_x64-setup.exe` | Windows x64 |

Installers are currently unsigned. In-app updates only notify; they do not download or install automatically. Verify against `SHA256SUMS.txt`. Do not run files if their source or checksum differs or malware is reported.

macOS:

```bash
shasum -a 256 NekoDrop_0.1.1_aarch64.dmg
```

Windows:

```powershell
Get-FileHash .\NekoDrop_0.1.1_x64-setup.exe -Algorithm SHA256
```

### Quick start

1. Open the app on both computers; check receiving directory and network permissions.
2. Discover and pair the peer, or use its connection code / IP:port.
3. Select files, folders or text; drag onto the target or send.
4. Accept on the receiver and wait for transfer and integrity verification. Trusted auto-accept requires an authenticated session and matching public key.
5. Across networks, enable the desired cross-network receive mode on the receiver and share its iroh code.

If discovery fails, check Windows private network permissions, macOS local network access, VPN/virtual adapters, router isolation and mDNS; try the connection code.

### Performance

Large directories, offset resume, streaming decryption and rate limiting are supported. Throughput varies by device, disk and network. There is no sufficiently comprehensive reproducible cross-platform benchmark to claim a universal peak. Submit results using the [test matrix](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md), including version, platform, file size, network, throughput and checksum.

## Roadmap

| Phase | Goal | Status / next step |
| --- | --- | --- |
| 1. Trusted communication | Identity, pairing, sessions, discovery, transfer | Implemented; narrow plaintext compatibility, improve key storage and real-network testing |
| 2. General data exchange | Files, text, bundles, import and rollback | Foundation implemented; compatibility and real adapters |
| 3. Agent operation layer | Remote files, commands, tools, permissions, results | Experimental remote workspace; isolate permissions, operation approval, audit, timeout/cancel |
| 4. NekoPapa desktop | Use shared transport and trusted operations | Planned; first end-to-end task |
| 5. NekoBuddy mobile | Discovery, pairing, artifacts and handoff | Planned; respect mobile sandboxes and OS authorization |
| 6. Cross-device collaboration | Discovery, delegation, recovery, SDK / MCP | Planned; no arbitrary shell in place of controlled operations |

Release security work runs in parallel: GitHub Artifact Attestations, Windows Authenticode, macOS Developer ID signing/notarization, signed updates, official website and unified download entry. None is delivered yet. See [security incident #270](https://github.com/Hisakazu333/NekoLattice/issues/270) and [detailed roadmap](docs/product/ROADMAP.md).

## Development and documentation

```bash
npm ci
npm run build
cargo test --workspace
npm run tauri dev
```

Headless CLI:

```bash
cargo run -p nekodrop-sidecar -- --help
```

Commands: `plan`, `receive`, `receive-iroh`, `send`, `text`. CLI iroh receiving does not handle pairing; use only in controlled environments. Validate desktop features in Tauri and on real devices, not only in a Vite browser preview.

| Documentation | Content |
| --- | --- |
| [Product](docs/product/PRODUCT.md) | Scope and users |
| [Status](docs/product/STATUS.md) | Implementation facts and limitations |
| [Roadmap](docs/product/ROADMAP.md) · [Vision](docs/product/VISION.md) | Goals and exploration |
| [Architecture](docs/dev/ARCHITECTURE.md) · [Modules](docs/dev/MODULES.md) | Layers, crates and calls |
| [Protocol](docs/dev/PROTOCOL.md) · [Security](docs/dev/SECURITY.md) | Messages, sessions, identity and trust |
| [Bundle](docs/dev/BUNDLE_SPEC.md) · [Adapter](docs/dev/ADAPTER_SPEC.md) | Data exchange and integration |
| [Development](docs/dev/DEVELOPMENT.md) · [Test matrix](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) | Build, package and verification |
| [Brand migration](docs/dev/BRAND_MIGRATION.md) | Compatibility and release checks |
| [Changelog](CHANGELOG.md) · [Documentation index](docs/README.md) | Versions and full reference |

macOS packaging: `./scripts/package-desktop.sh --dmg`; Windows packaging: `npm run package:windows -- -Bundles nsis`.

## Security, privacy and contribution

No cloud-drive account or central storage of user transfer files is required. Public relays see connection metadata. OS Keychain / Credential Manager storage for private device keys and key rotation remain unfinished.

Report defects in [Issues](https://github.com/Hisakazu333/NekoLattice/issues), with version, OS, reproduction and sanitized logs. Never upload private keys, tokens or personal data. Report undisclosed vulnerabilities privately using [SECURITY.md](SECURITY.md).

### Contributing

Public issues, forks and pull requests are welcome, including long-term work on protocols, networking, Rust systems, cross-device apps and testing. Participation is voluntary and unpaid, with no fixed hours or upstream write access.

- Choose a [good first issue](https://github.com/Hisakazu333/NekoLattice/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22) or [help wanted](https://github.com/Hisakazu333/NekoLattice/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22help%20wanted%22) task; discuss substantial designs first.
- Fork, branch from upstream `develop` and open a PR targeting `develop`. Read [CONTRIBUTING.md](CONTRIBUTING.md), [中文贡献指南](CONTRIBUTING.zh-CN.md) and [AGENTS.md](AGENTS.md).
- Only the repository owner [@Hisakazu333](https://github.com/Hisakazu333) may merge upstream PRs, publish releases or manage permissions. See [GOVERNANCE.md](GOVERNANCE.md).

## License

[Apache License 2.0](LICENSE). Third-party components retain their licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

NekoLattice (formerly NekoDrop) is an independent project and does not endorse unrelated projects or unauthorized download sites. NekoPapa and NekoBuddy have separate licensing and release policies; sharing NekoLattice Core does not automatically extend this repository's license to them.

[![Star History Chart](https://api.star-history.com/svg?repos=Hisakazu333/NekoLattice&type=Date)](https://star-history.com/#Hisakazu333/NekoLattice&Date)

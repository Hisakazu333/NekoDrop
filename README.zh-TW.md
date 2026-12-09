# NekoLattice

<p align="center">
  <img src="docs/assets/nekolattice-logo.webp" alt="NekoLattice" width="420" />
</p>

**Languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

[![CI](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Hisakazu333/NekoLattice)](https://github.com/Hisakazu333/NekoLattice/releases)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)](docs/product/STATUS.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**面向人與 AI Agent 的開源跨裝置通訊及個人分散式運算基礎設施。**

在 macOS 與 Windows 直接傳送檔案、資料夾、文字及結構化資料包；在可信裝置之間存取實驗性遠端工作區、編輯檔案及使用終端機。區域網路自動探索，跨網路可選 iroh / QUIC 直連或中繼，不需雲端硬碟。

原 NekoDrop 更名為 NekoLattice，原 NekoLink 更名為 NekoLattice Core / Protocol。既有線上格式與裝置身分保留；v0.1.1 安裝檔仍使用舊名。[品牌遷移](docs/dev/BRAND_MIGRATION.md)

> [!CAUTION]
> **安全公告（2026-12-08）：** `neko-drop[.]com` 並非官方發佈管道。[Issue #270](https://github.com/Hisakazu333/NekoLattice/issues/270) 通報疑似冒用名稱及未經驗證的 Windows 安裝檔。請勿下載或執行、繞過 SmartScreen 或授予系統管理員權限。僅從 GitHub Releases 下載並核對 `SHA256SUMS.txt`。若已執行可疑安裝檔，請停止使用、斷開網路並檢查裝置。

## 一套技術，三種產品

NekoLattice Core / Protocol 負責裝置身分、配對、加密工作階段、傳輸、Bundle 及操作訊息。NekoLattice 桌面端已接入核心傳輸，遠端工作區仍在實驗階段。NekoPapa（桌面 AI Agent）與 NekoBuddy（行動 AI 學習及陪伴）規劃共用此底座；實際產品整合、行動互通尚未完成。底座不綁定特定模型、框架或私有資料格式，推論與任務規劃由上層產品負責。

## 核心能力

| 能力 | 現況 |
| --- | --- |
| 檔案、資料夾、文字 | 已整合：多檔案、清單、拖放、接收確認、SHA-256、可選剪貼簿複製 |
| 裝置探索及跨網路 | mDNS / DNS-SD、連線碼 / IP:連接埠、iroh / QUIC NAT 穿透及可選 n0 中繼；跨網路收件已整合 |
| 可信裝置與可靠傳輸 | 長期身分、配對、公鑰綁定、可信自動接收；持久佇列、限速、取消、暫停/繼續、斷點續傳、重試與歷史 |
| 遠端工作區 | 實驗中、僅 LAN：瀏覽、建立、編輯、重新命名、刪除及目標 Shell |
| Bundle / Local Bridge | 部分整合：打包、驗證、暫存、匯入、撤回、授權及狀態/事件查詢 |
| CLI | 已整合：規劃、收發、文字 |
| Agent 任務、MCP、產品互通 | 規劃：能力探索、委託、進度、結果、取消；沒有可用 MCP 服務 |

原始碼狀態不代表 v0.1.1 安裝檔已包含所有功能。[目前狀態](docs/product/STATUS.md)

## 長期願景：Personal Computing Fabric

探索統一工作區、虛擬檔案系統、分散式搜尋、應用能力共享、硬體與算力共享、事件自動化、任務接續與環境遷移、加密個人資料保險庫、能力外掛、限時協作及授權通知/單一視窗互動。資料、操作、上下文及結果通道讓人與 Agent 按權限利用個人裝置資源。不代表已交付或承諾時程；NekoLattice 可獨立使用。[願景](docs/product/VISION.md)

## 架構與安全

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

實線為現有路徑，虛線為規劃。遠端工作區目前僅 TCP，共用 Transport 不代表 iroh 遠端操作已接入。

桌面：Tauri 2、React 19、TypeScript、Vite、Tailwind CSS。Local Bridge、Adapter 及 Rust sidecar 提供本機接入。內部相容名稱：`nekolink-protocol`（信封、身分、工作階段）、`nekodrop-core`（領域模型）、`nekodrop-network`（TCP/iroh、訊框）、`nekodrop-service`（收發編排、限速、文字暫存）、`nekodrop-storage`（寫入、校驗、續傳、歷史、Bundle）、`remote_access`（實驗遠端操作）。

LAN TCP 預設；iroh `direct` 不用公共中繼，嚴格 NAT 可能失敗；`relay` 經 n0 傳送密文但連線中繼資料可見；`off` 預設停用跨網路收件。自建中繼與行動傳輸尚未接入。

Ed25519 長期公鑰與指紋、X25519、HKDF-SHA256、簽章身分綁定、AEAD 訊框及重放視窗；可信工作階段驗證儲存公鑰，檔案訊框綁定傳輸 ID、路徑與偏移。SHA-256 校驗與 `.nekodrop-part` 續傳。舊明文僅普通檔案手動接收，不授予可信身分或敏感 Bundle 匯入權。OS Keychain / Credential Manager 私鑰儲存及金鑰輪替未完成。

## Agent 與應用接入

### Bundle

`session`（摘要與接續）、`skill`（描述、原始碼、資源，審核安裝不自動執行）、`workspace`（選取片段、路徑與衝突）、`agent_profile`（設定、能力、非敏感偏好）、`config_snapshot`（非敏感設定遷移）。支援暫存、校驗、匯入計畫、拒絕覆蓋/重新命名/略過、匯入憑據與本機匯入區保守撤回。敏感 Bundle 需認證加密工作階段；應用負責自身遷移及交易復原。預設不打包私鑰、token、帳號憑據或整個私密目錄。

```text
bundle.json       type, version, origin, manifest
files/            payload
checksums.json    integrity checks
permissions.json permissions and import declarations
```

### Local Bridge / Adapter

`POST /bridge/request` 僅 loopback。工具：`devices.list`、`bundle.detail`、`bundle.send`、`bundle.import`、`bundle.rollback`、`transfer.status`、`events.poll`、`actions.results`。需使用者確認的限時可撤銷授權，支援冪等鍵、佇列及結果查詢。通用範例涵蓋匯出到撤回；真實產品配接器尚未整合。

### 遠端工作區（實驗）

> [!IMPORTANT]
> 遠端工作區預設關閉。目標電腦的使用者在設定中開啟，並以本機資料夾選擇器選定共享資料夾後，才會監聽 TCP 45822；配對本身不授予任何存取權，控制端無法指定或看到其他路徑。認證加密 `AgentCommand` / `AgentResult` 支援共享資料夾內的檔案操作，文字編輯上限 256 KiB。遠端終端機是單獨開關：以目標使用者權限執行，沒有逐命令批准，不受共享資料夾限制，只對完全可信的裝置開啟，勿向公網暴露此連接埠。stdin/stdout 管線非 PTY，不支援 vim/top 等全螢幕應用及終端機尺寸調整，亦未接入 iroh 遠端操作。需完善細粒度權限、隔離與稽核。

### NekoLattice MCP（規劃）

免費開源、本機執行，讓第三方 MCP 客戶端呼叫已註冊並授權的遠端工具、資源與 Agent。探索 → 授權 → 執行 → 進度、取消、結果。MCP 不取代權限或隔離；預設不提供任意 Shell，配對不應隱含未來執行權。模型 API、裝置及中繼仍可能有費用。目前無 MCP 服務或安裝指令。

```mermaid
flowchart LR
    A["Third-party MCP client"] -.-> M["NekoLattice MCP (planned)"]
    M -.-> P["Discovery / permissions / tasks (planned)"]
    P -.-> C["NekoLattice Core"]
    C -.-> B["Agent / tools on trusted device (planned)"]
```

未來場景：手機接續電腦任務、Agent 調用其他電腦、工作區 Bundle 遷移、人與 Agent 依實際操作回饋協作。現有功能並非完整跨產品任務排程器。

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

## 平台、下載與安裝

macOS Apple Silicon / Intel 有 DMG；Windows 10/11 x64 有 NSIS。Linux 無介面 sidecar 可從原始碼建置，無正式 Linux 桌面安裝檔。Android/iOS/HarmonyOS、NAS 及其他 Agent 節點為規劃。非 AirDrop、Quick Share、LocalSend 原生互通。

唯一官方管道 GitHub Releases，v0.1.1 仍用舊名 NekoDrop。安裝檔未簽章；更新只通知，不自動下載或安裝。來源或雜湊不符、惡意軟體警告時勿執行。

| 檔案 | 平台 |
| --- | --- |
| `NekoDrop_0.1.1_aarch64.dmg` | Apple Silicon Mac |
| `NekoDrop_0.1.1_x64.dmg` | Intel Mac |
| `NekoDrop_0.1.1_x64-setup.exe` | Windows x64 |

```bash
shasum -a 256 NekoDrop_0.1.1_aarch64.dmg
```

```powershell
Get-FileHash .\NekoDrop_0.1.1_x64-setup.exe -Algorithm SHA256
```

兩台電腦開啟應用，確認接收目錄及網路權限；探索配對或使用連線碼/IP；選檔並傳送；接收方確認並等待校驗。可信自動接收須認證工作階段及公鑰匹配。跨網路啟用接收模式並分享 iroh 碼。探索失敗檢查防火牆、macOS 本機網路權限、VPN/虛擬網卡、路由器隔離與 mDNS。支援大目錄、串流解密與續傳，尚無充分可重現的跨平台峰值測試。

## 技術路線

1. 可信通訊：主線已整合，完善金鑰儲存、明文相容及實機測試。
2. 通用資料交換：基礎已整合，完善相容性及真實 Adapter。
3. Agent 操作：遠端工作區實驗中，隔離權限、批准、稽核、逾時及取消。
4. NekoPapa 首個跨裝置任務。
5. NekoBuddy 行動互通，遵守系統授權及沙箱。
6. 跨裝置能力探索、分派、復原、SDK/MCP。

Artifact Attestations、Authenticode、Developer ID 簽章與公證、簽章更新及官方網站尚未交付。

## 開發與文件

Rust stable、Node.js 22+、npm 10+；macOS 13+ 或 Windows 10+，Linux 用於 CI 驗證。

```bash
npm ci
npm run build
cargo test --workspace
npm run tauri dev
```

```bash
cargo run -p nekodrop-sidecar -- --help
```

CLI：`plan`、`receive`、`receive-iroh`、`send`、`text`；CLI iroh 收件不處理配對，僅於受控環境使用。桌面需 Tauri 與實機驗收。macOS 打包 `./scripts/package-desktop.sh --dmg`；Windows `npm run package:windows -- -Bundles nsis`。

[PRODUCT](docs/product/PRODUCT.md) · [STATUS](docs/product/STATUS.md) · [ROADMAP](docs/product/ROADMAP.md) · [VISION](docs/product/VISION.md) · [ARCHITECTURE](docs/dev/ARCHITECTURE.md) · [MODULES](docs/dev/MODULES.md) · [PROTOCOL](docs/dev/PROTOCOL.md) · [SECURITY](docs/dev/SECURITY.md) · [BUNDLE](docs/dev/BUNDLE_SPEC.md) · [ADAPTER](docs/dev/ADAPTER_SPEC.md) · [DEVELOPMENT](docs/dev/DEVELOPMENT.md) · [TEST MATRIX](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) · [BRAND MIGRATION](docs/dev/BRAND_MIGRATION.md) · [CHANGELOG](CHANGELOG.md) · [INDEX](docs/README.md)

## 貢獻與授權

不需要雲端硬碟帳號或中央伺服器儲存檔案；公共中繼可見連線中繼資料。Issue 提供版本、系統、重現步驟及脫敏記錄，不上傳私鑰、token 或個人資料；未公開漏洞私下通報。歡迎自願無薪開源協作：Fork 後從上游 `develop` 開分支並向 `develop` 提 PR，重大變更先討論。只有 @Hisakazu333 合併、發佈及管理權限；CI 通過不等於批准。Apache-2.0；第三方元件與上層產品保留各自授權。

[GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) · [Issues](https://github.com/Hisakazu333/NekoLattice/issues) · [Fork](https://github.com/Hisakazu333/NekoLattice/fork) · [CONTRIBUTING](CONTRIBUTING.md) · [GOVERNANCE](GOVERNANCE.md) · [SECURITY](SECURITY.md) · [CODE OF CONDUCT](CODE_OF_CONDUCT.md)

[Apache License 2.0](LICENSE) · [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)

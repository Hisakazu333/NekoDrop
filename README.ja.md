# NekoLattice

<p align="center">
  <img src="docs/assets/nekolattice-logo.webp" alt="NekoLattice" width="420" />
</p>

**Languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

[![CI](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Hisakazu333/NekoLattice)](https://github.com/Hisakazu333/NekoLattice/releases)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)](docs/product/STATUS.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**人と AI エージェントのための、デバイス間通信と個人向け分散コンピューティングのオープンソース基盤。**

macOS と Windows 間でファイル、フォルダー、テキスト、構造化バンドルを直接転送。信頼済み端末間の実験的リモートワークスペース、ファイル編集、ターミナルを提供します。LAN 自動検出と任意の iroh / QUIC 直接接続・リレーを利用し、クラウドストレージは不要です。

旧 NekoDrop は NekoLattice、旧 NekoLink は NekoLattice Core / Protocol に改名されました。既存の通信形式と端末 ID は維持し、v0.1.1 の配布ファイルは旧名のままです。[移行情報](docs/dev/BRAND_MIGRATION.md)

> [!CAUTION]
> **セキュリティ告知（2026-12-08）：** `neko-drop[.]com` は公式配布先ではありません。[Issue #270](https://github.com/Hisakazu333/NekoLattice/issues/270) で名称の無断使用と未検証 Windows インストーラーが報告されています。ダウンロード・実行、SmartScreen の回避、管理者権限の付与をしないでください。GitHub Releases のみを利用し `SHA256SUMS.txt` を確認してください。実行済みの場合は使用を中止し、ネットワークを切断して端末を調査してください。

## 一つの基盤、三つの製品

NekoLattice Core / Protocol は端末 ID、ペアリング、暗号化セッション、転送、バンドル、操作メッセージの共通基盤です。NekoLattice は独立したデスクトップ実装（転送実装済み、リモートワークスペース実験中）。NekoPapa（デスクトップ AI エージェント）と NekoBuddy（モバイル学習・コンパニオン）は共通基盤の利用を計画中で、実製品統合とモバイル相互接続は未実装です。モデルやフレームワーク、専用データ形式に依存せず、推論・計画は上位製品が担当します。

## 主な機能

| 機能 | 状況 |
| --- | --- |
| ファイル・フォルダー・テキスト | 実装済み：複数ファイル、マニフェスト、ドラッグ＆ドロップ、受信確認、SHA-256、任意のクリップボードコピー |
| 端末検出・ネットワーク間転送 | mDNS / DNS-SD、接続コード・IP:ポート、iroh / QUIC NAT 越えと任意の n0 リレー。ネットワーク間受信は実装済み |
| 信頼と転送の信頼性 | 永続 ID、ペアリング、公開鍵固定、信頼済み自動受信、永続キュー、帯域制限、取消、停止・再開、途中再開、再試行、履歴 |
| リモートワークスペース | 実験的、LAN のみ：閲覧、作成、編集、改名、削除、対象端末シェル |
| Bundle / Local Bridge | 一部実装：梱包、検証、一時保管、インポート、ロールバック、認可、状態とイベント |
| CLI | 実装済み：計画、送受信、テキスト |
| Agent タスク・MCP・製品連携 | 計画：能力検出、認可付き委任、進捗、結果、取消。利用可能な MCP サーバーは未提供 |

ソースの実装状況は v0.1.1 の配布バイナリと同一ではありません。[現在の状態](docs/product/STATUS.md)

## 長期ビジョン：Personal Computing Fabric

個人端末のファイル、アプリ、計算資源、ハードウェア、作業状態を権限に応じて共有する分散環境を目指します。統合ワークスペース、仮想ファイルシステム、分散検索、アプリ機能共有、推論・レンダリング・ビルド資源共有、イベント自動化、作業引き継ぎと環境移行、暗号化データ保管庫、能力プラグイン、期限付き協業、認可された通知・単一ウィンドウ操作を探索します。データ・操作・コンテキスト・結果の各チャネルを統合する構想であり、実装済み機能や確約された日程ではありません。単独で利用できます。[ビジョン](docs/product/VISION.md)

## アーキテクチャとセキュリティ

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

実線は既存経路、破線は計画。現在の遠隔作業は TCP のみで、共有 Transport の図は iroh 遠隔操作の実装を意味しません。

Tauri 2、React 19、TypeScript、Vite、Tailwind CSS が UI、Local Bridge・Adapter・Rust sidecar がローカル連携を担当。互換性のため内部名は維持：`nekolink-protocol`（メッセージ・ID・セッション）、`nekodrop-core`（ドメイン）、`nekodrop-network`（TCP/iroh、フレーム）、`nekodrop-service`（送受信編成・帯域制限・テキスト一時保管）、`nekodrop-storage`（書き込み・検証・再開・履歴・バンドル）、`remote_access`（実験遠隔操作）。

LAN TCP が標準。iroh `direct` は公開リレーなしの NAT 越え（厳格な NAT では失敗する可能性）、`relay` は n0 で暗号文を転送するが接続メタデータが見える、既定の `off` はネットワーク間受信のみ無効。自前リレーとモバイル転送は計画中です。

Ed25519 長期公開鍵・指紋、X25519、HKDF-SHA256、署名による ID 結合、AEAD、リプレイ窓。保存鍵を照合し、ファイルフレームは転送 ID・パス・オフセットに結合。SHA-256 と `.nekodrop-part` で再開。旧平文は通常ファイルの手動受信のみで信頼や機密バンドルの取り込み権限を与えません。OS Keychain / Credential Manager への秘密鍵保存と鍵ローテーションは未完了です。

## エージェントとアプリ連携

### Bundle

`session`（要約・引き継ぎ）、`skill`（説明・ソース・素材、審査後インストール、自動実行なし）、`workspace`（選択断片、パス・競合処理）、`agent_profile`（設定・能力・非機密の好み）、`config_snapshot`（非機密設定の移行・復元）。一時保管、検証、インポート計画、拒否・改名・スキップ、受領記録、ローカル領域の保守的ロールバックを提供。機密バンドルは認証済み暗号化セッションが必要。上位アプリ自身が移行・トランザクション復旧を担当し、トークン、秘密鍵、認証情報、私的ディレクトリ全体は既定で含めません。

```text
bundle.json       type, version, origin, manifest
files/            payload
checksums.json    integrity checks
permissions.json permissions and import declarations
```

### Local Bridge / Adapter

ループバック限定 `POST /bridge/request`。 `devices.list`、`bundle.detail`、`bundle.send`、`bundle.import`、`bundle.rollback`、`transfer.status`、`events.poll`、`actions.results`。ユーザー確認付き期限付き認可と取り消し、冪等キー、キュー、結果照会を提供。汎用例はエクスポートからロールバックまでを示し、実製品アダプターは未統合です。

### リモートワークスペース（実験的）

> [!IMPORTANT]
> 遠隔ワークスペースは既定でオフです。対象コンピューターのユーザーが設定で有効にし、自分のフォルダー選択画面で共有フォルダーを選んだ後にのみ TCP 45822 を待ち受けます。ペアリングだけではアクセス権は与えられず、操作側は他のパスを指定することも見ることもできません。認証暗号化 `AgentCommand` / `AgentResult` で共有フォルダー内のファイルを操作し、テキスト編集は 256 KiB まで。遠隔ターミナルは別のスイッチで、対象ユーザー権限で動作し、コマンドごとの承認も共有フォルダーの制約もありません。完全に信頼できる端末に限って有効にし、公開インターネットに露出させないでください。stdin/stdout パイプは PTY ではなく vim/top 等やサイズ変更は非対応。iroh 遠隔操作も未実装。細粒度権限、隔離、監査が必要です。

### NekoLattice MCP（計画中）

無料・オープンソースのローカル MCP サーバーを計画。第三者クライアントがペアリング端末上の明示的登録・認可済みツール、資源、Agent を呼び出します。検出 → ユーザー認可 → 遠隔実行 → 進捗・取消・結果。MCP は権限・隔離の代替ではなく、任意シェルを既定で公開せず、ペアリングだけで将来の実行権を与えません。モデル API、端末運用、リレーには費用が生じ得ます。現時点でサービスやインストールコマンドはありません。

```mermaid
flowchart LR
    A["Third-party MCP client"] -.-> M["NekoLattice MCP (planned)"]
    M -.-> P["Discovery / permissions / tasks (planned)"]
    P -.-> C["NekoLattice Core"]
    C -.-> B["Agent / tools on trusted device (planned)"]
```

将来のシナリオ：モバイルから PC タスクを引き継ぐ、別の PC の Agent に委任する、作業領域のバンドル移行、人と Agent の実結果に基づく協作。現在の機能は完全なタスクスケジューラーではありません。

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

## 対応環境とダウンロード

macOS Apple Silicon / Intel は DMG、Windows 10/11 x64 は NSIS。Linux / headless は Rust sidecar のソースビルドのみ、正式デスクトップインストーラーなし。Android/iOS/HarmonyOS、NAS、他の Agent ノードは計画段階。AirDrop、Quick Share、LocalSend のネイティブ互換ではありません。

公式配布先は GitHub Releases のみ。v0.1.1 は旧名 NekoDrop。インストーラー未署名、アプリ内更新は通知のみ。出所やハッシュの不一致、マルウェア警告があれば実行しないでください。

| ファイル | 対象 |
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

両端末でアプリを起動し受信フォルダー・ネットワーク権限を確認、検出・ペアリングまたは接続コード/IP を利用、送信・受信承認・整合性検証。自動受信は認証セッションと公開鍵一致が必要。別ネットワークでは受信モードを有効化して iroh コードを共有。検出不良時は Windows プライベートネットワーク、macOS ローカルネットワーク、VPN/仮想 NIC、ルーター分離、mDNS を確認。大規模フォルダー、途中再開、ストリーム復号、帯域制限に対応しますが、普遍的な最高速度を主張する再現可能ベンチマークはありません。

## ロードマップ

1. 信頼通信：実装済み、平文互換縮小、鍵保管、実機検証。
2. 汎用データ交換：基礎実装済み、互換性と実アダプター。
3. Agent 操作：遠隔作業は実験中、権限分離、承認、監査、タイムアウト・取消。
4. NekoPapa：最初の端末間タスク。
5. NekoBuddy：モバイル検出、ペアリング、引き継ぎ、OS サンドボックス・認可を尊重。
6. 端末間協作：能力検出、委任、復旧、SDK/MCP。

Artifact Attestations、Authenticode、Developer ID 署名・公証、署名付き更新、公式サイトは未提供です。

## 開発とドキュメント

Rust stable、Node.js 22+、npm 10+、macOS 13+ または Windows 10+。Linux は CI ビルド検証用。

```bash
npm ci
npm run build
cargo test --workspace
npm run tauri dev
```

```bash
cargo run -p nekodrop-sidecar -- --help
```

CLI：`plan`、`receive`、`receive-iroh`、`send`、`text`。CLI iroh 受信はペアリング非対応、管理環境のみ。Tauri と実機で検証してください。macOS `./scripts/package-desktop.sh --dmg`、Windows `npm run package:windows -- -Bundles nsis`。

[PRODUCT](docs/product/PRODUCT.md) · [STATUS](docs/product/STATUS.md) · [ROADMAP](docs/product/ROADMAP.md) · [VISION](docs/product/VISION.md) · [ARCHITECTURE](docs/dev/ARCHITECTURE.md) · [MODULES](docs/dev/MODULES.md) · [PROTOCOL](docs/dev/PROTOCOL.md) · [SECURITY](docs/dev/SECURITY.md) · [BUNDLE](docs/dev/BUNDLE_SPEC.md) · [ADAPTER](docs/dev/ADAPTER_SPEC.md) · [DEVELOPMENT](docs/dev/DEVELOPMENT.md) · [TEST MATRIX](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) · [BRAND MIGRATION](docs/dev/BRAND_MIGRATION.md) · [CHANGELOG](CHANGELOG.md) · [INDEX](docs/README.md)

## 貢献とライセンス

クラウドアカウントと中央ファイル保存は不要。公共リレーは接続メタデータを観測します。Issue はバージョン、OS、再現、匿名化ログを添え、秘密鍵、トークン、個人情報を公開せず、未公開脆弱性は非公開で報告してください。自発的・無報酬の参加を歓迎します。フォークから上流 `develop` を基にブランチを作り `develop` へ PR。大きな変更は事前相談。マージ・配布・権限管理は所有者 @Hisakazu333 のみ。CI 成功は承認ではありません。Apache-2.0、第三者コンポーネントと上位製品の個別ライセンスを尊重します。

[GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) · [Issues](https://github.com/Hisakazu333/NekoLattice/issues) · [Fork](https://github.com/Hisakazu333/NekoLattice/fork) · [CONTRIBUTING](CONTRIBUTING.md) · [GOVERNANCE](GOVERNANCE.md) · [SECURITY](SECURITY.md) · [CODE OF CONDUCT](CODE_OF_CONDUCT.md)

[Apache License 2.0](LICENSE) · [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)

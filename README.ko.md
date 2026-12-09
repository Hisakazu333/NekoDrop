# NekoLattice

<p align="center">
  <img src="docs/assets/nekolattice-logo.webp" alt="NekoLattice" width="420" />
</p>

**Languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

[![CI](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Hisakazu333/NekoLattice)](https://github.com/Hisakazu333/NekoLattice/releases)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)](docs/product/STATUS.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**사람과 AI 에이전트를 위한 오픈소스 기기 간 통신 및 개인 분산 컴퓨팅 인프라.**

macOS와 Windows 간 파일, 폴더, 텍스트, 구조화된 번들을 직접 전송합니다. 신뢰 기기의 실험적 원격 작업 공간, 파일 편집 및 터미널을 제공합니다. LAN 자동 검색과 선택적 iroh / QUIC 직접 연결·릴레이를 지원하며 클라우드 드라이브는 필요하지 않습니다.

기존 NekoDrop은 NekoLattice, NekoLink는 NekoLattice Core / Protocol로 변경되었습니다. 통신 형식과 기기 ID는 유지되며 v0.1.1 설치 파일에는 이전 이름이 남아 있습니다. [이름 변경 안내](docs/dev/BRAND_MIGRATION.md)

> [!CAUTION]
> **보안 공지(2026-12-08):** `neko-drop[.]com`은 공식 배포처가 아닙니다. [Issue #270](https://github.com/Hisakazu333/NekoLattice/issues/270)에서 명칭 사칭 의심 및 검증되지 않은 Windows 설치 파일이 보고되었습니다. 해당 파일을 다운로드하거나 실행하거나 SmartScreen을 우회하거나 관리자 권한을 부여하지 마세요. GitHub Releases에서만 내려받고 `SHA256SUMS.txt`를 확인하세요. 의심스러운 파일을 이미 실행했다면 사용을 중단하고 네트워크를 분리하여 기기를 점검하세요.

## 하나의 기반, 세 가지 제품

Core / Protocol은 기기 ID, 페어링, 암호화 세션, 전송, 번들 및 작업 메시지의 공통 기반입니다. NekoLattice는 독립 데스크톱 구현(전송 구현, 원격 작업 공간 실험)입니다. NekoPapa(데스크톱 AI 에이전트)와 NekoBuddy(모바일 AI 학습 및 동반자)는 공통 기반을 사용할 예정이나 실제 제품 통합과 모바일 상호 운용은 미완료입니다. 특정 모델이나 프레임워크, 전용 데이터 형식에 종속되지 않으며 추론과 계획은 상위 제품이 담당합니다.

## 핵심 기능

| 기능 | 상태 |
| --- | --- |
| 파일·폴더·텍스트 | 구현: 다중 파일, 매니페스트, 드래그 앤 드롭, 수신 확인, SHA-256, 선택적 클립보드 복사 |
| 기기 검색 및 네트워크 간 전송 | mDNS / DNS-SD, 연결 코드·IP:포트, iroh / QUIC NAT 통과, 선택적 n0 릴레이; 네트워크 간 수신 구현 |
| 신뢰 및 안정적 전송 | 영구 ID, 페어링, 공개키 고정, 신뢰 자동 수신, 영구 큐, 속도 제한, 취소·일시 정지·재개·이어받기·재시도·이력 |
| 원격 작업 공간 | 실험적, LAN 전용: 탐색, 생성, 편집, 이름 변경, 삭제, 대상 셸 |
| Bundle / Local Bridge | 부분 구현: 패키징·검증·스테이징·가져오기·롤백·권한·상태·이벤트 |
| CLI | 구현: 계획, 송수신, 텍스트 |
| Agent 작업, MCP, 제품 연동 | 계획: 능력 검색, 승인된 위임, 진행·결과·취소; 사용 가능한 MCP 서버 없음 |

소스 코드의 구현 상태는 v0.1.1 배포 바이너리와 동일하지 않습니다. [현재 상태](docs/product/STATUS.md)

## 장기 비전: Personal Computing Fabric

통합 작업 공간과 가상 파일 시스템, 분산 검색, 앱 기능 공유, 추론·렌더링·빌드 및 하드웨어 공유, 이벤트 자동화, 작업 인계와 환경 이전, 암호화 개인 데이터 보관소와 복구, 능력 플러그인, 시간 제한 협업, 승인된 알림과 개별 앱 창 상호 작용을 탐구합니다. 데이터·작업·컨텍스트·결과 채널을 통해 사람과 Agent가 권한에 따라 개인 기기 자원을 활용하는 환경입니다. 이미 제공된 기능이나 확정 일정이 아닙니다. NekoLattice는 독립 사용 가능합니다. [비전](docs/product/VISION.md)

## 아키텍처 및 보안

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

실선은 현재 경로, 점선은 계획입니다. 원격 작업 공간은 현재 TCP 전용이며 공유 Transport는 iroh 원격 제어가 구현되었다는 뜻이 아닙니다.

데스크톱: Tauri 2, React 19, TypeScript, Vite, Tailwind CSS. Local Bridge, Adapter, Rust sidecar는 로컬 연동을 담당합니다. 호환성을 위해 기존 내부 이름 유지: `nekolink-protocol`(메시지·신원·세션), `nekodrop-core`(도메인), `nekodrop-network`(TCP/iroh·프레임), `nekodrop-service`(전송 조정·속도 제한·텍스트 스테이징), `nekodrop-storage`(쓰기·검증·재개·이력·번들), `remote_access`(실험 원격 작업).

LAN TCP가 기본입니다. iroh `direct`는 공개 릴레이 없이 NAT 통과(제한적인 NAT에서 실패 가능), `relay`는 n0에서 암호문을 전달하되 연결 메타데이터가 노출됩니다. 기본값 `off`는 네트워크 간 수신만 끕니다. 자체 릴레이 및 모바일 전송은 계획입니다.

장기 Ed25519 공개키·지문, X25519, HKDF-SHA256, 서명된 신원 바인딩, AEAD 프레임 및 재전송 방지 창을 사용합니다. 신뢰 세션은 저장된 키를 확인하며 파일 프레임은 전송 ID·경로·오프셋에 결합됩니다. SHA-256 검증과 `.nekodrop-part` 재개를 지원합니다. 기존 평문은 일반 파일 수동 수신만 허용하고 신뢰 신원이나 민감 번들 가져오기 권한을 주지 않습니다. OS Keychain / Credential Manager 키 저장과 키 교체는 미완료입니다.

## 에이전트 및 앱 연동

### Bundle

`session`(요약·재개), `skill`(설명·소스·리소스, 검토 후 설치 및 자동 실행 없음), `workspace`(선택한 작업 공간·경로 충돌 처리), `agent_profile`(프로필·능력·비민감 설정), `config_snapshot`(비민감 설정 이전·복구). 스테이징, 검증, 가져오기 계획, 덮어쓰기 거부/이름 변경/건너뛰기, 가져오기 영수증 및 로컬 영역의 보수적 롤백을 지원합니다. 민감 번들은 인증된 암호화 세션이 필요하며 상위 앱은 자체 이전과 트랜잭션 롤백을 책임집니다. 토큰, 개인키, 자격 증명, 전체 개인 디렉터리를 기본 포함하지 않습니다.

```text
bundle.json       type, version, origin, manifest
files/            payload
checksums.json    integrity checks
permissions.json permissions and import declarations
```

### Local Bridge / Adapter

루프백 전용 `POST /bridge/request`: `devices.list`, `bundle.detail`, `bundle.send`, `bundle.import`, `bundle.rollback`, `transfer.status`, `events.poll`, `actions.results`. 사용자 확인을 거친 제한 시간 권한은 철회 가능하며 멱등 키, 큐, 결과 조회를 지원합니다. 일반 어댑터 예시는 내보내기부터 롤백까지 시연하지만 실제 제품 어댑터는 미통합입니다.

### 원격 작업 공간(실험적)

> [!IMPORTANT]
> 원격 작업 공간은 기본적으로 꺼져 있습니다. 대상 컴퓨터 사용자가 설정에서 켜고 자신의 폴더 선택기로 공유 폴더를 고른 뒤에만 TCP 45822에서 대기합니다. 페어링만으로는 접근 권한이 생기지 않으며, 제어하는 쪽은 다른 경로를 지정하거나 볼 수 없습니다. 인증 암호화 `AgentCommand` / `AgentResult`로 공유 폴더 안의 파일을 조작하며 텍스트 편집은 256 KiB까지입니다. 원격 터미널은 별도 스위치로, 대상 사용자 권한으로 실행되고 명령별 승인이나 공유 폴더 제한이 없습니다. 완전히 신뢰하는 기기에만 켜고 이 포트를 인터넷에 노출하지 마세요. stdin/stdout 파이프는 PTY가 아니므로 vim/top 등 전체 화면 프로그램과 크기 변경을 지원하지 않습니다. iroh 원격 제어 미구현. 세분화 권한, 격리, 감사가 필요합니다.

### NekoLattice MCP(계획)

무료 오픈소스 로컬 MCP 서버를 계획합니다. 제3자 MCP 에이전트가 명시 등록되고 승인된 도구·자원·Agent를 호출할 수 있도록 합니다. 검색 → 사용자 승인 → 원격 실행 → 진행 조회·취소·결과. MCP는 권한·실행·격리를 대체하지 않습니다. 임의 셸은 기본 공개하지 않으며 페어링만으로 미래 실행 권한을 부여하지 않습니다. 모델 API, 기기 운영, 릴레이 비용은 발생할 수 있습니다. 현재 MCP 서비스나 설치 명령은 없습니다.

```mermaid
flowchart LR
    A["Third-party MCP client"] -.-> M["NekoLattice MCP (planned)"]
    M -.-> P["Discovery / permissions / tasks (planned)"]
    P -.-> C["NekoLattice Core"]
    C -.-> B["Agent / tools on trusted device (planned)"]
```

향후 시나리오: 모바일에서 PC 작업 인계, 다른 PC Agent에 위임, 작업 공간 번들 이전, 사람과 Agent의 실제 결과 기반 협업. 현재는 기반 기능이며 완전한 제품 간 작업 스케줄러가 아닙니다.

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

## 플랫폼 및 다운로드

macOS Apple Silicon / Intel DMG, Windows 10/11 x64 NSIS 설치 파일 제공. Linux / headless Rust sidecar는 소스 빌드 가능하나 공식 Linux 데스크톱 설치 파일 없음. Android/iOS/HarmonyOS, NAS 및 다른 Agent 노드는 계획입니다. AirDrop, Quick Share, LocalSend와 기본 호환되는 구현은 아닙니다.

공식 배포는 GitHub Releases만 사용합니다. v0.1.1은 이전 NekoDrop 명칭입니다. 설치 파일은 서명되지 않았고 앱 업데이트는 알림만 제공합니다. 출처·해시 불일치 또는 악성코드 경고 시 실행하지 마세요.

| 파일 | 플랫폼 |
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

양쪽에서 앱 실행, 수신 폴더 및 네트워크 권한 확인, 검색·페어링 또는 연결 코드/IP 사용, 전송·수신 승인·무결성 검증. 자동 수신은 인증 세션과 일치 공개키 필요. 다른 네트워크에서는 수신 모드를 활성화하고 iroh 코드를 공유합니다. 검색 실패 시 Windows 개인 네트워크, macOS 로컬 네트워크 권한, VPN/가상 NIC, 라우터 격리와 mDNS 확인. 대용량 디렉터리, 이어받기, 스트리밍 복호화 및 속도 제한을 지원하지만 재현 가능한 충분한 범용 최대 속도 벤치마크는 없습니다.

## 로드맵

1. 신뢰 통신: 구현, 평문 호환 축소·키 저장·실기기 테스트.
2. 일반 데이터 교환: 기반 구현, 호환성 및 실제 어댑터.
3. Agent 작업: 실험 원격 작업 공간, 권한 분리, 승인·감사·시간 제한·취소.
4. NekoPapa: 첫 기기 간 작업.
5. NekoBuddy: 모바일 검색·페어링·인계, OS 샌드박스와 권한 준수.
6. 기기 간 협업: 능력 검색·위임·복구·SDK/MCP.

Artifact Attestations, Authenticode, Developer ID 서명·공증, 서명 업데이트, 공식 사이트는 아직 제공되지 않았습니다.

## 개발 및 문서

Rust stable, Node.js 22+, npm 10+, macOS 13+ 또는 Windows 10+. Linux는 CI 빌드 검증용입니다.

```bash
npm ci
npm run build
cargo test --workspace
npm run tauri dev
```

```bash
cargo run -p nekodrop-sidecar -- --help
```

CLI: `plan`, `receive`, `receive-iroh`, `send`, `text`. CLI iroh 수신은 페어링을 처리하지 않아 통제된 환경에서만 사용합니다. Tauri와 실기기에서 검증하세요. macOS 패키징 `./scripts/package-desktop.sh --dmg`, Windows `npm run package:windows -- -Bundles nsis`.

[PRODUCT](docs/product/PRODUCT.md) · [STATUS](docs/product/STATUS.md) · [ROADMAP](docs/product/ROADMAP.md) · [VISION](docs/product/VISION.md) · [ARCHITECTURE](docs/dev/ARCHITECTURE.md) · [MODULES](docs/dev/MODULES.md) · [PROTOCOL](docs/dev/PROTOCOL.md) · [SECURITY](docs/dev/SECURITY.md) · [BUNDLE](docs/dev/BUNDLE_SPEC.md) · [ADAPTER](docs/dev/ADAPTER_SPEC.md) · [DEVELOPMENT](docs/dev/DEVELOPMENT.md) · [TEST MATRIX](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) · [BRAND MIGRATION](docs/dev/BRAND_MIGRATION.md) · [CHANGELOG](CHANGELOG.md) · [INDEX](docs/README.md)

## 보안, 개인정보, 기여 및 라이선스

클라우드 계정이나 중앙 서버에 전송 파일을 저장할 필요가 없습니다. 공개 릴레이에는 연결 메타데이터가 보입니다. 버전, OS, 재현 방법, 비식별 로그로 Issue를 제출하고 개인키, 토큰, 개인정보를 공개하지 마세요. 미공개 취약점은 비공개로 신고합니다. 자발적 무급 협업을 환영합니다. Fork 후 상위 `develop`에서 분기하고 `develop`으로 PR을 제출하며 큰 변경은 먼저 논의합니다. 병합·공식 배포·권한 관리는 소유자 @Hisakazu333만 담당합니다. CI 성공은 승인과 다릅니다. Apache-2.0; 제3자 구성 요소와 상위 제품의 별도 라이선스를 존중합니다.

[GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) · [Issues](https://github.com/Hisakazu333/NekoLattice/issues) · [Fork](https://github.com/Hisakazu333/NekoLattice/fork) · [CONTRIBUTING](CONTRIBUTING.md) · [GOVERNANCE](GOVERNANCE.md) · [SECURITY](SECURITY.md) · [CODE OF CONDUCT](CODE_OF_CONDUCT.md)

[Apache License 2.0](LICENSE) · [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)

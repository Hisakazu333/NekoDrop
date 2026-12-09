# NekoLattice

<p align="center">
  <img src="docs/assets/nekolattice-logo.webp" alt="NekoLattice" width="420" />
</p>

**Languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

[![CI](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Hisakazu333/NekoLattice)](https://github.com/Hisakazu333/NekoLattice/releases)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)](docs/product/STATUS.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Open-Source-Infrastruktur für geräteübergreifende Kommunikation und persönliches verteiltes Computing – für Menschen und KI-Agenten.**

Dateien, Ordner, Text und strukturierte Bundles direkt zwischen macOS und Windows übertragen. Experimentelle Remote-Arbeitsbereiche, Dateibearbeitung und Terminalzugriff auf vertrauenswürdigen Geräten. Automatische LAN-Erkennung, optional iroh / QUIC direkt oder per Relay, ohne Cloud-Laufwerk.

NekoDrop heißt nun NekoLattice, NekoLink heißt NekoLattice Core / Protocol. Drahtformate und Geräteidentitäten bleiben unverändert. Die veröffentlichten v0.1.1-Installer behalten ihre alten Namen. [Namensmigration](docs/dev/BRAND_MIGRATION.md)

> [!CAUTION]
> **Sicherheitshinweis (2026-12-08):** `neko-drop[.]com` ist keine offizielle Bezugsquelle. [Issue #270](https://github.com/Hisakazu333/NekoLattice/issues/270) meldet mutmaßlichen Namensmissbrauch und einen ungeprüften Windows-Installer. Dateien dort weder herunterladen noch ausführen, SmartScreen nicht umgehen und keine Administratorrechte vergeben. Nur GitHub Releases verwenden und `SHA256SUMS.txt` prüfen. Wurde ein verdächtiger Installer ausgeführt, Nutzung einstellen, Netzwerk trennen und Gerät untersuchen.

## Eine Basis, drei Produkte

Core / Protocol vereinheitlicht Geräteidentität, Pairing, verschlüsselte Sitzungen, Transport, Bundles und Operationsnachrichten. NekoLattice ist die eigenständige Desktop-Implementierung (Transfer implementiert, Remote-Workspace experimentell). NekoPapa (Desktop-KI-Agent) und NekoBuddy (mobile KI-Lern- und Begleitanwendung) sollen dieselbe Basis nutzen; echte Produktintegration und mobile Interoperabilität sind noch nicht umgesetzt. Modell, Agentenframework und private Datenformate bleiben unabhängig; Inferenz und Planung sind Aufgabe der übergeordneten Produkte.

## Funktionen

| Funktion | Status |
| --- | --- |
| Dateien, Ordner, Text | Implementiert: mehrere Dateien, Manifest, Drag-and-drop, Annahme, SHA-256, optionales Kopieren in die Zwischenablage |
| Geräteerkennung und netzübergreifender Transport | mDNS / DNS-SD, Code/IP:Port, iroh / QUIC NAT-Traversal, optionales n0-Relay; netzübergreifender Empfang implementiert |
| Vertrauen und zuverlässiger Transfer | Persistente Identität, Pairing, Schlüsselbindung, vertrauensbasierte automatische Annahme, persistente Warteschlange, Drosselung, Abbruch, Pause/Fortsetzung, Wiederaufnahme, Retry, Verlauf |
| Remote-Workspace | Experimentell, nur LAN: Dateien durchsuchen, erstellen, bearbeiten, umbenennen, löschen; Ziel-Shell |
| Bundle / Local Bridge | Teilweise: Packen, Prüfen, Staging, Import, Rollback, Autorisierung, Status und Ereignisse |
| CLI | Implementiert: Planung, Senden, Empfangen, Text |
| Agentenaufgaben, MCP und Produktintegration | Geplant: Fähigkeiten erkennen, autorisierte Delegation, Fortschritt, Ergebnis, Abbruch; kein verfügbarer MCP-Server |

Quellcode-Funktionen sind nicht zwingend in v0.1.1 enthalten. [Status](docs/product/STATUS.md)

## Vision: Personal Computing Fabric

Ein persönliches verteiltes Rechensystem soll eigene Geräte nach expliziten Berechtigungen verbinden. Forschungsrichtungen: einheitlicher Workspace und virtuelles Dateisystem, verteilte Suche, Anwendungsfunktionen, Hardware und Rechenleistung (Inferenz, Rendering, Builds), ereignisbasierte Automatisierung, Aufgabenübergabe und Umgebungsmigration, verschlüsselter Datentresor und Wiederherstellung, Fähigkeits-Plug-ins, zeitlich begrenzte Zusammenarbeit, autorisierte Benachrichtigungen und Interaktion mit einzelnen Fenstern. Daten-, Operations-, Kontext- und Ergebniskanäle bilden die Grundlage. Keine dieser Richtungen ist eine Lieferzusage. NekoLattice bleibt eigenständig nutzbar. [Vision](docs/product/VISION.md)

## Architektur und Sicherheit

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

Durchgezogene Linien stehen für vorhandene Pfade, gestrichelte für geplante Integration. Remote-Workspaces verwenden nur TCP; gemeinsamer Transport ist Zielarchitektur, keine bereits vorhandene iroh-Fernsteuerung.

Desktop: Tauri 2, React 19, TypeScript, Vite, Tailwind CSS. Local Bridge, Adapter und Rust-Sidecar dienen lokalen Aufrufen. Interne Kompatibilitätsnamen: `nekolink-protocol` (Nachrichten, Identität, Sitzungen), `nekodrop-core` (Domänenmodelle), `nekodrop-network` (TCP/iroh, Frames), `nekodrop-service` (Sende-/Empfangsabläufe, Drosselung, Text-Staging), `nekodrop-storage` (Schreiben, Prüfung, Wiederaufnahme, Verlauf, Bundles), `remote_access` (experimentelle Fernoperationen).

LAN-TCP ist Standard. iroh `direct` nutzt QUIC NAT-Traversal ohne öffentliches Relay; restriktives NAT kann scheitern. `relay` leitet Chiffretext über n0 weiter; Verbindungsmetadaten sind sichtbar. `off` deaktiviert standardmäßig nur netzübergreifenden Empfang. Eigenes Relay und mobiler Transport sind geplant.

Stabile Geräte-ID, langfristige Ed25519-Schlüssel und Fingerabdrücke, X25519, HKDF-SHA256, signierte Identitätsbindung, AEAD-Frames und Replay-Fenster. Vertrauenssitzungen prüfen gespeicherte Schlüssel; Dateiframes binden Transfer-ID, Pfad und Offset. SHA-256 und `.nekodrop-part` zur Wiederaufnahme. Legacy-Klartext nur für manuell angenommene gewöhnliche Dateien, ohne Vertrauensidentität oder sensible Bundle-Importrechte. OS Keychain / Credential Manager und Schlüsselrotation sind noch nicht fertig.

## Agenten- und Anwendungsintegration

### Bundle

`session`: Zusammenfassung und Übergabedaten; `skill`: Beschreibung, Code, Ressourcen, Prüfung und Installation ohne automatische Ausführung; `workspace`: ausgewählter Ausschnitt, Pfadzuordnung und Konflikte; `agent_profile`: Profil, Fähigkeiten, nicht sensible Präferenzen; `config_snapshot`: nicht sensible Konfiguration, Migration und Wiederherstellung. Staging, Prüfung, Importplan, Überschreiben ablehnen/umbenennen/überspringen, Importbeleg und konservativer Rollback im lokalen Importbereich sind vorhanden. Sensible Bundles erfordern authentifizierte verschlüsselte Sitzungen. Anwendungen verantworten eigene Migration und Transaktions-Rollback. Keine Tokens, privaten Schlüssel, Kontodaten oder ganzen privaten Verzeichnisse standardmäßig bündeln.

```text
bundle.json       type, version, origin, manifest
files/            payload
checksums.json    integrity checks
permissions.json permissions and import declarations
```

### Local Bridge / Adapter

Nur Loopback: `POST /bridge/request`. Aktionen: `devices.list`, `bundle.detail`, `bundle.send`, `bundle.import`, `bundle.rollback`, `transfer.status`, `events.poll`, `actions.results`. Nutzerbestätigte, befristete und widerrufbare Autorisierung; Idempotenzschlüssel, Warteschlange und Ergebnisabfrage. Generischer Adapter demonstriert Export bis Rollback; echte Produktadapter fehlen.

### Remote-Workspace (experimentell)

> [!IMPORTANT]
> Der Remote-Workspace ist standardmäßig ausgeschaltet. Der Zielrechner lauscht erst auf TCP-Port 45822, nachdem sein Benutzer ihn in den Einstellungen einschaltet und mit der eigenen Ordnerauswahl einen freigegebenen Ordner wählt; Pairing allein gewährt keinen Zugriff, und die steuernde Seite kann keine anderen Pfade wählen oder sehen. Authentifizierte verschlüsselte `AgentCommand` / `AgentResult`-Nachrichten ermöglichen Dateioperationen im freigegebenen Ordner; Textbearbeitung bis 256 KiB. Das Remote-Terminal ist ein eigener Schalter: Es läuft mit Rechten des Zielbenutzers, ohne Freigabe pro Befehl und ohne Beschränkung auf den freigegebenen Ordner. Nur für vollständig vertrauenswürdige Geräte einschalten; den Port niemals öffentlich freigeben. stdin/stdout-Pipes statt PTY: keine Vollbildprogramme wie vim/top oder Größenänderung. iroh-Fernsteuerung fehlt. Feingranulare Rechte, Isolation und Audit sind Voraussetzungen für Agentenintegration.

### NekoLattice MCP (geplant)

Kostenloser, quelloffener, lokaler MCP-Server für explizit registrierte und autorisierte Werkzeuge, Ressourcen und Agenten auf gepaarten Geräten. Erkennung → Nutzerfreigabe → Fernausführung → Fortschritt, Abbruch, Ergebnis. MCP ersetzt keine Rechte, Ausführung oder Isolation. Keine beliebige Shell standardmäßig; Pairing allein soll künftig keine Ausführungsrechte erteilen. Modell-APIs, Gerätebetrieb und Relays können Kosten verursachen. Kein MCP-Dienst oder Installationsbefehl verfügbar.

```mermaid
flowchart LR
    A["Third-party MCP client"] -.-> M["NekoLattice MCP (planned)"]
    M -.-> P["Discovery / permissions / tasks (planned)"]
    P -.-> C["NekoLattice Core"]
    C -.-> B["Agent / tools on trusted device (planned)"]
```

Künftige Szenarien: Aufgaben am Mobilgerät fortsetzen, an andere PCs delegieren, Workspace-Bundles migrieren, Menschen und Agenten anhand realer Ergebnisse zusammenarbeiten lassen. Noch kein vollständiger produktübergreifender Scheduler.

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

## Plattformen und Download

macOS Apple Silicon / Intel: DMG; Windows 10/11 x64: NSIS. Linux/Headless: Rust-Sidecar aus Quellcode, kein offizieller Linux-Desktop-Installer. Android/iOS/HarmonyOS, NAS und andere Agentenknoten geplant. Keine native AirDrop-, Quick Share- oder LocalSend-Interoperabilität.

Offizielle Installer ausschließlich GitHub Releases. v0.1.1 trägt den Namen NekoDrop. Installer derzeit unsigniert, Updates nur als Hinweis. Bei abweichender Quelle/Prüfsumme oder Malwarewarnung nicht ausführen.

| Datei | Plattform |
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

App auf beiden Geräten öffnen, Empfangsordner und Netzwerkrechte prüfen, Gegenstelle erkennen/koppeln oder Code/IP nutzen, senden, Annahme und Integritätsprüfung abwarten. Automatische Annahme setzt authentifizierte Sitzung und passenden öffentlichen Schlüssel voraus. Netzübergreifend Empfangsmodus aktivieren und iroh-Code teilen. Bei Erkennungsproblemen Windows-Privatnetz, macOS-Lokalnetzrechte, VPN/virtuelle Adapter, Router-Isolation und mDNS prüfen. Große Verzeichnisse, Wiederaufnahme, Streaming-Entschlüsselung und Drosselung sind möglich; kein ausreichend umfassender reproduzierbarer Spitzenwert.

## Roadmap

1. Vertrauenskommunikation: implementiert; Klartext-Kompatibilität einschränken, Schlüsselspeicherung und Praxistests.
2. Datenaustausch: Basis implementiert; Kompatibilität und echte Adapter.
3. Agentenoperationen: experimenteller Workspace; Rechte trennen, Freigabe, Audit, Timeout/Abbruch.
4. NekoPapa: erster Ende-zu-Ende-Auftrag.
5. NekoBuddy: Erkennung, Pairing, Übergabe; mobile Sandbox und OS-Rechte beachten.
6. Zusammenarbeit: Erkennung, Delegation, Wiederherstellung, SDK/MCP.

Artifact Attestations, Authenticode, Developer ID-Signierung/Notarisierung, signierte Updates und offizielle Website sind noch nicht geliefert.

## Entwicklung und Dokumentation

Rust stable, Node.js 22+, npm 10+, macOS 13+ oder Windows 10+; Linux für CI-Buildprüfung.

```bash
npm ci
npm run build
cargo test --workspace
npm run tauri dev
```

```bash
cargo run -p nekodrop-sidecar -- --help
```

CLI: `plan`, `receive`, `receive-iroh`, `send`, `text`. iroh-CLI-Empfang verarbeitet kein Pairing, nur in kontrollierter Umgebung nutzen. Desktop in Tauri und auf echten Geräten prüfen. macOS `./scripts/package-desktop.sh --dmg`, Windows `npm run package:windows -- -Bundles nsis`.

[PRODUCT](docs/product/PRODUCT.md) · [STATUS](docs/product/STATUS.md) · [ROADMAP](docs/product/ROADMAP.md) · [VISION](docs/product/VISION.md) · [ARCHITECTURE](docs/dev/ARCHITECTURE.md) · [MODULES](docs/dev/MODULES.md) · [PROTOCOL](docs/dev/PROTOCOL.md) · [SECURITY](docs/dev/SECURITY.md) · [BUNDLE](docs/dev/BUNDLE_SPEC.md) · [ADAPTER](docs/dev/ADAPTER_SPEC.md) · [DEVELOPMENT](docs/dev/DEVELOPMENT.md) · [TEST MATRIX](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) · [BRAND MIGRATION](docs/dev/BRAND_MIGRATION.md) · [CHANGELOG](CHANGELOG.md) · [INDEX](docs/README.md)

## Sicherheit, Datenschutz, Mitwirkung und Lizenz

Kein Cloud-Konto oder zentrale Speicherung übertragener Dateien erforderlich. Öffentliche Relays sehen Verbindungsmetadaten. Fehler mit Version, OS, Reproduktion und bereinigten Logs melden; keine Schlüssel, Tokens oder personenbezogenen Daten veröffentlichen. Nicht offengelegte Schwachstellen privat melden. Freiwillige, unbezahlte Mitarbeit ist willkommen: Fork, Themenbranch von Upstream `develop`, PR an `develop`. Größere Änderungen vorab besprechen. Nur @Hisakazu333 darf Upstream-PRs mergen, veröffentlichen oder Rechte verwalten; CI ist keine Freigabe. Apache-2.0; separate Lizenzen von Drittkomponenten und übergeordneten Produkten bleiben bestehen.

[GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) · [Issues](https://github.com/Hisakazu333/NekoLattice/issues) · [Fork](https://github.com/Hisakazu333/NekoLattice/fork) · [CONTRIBUTING](CONTRIBUTING.md) · [GOVERNANCE](GOVERNANCE.md) · [SECURITY](SECURITY.md) · [CODE OF CONDUCT](CODE_OF_CONDUCT.md)

[Apache License 2.0](LICENSE) · [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)

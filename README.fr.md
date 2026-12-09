# NekoLattice

<p align="center">
  <img src="docs/assets/nekolattice-logo.webp" alt="NekoLattice" width="420" />
</p>

**Languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

[![CI](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Hisakazu333/NekoLattice)](https://github.com/Hisakazu333/NekoLattice/releases)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)](docs/product/STATUS.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Infrastructure open source de communication entre appareils et d'informatique distribuée personnelle, destinée aux humains et aux agents IA.**

Transfert direct de fichiers, dossiers, texte et bundles structurés entre macOS et Windows. Accès expérimental aux espaces de travail distants, édition et terminal sur les appareils de confiance. Découverte LAN automatique, connexions directes ou relais facultatifs iroh / QUIC, sans disque cloud.

NekoDrop devient NekoLattice et NekoLink devient NekoLattice Core / Protocol. Les formats de communication et identités des appareils restent compatibles. Les installateurs v0.1.1 conservent leur ancien nom. [Migration de marque](docs/dev/BRAND_MIGRATION.md)

> [!CAUTION]
> **Alerte de sécurité (2026-12-08) :** `neko-drop[.]com` n'est pas un canal officiel. L'[issue #270](https://github.com/Hisakazu333/NekoLattice/issues/270) signale une usurpation présumée du nom et un installateur Windows non vérifié. Ne téléchargez ni n'exécutez ces fichiers, ne contournez pas SmartScreen et ne leur accordez pas de privilèges administrateur. Téléchargez uniquement depuis GitHub Releases et vérifiez `SHA256SUMS.txt`. Si vous avez déjà exécuté un fichier suspect, cessez de l'utiliser, déconnectez l'appareil du réseau et examinez-le.

## Une base, trois produits

Core / Protocol mutualise l'identité des appareils, l'appairage, les sessions chiffrées, le transport, les bundles et les messages d'opération. NekoLattice est l'implémentation de bureau autonome (transfert disponible, espace distant expérimental). NekoPapa (agent IA de bureau) et NekoBuddy (apprentissage et compagnon IA mobile) prévoient de réutiliser cette base ; leur intégration réelle et l'interopérabilité mobile restent à réaliser. La base ne dépend ni d'un modèle, ni d'un framework d'agents, ni d'un format privé. L'inférence et la planification relèvent des produits de niveau supérieur.

## Fonctionnalités

| Fonction | État |
| --- | --- |
| Fichiers, dossiers, texte | Implémenté : fichiers multiples, manifestes, glisser-déposer, acceptation, SHA-256, copie facultative dans le presse-papiers |
| Découverte et transfert inter-réseaux | mDNS / DNS-SD, code ou IP:port, traversée NAT iroh / QUIC, relais n0 facultatif ; réception inter-réseaux implémentée |
| Confiance et transfert fiable | Identité persistante, appairage, clé publique épinglée, acceptation automatique de confiance, file persistante, limitation de débit, annulation, pause/reprise, reprise partielle, nouvelle tentative, historique |
| Espace de travail distant | Expérimental, LAN uniquement : parcourir, créer, modifier, renommer, supprimer et utiliser le shell distant |
| Bundle / Local Bridge | Partiel : empaquetage, vérification, préparation, import, rollback, autorisation, état et événements |
| CLI | Implémenté : planification, envoi, réception, texte |
| Tâches d'agents, MCP, intégration | Prévu : découverte de capacités, délégation autorisée, progression, résultats, annulation ; aucun serveur MCP disponible |

Les fonctionnalités du code source ne sont pas nécessairement présentes dans v0.1.1. [État](docs/product/STATUS.md)

## Vision : Personal Computing Fabric

Un environnement distribué personnel reliant les appareils de l'utilisateur selon leurs permissions. Pistes : espace unifié et système de fichiers virtuel, recherche distribuée, partage de fonctions applicatives, ressources de calcul et matériel (inférence, rendu, compilation), automatisation événementielle, reprise de tâches et migration d'environnement, coffre chiffré avec versions et récupération, plugins de capacités, collaboration temporaire, notifications autorisées et interaction avec une seule fenêtre d'application. Les canaux de données, d'opérations, de contexte et de résultats constituent cette vision. Ces pistes ne sont ni des fonctionnalités livrées ni un calendrier garanti. NekoLattice reste autonome. [Vision](docs/product/VISION.md)

## Architecture et sécurité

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

Traits pleins : chemins existants ; pointillés : intégrations prévues. L'espace de travail distant utilise uniquement TCP ; le transport commun est une architecture cible, pas une preuve de contrôle distant via iroh.

Bureau : Tauri 2, React 19, TypeScript, Vite, Tailwind CSS. Local Bridge, Adapter et sidecar Rust assurent l'intégration locale. Noms internes conservés pour compatibilité : `nekolink-protocol` (messages, identité, sessions), `nekodrop-core` (domaine), `nekodrop-network` (TCP/iroh, trames), `nekodrop-service` (orchestration, débit, préparation du texte), `nekodrop-storage` (écriture, vérification, reprise, historique, bundles), `remote_access` (opérations distantes expérimentales).

TCP sur LAN par défaut. iroh `direct` traverse le NAT sans relais public, avec des échecs possibles en NAT restrictif ; `relay` transmet du texte chiffré via n0, mais les métadonnées de connexion sont visibles ; `off`, par défaut, désactive uniquement la réception inter-réseaux. Relais auto-hébergé et transport mobile prévus.

Identité stable, clés Ed25519 à long terme et empreintes, X25519, HKDF-SHA256, liaison d'identité signée, AEAD et fenêtre anti-rejeu. Les sessions de confiance vérifient la clé enregistrée ; les trames de fichiers lient ID de transfert, chemin et offset. SHA-256 et `.nekodrop-part` permettent la reprise. Le mode historique en clair ne permet que la réception manuelle de fichiers ordinaires, sans identité de confiance ni import sensible. Stockage des clés dans OS Keychain / Credential Manager et rotation restent à terminer.

## Intégration des agents et applications

### Bundle

`session` (résumé et reprise), `skill` (description, code, ressources ; examen et installation sans exécution automatique), `workspace` (fragment sélectionné, chemins et conflits), `agent_profile` (profil, capacités, préférences non sensibles), `config_snapshot` (configuration non sensible, migration et restauration). Préparation, vérification, plan d'import, refus d'écrasement/renommage/saut des conflits, reçu d'import et rollback conservateur dans le dossier local. Les bundles sensibles exigent une session chiffrée authentifiée ; les applications gèrent leur migration et rollback transactionnel. Ne pas inclure par défaut tokens, clés privées, identifiants ou répertoires privés entiers.

```text
bundle.json       type, version, origin, manifest
files/            payload
checksums.json    integrity checks
permissions.json permissions and import declarations
```

### Local Bridge / Adapter

`POST /bridge/request` accessible uniquement en loopback : `devices.list`, `bundle.detail`, `bundle.send`, `bundle.import`, `bundle.rollback`, `transfer.status`, `events.poll`, `actions.results`. Autorisation temporaire et révocable confirmée par l'utilisateur, clés d'idempotence, file et consultation des résultats. Exemple générique de l'export au rollback ; les véritables adaptateurs produits ne sont pas intégrés.

### Espace de travail distant (expérimental)

> [!IMPORTANT]
> L'espace de travail distant est désactivé par défaut. L'ordinateur cible n'écoute sur le port TCP 45822 qu'après que son utilisateur l'a activé dans les Réglages et a choisi un dossier partagé avec son propre sélecteur de dossiers ; l'appairage seul n'accorde aucun accès et le poste de contrôle ne peut ni choisir ni voir d'autres chemins. Les messages chiffrés authentifiés `AgentCommand` / `AgentResult` permettent les opérations sur fichiers dans le dossier partagé ; édition texte limitée à 256 KiB. Le terminal distant est un interrupteur séparé : il s'exécute avec les droits de l'utilisateur cible, sans validation par commande ni restriction au dossier partagé. Ne l'activez que pour des appareils totalement fiables et n'exposez jamais ce port sur Internet. Les pipes stdin/stdout ne sont pas un PTY : pas d'applications plein écran comme vim/top ni de redimensionnement. Le contrôle distant iroh n'est pas intégré. Permissions fines, isolation et audit sont nécessaires.

### NekoLattice MCP (prévu)

Serveur MCP local, gratuit et open source prévu pour appeler des outils, ressources et agents explicitement enregistrés et autorisés sur des appareils appairés. Découverte → autorisation utilisateur → exécution distante → progression, annulation, résultats. MCP ne remplace ni les permissions, ni l'exécution, ni l'isolation. Aucun shell arbitraire par défaut ; l'appairage seul ne devra pas conférer de droits d'exécution. Les API de modèles, appareils et relais peuvent avoir un coût. Aucun service MCP ni commande d'installation disponible.

```mermaid
flowchart LR
    A["Third-party MCP client"] -.-> M["NekoLattice MCP (planned)"]
    M -.-> P["Discovery / permissions / tasks (planned)"]
    P -.-> C["NekoLattice Core"]
    C -.-> B["Agent / tools on trusted device (planned)"]
```

Scénarios futurs : reprendre une tâche de PC sur mobile, déléguer à un autre PC, migrer un workspace par bundle, coopération humain-agent fondée sur des résultats réels. Pas encore d'ordonnanceur inter-produits complet.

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

## Plateformes et téléchargement

macOS Apple Silicon / Intel : DMG ; Windows 10/11 x64 : NSIS. Linux/headless : sidecar Rust compilable depuis les sources, sans installateur Linux de bureau officiel. Android/iOS/HarmonyOS, NAS et autres nœuds agents sont prévus. Pas d'interopérabilité native AirDrop, Quick Share ou LocalSend.

Installateurs officiels uniquement sur GitHub Releases. v0.1.1 porte le nom NekoDrop. Installateurs actuellement non signés, mises à jour limitées à une notification. Ne pas exécuter si la provenance ou le hash diffère, ou en cas d'alerte malware.

| Fichier | Plateforme |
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

Ouvrir l'application sur les deux appareils, vérifier le dossier de réception et les permissions réseau, découvrir/appairer ou utiliser code/IP, envoyer, accepter et attendre la vérification. L'acceptation automatique exige une session authentifiée et une clé publique correspondante. Entre réseaux, activer le mode réception et partager le code iroh. En cas d'échec de découverte, vérifier réseau privé Windows, accès réseau local macOS, VPN/adaptateurs virtuels, isolation du routeur et mDNS. Grands dossiers, reprise, déchiffrement en flux et limitation de débit pris en charge ; aucun benchmark reproductible suffisamment complet pour annoncer un débit maximal universel.

## Feuille de route

1. Communication de confiance : implémentée ; réduire le mode clair historique, améliorer stockage des clés et tests réels.
2. Échange de données : base implémentée ; compatibilité et véritables adaptateurs.
3. Opérations agents : espace distant expérimental, séparation des droits, validation, audit, délais et annulation.
4. NekoPapa : première tâche de bout en bout.
5. NekoBuddy : découverte, appairage, reprise ; respect du sandbox mobile et des autorisations OS.
6. Collaboration : découverte, délégation, récupération, SDK/MCP.

Artifact Attestations, Authenticode, signature/notarisation Developer ID, mises à jour signées et site officiel ne sont pas encore livrés.

## Développement et documentation

Rust stable, Node.js 22+, npm 10+, macOS 13+ ou Windows 10+ ; Linux pour la vérification des builds CI.

```bash
npm ci
npm run build
cargo test --workspace
npm run tauri dev
```

```bash
cargo run -p nekodrop-sidecar -- --help
```

CLI : `plan`, `receive`, `receive-iroh`, `send`, `text`. La réception iroh CLI ne gère pas l'appairage ; environnement contrôlé uniquement. Tester le bureau sous Tauri et sur de vrais appareils. Paquet macOS `./scripts/package-desktop.sh --dmg`, Windows `npm run package:windows -- -Bundles nsis`.

[PRODUCT](docs/product/PRODUCT.md) · [STATUS](docs/product/STATUS.md) · [ROADMAP](docs/product/ROADMAP.md) · [VISION](docs/product/VISION.md) · [ARCHITECTURE](docs/dev/ARCHITECTURE.md) · [MODULES](docs/dev/MODULES.md) · [PROTOCOL](docs/dev/PROTOCOL.md) · [SECURITY](docs/dev/SECURITY.md) · [BUNDLE](docs/dev/BUNDLE_SPEC.md) · [ADAPTER](docs/dev/ADAPTER_SPEC.md) · [DEVELOPMENT](docs/dev/DEVELOPMENT.md) · [TEST MATRIX](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) · [BRAND MIGRATION](docs/dev/BRAND_MIGRATION.md) · [CHANGELOG](CHANGELOG.md) · [INDEX](docs/README.md)

## Sécurité, confidentialité, contributions et licence

Aucun compte cloud ni stockage central des fichiers transférés nécessaire. Les relais publics voient les métadonnées de connexion. Signaler les problèmes avec version, OS, reproduction et logs expurgés, jamais de clés, tokens ou données personnelles. Signaler les vulnérabilités inédites en privé. Contributions volontaires et non rémunérées bienvenues : fork, branche depuis `develop` amont, PR vers `develop`. Discuter d'abord des changements importants. Seul le propriétaire @Hisakazu333 peut fusionner, publier et gérer les permissions ; CI réussie ne vaut pas approbation. Apache-2.0 ; les licences des composants tiers et produits supérieurs restent indépendantes.

[GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) · [Issues](https://github.com/Hisakazu333/NekoLattice/issues) · [Fork](https://github.com/Hisakazu333/NekoLattice/fork) · [CONTRIBUTING](CONTRIBUTING.md) · [GOVERNANCE](GOVERNANCE.md) · [SECURITY](SECURITY.md) · [CODE OF CONDUCT](CODE_OF_CONDUCT.md)

[Apache License 2.0](LICENSE) · [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)

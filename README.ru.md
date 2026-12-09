# NekoLattice

<p align="center">
  <img src="docs/assets/nekolattice-logo.webp" alt="NekoLattice" width="420" />
</p>

**Languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

[![CI](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Hisakazu333/NekoLattice)](https://github.com/Hisakazu333/NekoLattice/releases)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)](docs/product/STATUS.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Открытая инфраструктура связи между устройствами и персональных распределённых вычислений для людей и ИИ-агентов.**

Прямая передача файлов, папок, текста и структурированных пакетов между macOS и Windows. Экспериментальное удалённое рабочее пространство, редактирование файлов и терминал на доверенных устройствах. Автоматическое обнаружение в LAN, опциональное прямое соединение или ретрансляция iroh / QUIC; облачный диск не нужен.

NekoDrop переименован в NekoLattice, NekoLink — в NekoLattice Core / Protocol. Форматы протокола и идентификаторы устройств сохранены. Опубликованные установщики v0.1.1 имеют прежние имена. [Миграция названия](docs/dev/BRAND_MIGRATION.md)

> [!CAUTION]
> **Предупреждение безопасности (2026-12-08):** `neko-drop[.]com` не является официальным каналом распространения. В [issue #270](https://github.com/Hisakazu333/NekoLattice/issues/270) сообщается о предполагаемом присвоении имени проекта и непроверенном установщике Windows. Не скачивайте и не запускайте эти файлы, не обходите SmartScreen и не предоставляйте права администратора. Загружайте только с GitHub Releases и сверяйте `SHA256SUMS.txt`. Если подозрительный файл уже запущен, прекратите использование, отключите устройство от сети и проверьте его.

## Одна основа, три продукта

Core / Protocol объединяет идентичность устройств, сопряжение, зашифрованные сеансы, транспорт, пакеты и сообщения операций. NekoLattice — самостоятельное настольное приложение (передача реализована, удалённое пространство экспериментально). NekoPapa (настольный ИИ-агент) и NekoBuddy (мобильное обучение и ИИ-компаньон) планируют использовать эту основу; реальная интеграция продуктов и мобильная совместимость пока не реализованы. Основа не зависит от модели, агентного фреймворка или закрытых форматов данных. Инференс и планирование относятся к верхнему уровню.

## Возможности

| Функция | Состояние |
| --- | --- |
| Файлы, папки, текст | Реализовано: несколько файлов, манифесты, drag-and-drop, подтверждение, SHA-256, опциональное копирование в буфер |
| Обнаружение и межсетевой транспорт | mDNS / DNS-SD, код или IP:порт, iroh / QUIC NAT traversal, опциональный ретранслятор n0; межсетевой приём реализован |
| Доверие и надёжная передача | Постоянная идентичность, сопряжение, закрепление ключа, доверенный автоприём, постоянная очередь, ограничение скорости, отмена, пауза/продолжение, докачка, повтор, история |
| Удалённое рабочее пространство | Экспериментально, только LAN: просмотр, создание, редактирование, переименование, удаление, shell целевого устройства |
| Bundle / Local Bridge | Частично: упаковка, проверка, подготовка, импорт, откат, авторизация, состояние и события |
| CLI | Реализовано: планирование, отправка, приём, текст |
| Задачи агентов, MCP, интеграция | Планируется: обнаружение возможностей, разрешённое делегирование, прогресс, результаты, отмена; доступного MCP-сервера нет |

Функции текущего исходного кода не обязательно входят в v0.1.1. [Состояние](docs/product/STATUS.md)

## Видение: Personal Computing Fabric

Персональная распределённая среда собственных устройств, объединённых явными разрешениями. Направления исследования: единое рабочее пространство и виртуальная файловая система, распределённый поиск, общие возможности приложений, оборудование и вычисления (инференс, рендеринг, сборка), автоматизация событий, передача задач и миграция окружения, зашифрованное хранилище с версиями и восстановлением, плагины возможностей, временное сотрудничество, разрешённые уведомления и взаимодействие с отдельными окнами. Каналы данных, операций, контекста и результатов — основа концепции. Это не готовые функции и не гарантированные сроки. NekoLattice работает самостоятельно. [Видение](docs/product/VISION.md)

## Архитектура и безопасность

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

Сплошные линии — существующие пути, пунктир — планы. Удалённое пространство использует только TCP; общая транспортная архитектура является целью, а не реализованным управлением через iroh.

Настольное приложение: Tauri 2, React 19, TypeScript, Vite, Tailwind CSS. Local Bridge, Adapter, Rust sidecar — локальная интеграция. Внутренние имена сохранены: `nekolink-protocol` (сообщения, идентичность, сеансы), `nekodrop-core` (домен), `nekodrop-network` (TCP/iroh, кадры), `nekodrop-service` (оркестрация, скорость, подготовка текста), `nekodrop-storage` (запись, проверка, докачка, история, пакеты), `remote_access` (экспериментальные удалённые операции).

LAN TCP по умолчанию. iroh `direct` проходит NAT без публичного ретранслятора, строгий NAT может препятствовать соединению; `relay` передаёт шифротекст через n0, метаданные соединения видны; `off` по умолчанию отключает только межсетевой приём. Собственный ретранслятор и мобильный транспорт запланированы.

Стабильный ID, долгосрочный публичный ключ Ed25519 и отпечаток, X25519, HKDF-SHA256, подписанная привязка идентичности, AEAD и окно защиты от повторов. Доверенные сеансы проверяют сохранённый ключ; кадры привязаны к ID передачи, пути и смещению. SHA-256 и `.nekodrop-part` для докачки. Старый незашифрованный режим — только ручной приём обычных файлов, без доверенной идентичности и импорта чувствительных пакетов. Хранение ключей в OS Keychain / Credential Manager и ротация ещё не готовы.

## Интеграция агентов и приложений

### Bundle

`session` (резюме и продолжение), `skill` (описание, код, ресурсы; проверка и установка без автоисполнения), `workspace` (выбранная часть, пути и конфликты), `agent_profile` (профиль, возможности, нечувствительные предпочтения), `config_snapshot` (нечувствительная конфигурация, миграция и восстановление). Подготовка, проверка, план импорта, отказ от перезаписи/переименование/пропуск, квитанция импорта и осторожный откат в локальной области. Чувствительные пакеты требуют аутентифицированного зашифрованного сеанса. Приложения отвечают за собственную миграцию и транзакционный откат. Не включайте по умолчанию токены, закрытые ключи, учётные данные или целые приватные каталоги.

```text
bundle.json       type, version, origin, manifest
files/            payload
checksums.json    integrity checks
permissions.json permissions and import declarations
```

### Local Bridge / Adapter

Только loopback: `POST /bridge/request`. Действия: `devices.list`, `bundle.detail`, `bundle.send`, `bundle.import`, `bundle.rollback`, `transfer.status`, `events.poll`, `actions.results`. Подтверждаемая пользователем временная отзывная авторизация, ключи идемпотентности, очередь и запрос результатов. Универсальный пример адаптера показывает экспорт, авторизацию, передачу, наблюдение, импорт и откат. Реальные продуктовые адаптеры ещё не подключены.

### Удалённое пространство (экспериментально)

> [!IMPORTANT]
> Удалённое рабочее пространство по умолчанию выключено. Целевой компьютер слушает TCP-порт 45822 только после того, как его пользователь включит функцию в настройках и выберет общую папку собственным диалогом выбора папки; одно лишь сопряжение не даёт доступа, а управляющая сторона не может выбрать или увидеть другие пути. Аутентифицированные зашифрованные сообщения `AgentCommand` / `AgentResult` позволяют работать с файлами внутри общей папки, редактирование текста до 256 KiB. Удалённый терминал включается отдельно: он работает с правами целевого пользователя, без подтверждения каждой команды и без ограничения общей папкой. Включайте его только для полностью доверенных устройств и не открывайте порт в Интернет. Каналы stdin/stdout не являются PTY: нет полноэкранных vim/top и изменения размера терминала. Удалённое управление через iroh не реализовано. Нужны детальные разрешения, изоляция и аудит.

### NekoLattice MCP (планируется)

Бесплатный локальный MCP-сервер с открытым кодом для вызова явно зарегистрированных и разрешённых инструментов, ресурсов и агентов на сопряжённых устройствах. Обнаружение → разрешение пользователя → удалённое выполнение → прогресс, отмена, результат. MCP не заменяет разрешения, выполнение и изоляцию. Произвольный shell не должен предоставляться по умолчанию; сопряжение само по себе не должно давать будущие права исполнения. API моделей, устройства и ретрансляторы могут стоить денег. Сервера MCP и команды установки пока нет.

```mermaid
flowchart LR
    A["Third-party MCP client"] -.-> M["NekoLattice MCP (planned)"]
    M -.-> P["Discovery / permissions / tasks (planned)"]
    P -.-> C["NekoLattice Core"]
    C -.-> B["Agent / tools on trusted device (planned)"]
```

Будущие сценарии: продолжение задачи ПК на мобильном устройстве, делегирование другому ПК, миграция рабочего пространства через пакеты, сотрудничество человека и агента по фактическим результатам. Полноценного межпродуктового планировщика пока нет.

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

## Платформы и загрузка

macOS Apple Silicon / Intel — DMG; Windows 10/11 x64 — NSIS. Linux/headless — сборка Rust sidecar из исходников, официального настольного установщика Linux нет. Android/iOS/HarmonyOS, NAS и другие узлы агентов планируются. Нет нативной совместимости с AirDrop, Quick Share, LocalSend.

Официальные установщики только на GitHub Releases. v0.1.1 использует имя NekoDrop. Установщики не подписаны, обновления в приложении только уведомляют. Не запускайте файлы при несовпадении источника/хеша или предупреждении о вредоносном ПО.

| Файл | Платформа |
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

Откройте приложение на обоих устройствах, проверьте каталог приёма и сетевые разрешения, обнаружьте/сопрягите устройство или используйте код/IP, отправьте, подтвердите приём и дождитесь проверки. Автоприём требует аутентифицированного сеанса и совпадающего публичного ключа. Для разных сетей включите режим приёма и поделитесь кодом iroh. При проблемах обнаружения проверьте частную сеть Windows, доступ к локальной сети macOS, VPN/виртуальные адаптеры, изоляцию роутера, mDNS. Поддерживаются большие каталоги, докачка, потоковое расшифрование, ограничение скорости; достаточно полного воспроизводимого кроссплатформенного теста для общего максимума нет.

## Дорожная карта

1. Доверенная связь: реализована; ограничить старый открытый режим, улучшить хранение ключей и реальные тесты.
2. Обмен данными: основа реализована; совместимость и реальные адаптеры.
3. Операции агентов: экспериментальное пространство; разделение прав, подтверждение, аудит, тайм-аут/отмена.
4. NekoPapa: первая сквозная задача.
5. NekoBuddy: мобильное обнаружение, сопряжение, продолжение; соблюдение sandbox и разрешений ОС.
6. Сотрудничество: обнаружение возможностей, делегирование, восстановление, SDK/MCP.

Artifact Attestations, Authenticode, подпись/нотаризация Developer ID, подписанные обновления и официальный сайт ещё не поставляются.

## Разработка и документация

Rust stable, Node.js 22+, npm 10+, macOS 13+ или Windows 10+; Linux для проверки сборок CI.

```bash
npm ci
npm run build
cargo test --workspace
npm run tauri dev
```

```bash
cargo run -p nekodrop-sidecar -- --help
```

CLI: `plan`, `receive`, `receive-iroh`, `send`, `text`. CLI-приём iroh не обрабатывает сопряжение, использовать только в контролируемой среде. Проверять desktop в Tauri и на реальных устройствах. Пакет macOS `./scripts/package-desktop.sh --dmg`, Windows `npm run package:windows -- -Bundles nsis`.

[PRODUCT](docs/product/PRODUCT.md) · [STATUS](docs/product/STATUS.md) · [ROADMAP](docs/product/ROADMAP.md) · [VISION](docs/product/VISION.md) · [ARCHITECTURE](docs/dev/ARCHITECTURE.md) · [MODULES](docs/dev/MODULES.md) · [PROTOCOL](docs/dev/PROTOCOL.md) · [SECURITY](docs/dev/SECURITY.md) · [BUNDLE](docs/dev/BUNDLE_SPEC.md) · [ADAPTER](docs/dev/ADAPTER_SPEC.md) · [DEVELOPMENT](docs/dev/DEVELOPMENT.md) · [TEST MATRIX](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) · [BRAND MIGRATION](docs/dev/BRAND_MIGRATION.md) · [CHANGELOG](CHANGELOG.md) · [INDEX](docs/README.md)

## Безопасность, приватность, участие и лицензия

Не требуется облачный аккаунт или центральное хранение файлов. Публичные ретрансляторы видят метаданные соединений. В issue указывайте версию, ОС, воспроизведение и очищенные логи; не публикуйте ключи, токены и персональные данные. О неизвестных уязвимостях сообщайте конфиденциально. Добровольный неоплачиваемый вклад приветствуется: fork, ветка от upstream `develop`, PR в `develop`. Крупные изменения сначала обсуждаются. Только владелец @Hisakazu333 объединяет PR, публикует релизы и управляет разрешениями. Успех CI не равен одобрению. Apache-2.0; отдельные лицензии сторонних компонентов и верхнеуровневых продуктов сохраняются.

[GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) · [Issues](https://github.com/Hisakazu333/NekoLattice/issues) · [Fork](https://github.com/Hisakazu333/NekoLattice/fork) · [CONTRIBUTING](CONTRIBUTING.md) · [GOVERNANCE](GOVERNANCE.md) · [SECURITY](SECURITY.md) · [CODE OF CONDUCT](CODE_OF_CONDUCT.md)

[Apache License 2.0](LICENSE) · [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)

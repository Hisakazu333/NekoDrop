# NekoLattice

<p align="center">
  <img src="docs/assets/nekolattice-logo.webp" alt="NekoLattice" width="420" />
</p>

**Languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

[![CI](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Hisakazu333/NekoLattice)](https://github.com/Hisakazu333/NekoLattice/releases)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)](docs/product/STATUS.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Infraestructura de código abierto para la comunicación entre dispositivos y la computación distribuida personal, para personas y agentes de IA.**

Transfiere archivos, carpetas, texto y paquetes estructurados directamente entre macOS y Windows. Accede a espacios de trabajo remotos experimentales, edita archivos y utiliza terminales en dispositivos de confianza. Descubrimiento automático en LAN y conexiones directas o mediante relé iroh / QUIC opcionales, sin almacenamiento en la nube.

NekoDrop pasa a llamarse NekoLattice y NekoLink, NekoLattice Core / Protocol. Se conservan los formatos de comunicación y las identidades de los dispositivos. Los instaladores publicados de v0.1.1 mantienen sus nombres anteriores. [Migración de marca](docs/dev/BRAND_MIGRATION.md)

> [!CAUTION]
> **Alerta de seguridad (2026-12-08):** `neko-drop[.]com` no es un canal de distribución oficial. La [incidencia #270](https://github.com/Hisakazu333/NekoLattice/issues/270) informa de una presunta suplantación del nombre y de un instalador de Windows no verificado. No descargues ni ejecutes esos archivos, no eludas SmartScreen ni les concedas permisos de administrador. Descarga únicamente desde GitHub Releases y verifica `SHA256SUMS.txt`. Si ya ejecutaste un archivo sospechoso, deja de utilizarlo, desconecta el equipo de la red y examínalo.

## Una base, tres productos

NekoLattice Core / Protocol comparte identidad, emparejamiento, sesiones cifradas, transporte, paquetes y mensajes de operaciones. NekoLattice es la implementación de escritorio independiente (transferencia implementada, espacio remoto experimental). NekoPapa (agente de IA de escritorio) y NekoBuddy (aprendizaje y compañía de IA móvil) tienen prevista la reutilización de la base; la integración real y la interoperabilidad móvil aún no están implementadas. La infraestructura es independiente de modelos, frameworks de agentes y formatos privados; la inferencia y planificación corresponden a los productos superiores.

## Funciones

| Función | Estado |
| --- | --- |
| Archivos, carpetas y texto | Implementado: múltiples archivos, manifiestos, arrastrar y soltar, aceptación, SHA-256, copia opcional al portapapeles |
| Descubrimiento y transporte entre redes | mDNS / DNS-SD, código o IP:puerto, cruce de NAT con iroh / QUIC, relé n0 opcional; recepción entre redes implementada |
| Confianza y transferencia fiable | Identidad persistente, emparejamiento, clave pública fijada, aceptación automática de confianza, cola persistente, límites de velocidad, cancelación, pausa/reanudación, reintentos e historial |
| Espacio de trabajo remoto | Experimental, solo LAN: explorar, crear, editar, renombrar y borrar archivos, shell de destino |
| Bundle / Local Bridge | Parcial: empaquetado, verificación, preparación, importación, reversión, autorización, estado y eventos |
| CLI | Implementado: planificación, envío, recepción y texto |
| Tareas de agentes, MCP e integración | Previsto: descubrimiento de capacidades, delegación autorizada, progreso, resultados y cancelación; no hay servidor MCP disponible |

Las funciones del código fuente no están necesariamente presentes en v0.1.1. [Estado actual](docs/product/STATUS.md)

## Visión: Personal Computing Fabric

Un entorno distribuido personal que conecta los dispositivos del usuario mediante permisos explícitos. Líneas de investigación: espacio unificado y sistema de archivos virtual, búsqueda distribuida, capacidades compartidas de aplicaciones, hardware y cómputo (inferencia, renderizado, compilación), automatización por eventos, continuación de tareas y migración de entornos, bóveda cifrada con versiones y recuperación, plugins de capacidades, colaboración temporal, notificaciones autorizadas e interacción con ventanas individuales. Canales de datos, operaciones, contexto y resultados sustentan la visión. No son funciones entregadas ni fechas comprometidas. NekoLattice sigue siendo autónomo. [Visión](docs/product/VISION.md)

## Arquitectura y seguridad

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

Las líneas continuas indican rutas existentes y las discontinuas, integración prevista. El espacio remoto usa exclusivamente TCP; el transporte compartido es una arquitectura objetivo, no control remoto iroh ya implementado.

Escritorio: Tauri 2, React 19, TypeScript, Vite, Tailwind CSS. Local Bridge, Adapter y sidecar Rust permiten integración local. Nombres internos conservados: `nekolink-protocol` (mensajes, identidad, sesiones), `nekodrop-core` (dominio), `nekodrop-network` (TCP/iroh, tramas), `nekodrop-service` (orquestación, límites de velocidad, preparación de texto), `nekodrop-storage` (escritura, verificación, reanudación, historial, paquetes), `remote_access` (operaciones remotas experimentales).

TCP en LAN por defecto. iroh `direct` atraviesa NAT sin relé público, puede fallar en NAT restrictivo; `relay` reenvía datos cifrados mediante n0, con metadatos de conexión visibles; `off` desactiva por defecto solo la recepción entre redes. Relé propio y transporte móvil previstos.

Identidad estable, clave pública Ed25519 a largo plazo y huella, X25519, HKDF-SHA256, vinculación de identidad firmada, AEAD y ventana antirrepetición. Las sesiones de confianza comprueban la clave guardada; las tramas de archivo vinculan ID de transferencia, ruta y desplazamiento. SHA-256 y `.nekodrop-part` para reanudar. El modo antiguo en texto claro solo admite recepción manual de archivos ordinarios, sin identidad de confianza ni permisos de importación de paquetes sensibles. Almacenamiento en OS Keychain / Credential Manager y rotación de claves pendientes.

## Integración de agentes y aplicaciones

### Bundle

`session` (resumen y continuación), `skill` (descripción, código, recursos; revisión e instalación sin ejecución automática), `workspace` (fragmento elegido, rutas y conflictos), `agent_profile` (perfil, capacidades y preferencias no sensibles), `config_snapshot` (configuración no sensible, migración y restauración). Preparación, verificación, plan de importación, rechazo de sobrescritura/renombrado/omisión, recibo y reversión conservadora dentro del área local. Los paquetes sensibles requieren sesiones cifradas autenticadas. Cada aplicación gestiona su migración y reversión transaccional. No incluir por defecto tokens, claves privadas, credenciales o directorios privados completos.

```text
bundle.json       type, version, origin, manifest
files/            payload
checksums.json    integrity checks
permissions.json permissions and import declarations
```

### Local Bridge / Adapter

Solo loopback: `POST /bridge/request`. Acciones: `devices.list`, `bundle.detail`, `bundle.send`, `bundle.import`, `bundle.rollback`, `transfer.status`, `events.poll`, `actions.results`. Autorización temporal y revocable confirmada por el usuario, claves de idempotencia, cola y consulta de resultados. El adaptador genérico muestra exportación, autorización, envío, observación, importación y reversión. Los adaptadores reales de productos todavía no están integrados.

### Espacio de trabajo remoto (experimental)

> [!IMPORTANT]
> El espacio remoto está desactivado de forma predeterminada. El equipo de destino solo escucha en TCP 45822 después de que su usuario lo active en Ajustes y elija una carpeta compartida con su propio selector de carpetas; emparejar no concede acceso por sí solo y el lado que controla no puede elegir ni ver otras rutas. Los mensajes cifrados autenticados `AgentCommand` / `AgentResult` permiten operar archivos dentro de la carpeta compartida; edición de texto hasta 256 KiB. El terminal remoto es un interruptor aparte: se ejecuta con los privilegios del usuario de destino, sin aprobación por comando y sin la restricción de la carpeta compartida. Actívalo solo para dispositivos de plena confianza y no expongas el puerto a Internet. Las tuberías stdin/stdout no son PTY: no admiten vim/top a pantalla completa ni cambio de tamaño de terminal. El control remoto mediante iroh no está implementado. Se requieren permisos granulares, aislamiento y auditoría.

### NekoLattice MCP (previsto)

Servidor MCP gratuito, local y de código abierto para invocar herramientas, recursos y agentes registrados y autorizados explícitamente en dispositivos emparejados. Descubrimiento → autorización del usuario → ejecución remota → progreso, cancelación, resultados. MCP no sustituye permisos, ejecución ni aislamiento. Sin shell arbitrario por defecto; el emparejamiento por sí solo no deberá otorgar permisos de ejecución futuros. Las API de modelos, los dispositivos y los relés pueden generar costes. Todavía no existe servicio MCP ni comando de instalación.

```mermaid
flowchart LR
    A["Third-party MCP client"] -.-> M["NekoLattice MCP (planned)"]
    M -.-> P["Discovery / permissions / tasks (planned)"]
    P -.-> C["NekoLattice Core"]
    C -.-> B["Agent / tools on trusted device (planned)"]
```

Escenarios futuros: continuar tareas de PC en móvil, delegar a otro PC, migrar espacios mediante bundles y colaborar personas y agentes según resultados reales. Aún no hay un planificador completo entre productos.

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

## Plataformas y descarga

macOS Apple Silicon / Intel: DMG; Windows 10/11 x64: NSIS. Linux/headless: sidecar Rust compilable desde código fuente, sin instalador oficial Linux de escritorio. Android/iOS/HarmonyOS, NAS y otros nodos de agentes previstos. No es una implementación nativa interoperable con AirDrop, Quick Share o LocalSend.

Instaladores oficiales únicamente en GitHub Releases. v0.1.1 conserva el nombre NekoDrop. Los instaladores no están firmados, las actualizaciones solo notifican. No ejecutar si el origen o hash no coincide o existe una alerta de malware.

| Archivo | Plataforma |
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

Abre la aplicación en ambos equipos, comprueba carpeta de recepción y permisos de red, descubre/empareja o usa código/IP, envía, acepta y espera la verificación. La aceptación automática exige sesión autenticada y clave pública coincidente. Entre redes, habilita el modo de recepción y comparte el código iroh. Si falla el descubrimiento, revisa red privada de Windows, permiso de red local de macOS, VPN/adaptadores virtuales, aislamiento del router y mDNS. Admite directorios grandes, reanudación, descifrado en flujo y límites de velocidad; no existe un benchmark reproducible suficientemente completo para afirmar un máximo universal.

## Hoja de ruta

1. Comunicación de confianza: implementada; reducir compatibilidad en claro, mejorar almacenamiento de claves y pruebas reales.
2. Intercambio de datos: base implementada; compatibilidad y adaptadores reales.
3. Operaciones de agentes: espacio remoto experimental, separar permisos, aprobación, auditoría, tiempos de espera y cancelación.
4. NekoPapa: primera tarea de extremo a extremo.
5. NekoBuddy: descubrimiento móvil, emparejamiento y continuación; respetar sandbox y permisos del sistema.
6. Colaboración: descubrimiento, delegación, recuperación, SDK/MCP.

Artifact Attestations, Authenticode, firma/notarización Developer ID, actualizaciones firmadas y sitio oficial aún no entregados.

## Desarrollo y documentación

Rust stable, Node.js 22+, npm 10+, macOS 13+ o Windows 10+; Linux para verificación de compilación CI.

```bash
npm ci
npm run build
cargo test --workspace
npm run tauri dev
```

```bash
cargo run -p nekodrop-sidecar -- --help
```

CLI: `plan`, `receive`, `receive-iroh`, `send`, `text`. La recepción iroh del CLI no gestiona emparejamiento, utilizar solo en entornos controlados. Validar escritorio en Tauri y dispositivos reales. Paquete macOS `./scripts/package-desktop.sh --dmg`, Windows `npm run package:windows -- -Bundles nsis`.

[PRODUCT](docs/product/PRODUCT.md) · [STATUS](docs/product/STATUS.md) · [ROADMAP](docs/product/ROADMAP.md) · [VISION](docs/product/VISION.md) · [ARCHITECTURE](docs/dev/ARCHITECTURE.md) · [MODULES](docs/dev/MODULES.md) · [PROTOCOL](docs/dev/PROTOCOL.md) · [SECURITY](docs/dev/SECURITY.md) · [BUNDLE](docs/dev/BUNDLE_SPEC.md) · [ADAPTER](docs/dev/ADAPTER_SPEC.md) · [DEVELOPMENT](docs/dev/DEVELOPMENT.md) · [TEST MATRIX](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) · [BRAND MIGRATION](docs/dev/BRAND_MIGRATION.md) · [CHANGELOG](CHANGELOG.md) · [INDEX](docs/README.md)

## Seguridad, privacidad, contribuciones y licencia

No se requiere cuenta cloud ni almacenamiento central de los archivos transferidos. Los relés públicos ven metadatos de conexión. Informa problemas con versión, SO, reproducción y logs saneados; no publiques claves, tokens ni datos personales. Comunica vulnerabilidades no divulgadas en privado. Se agradecen contribuciones voluntarias y no remuneradas: fork, rama desde `develop` upstream, PR a `develop`. Discute antes los cambios grandes. Solo el propietario @Hisakazu333 fusiona PR, publica versiones y administra permisos; CI satisfactoria no equivale a aprobación. Apache-2.0; las licencias de componentes de terceros y productos superiores siguen siendo independientes.

[GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) · [Issues](https://github.com/Hisakazu333/NekoLattice/issues) · [Fork](https://github.com/Hisakazu333/NekoLattice/fork) · [CONTRIBUTING](CONTRIBUTING.md) · [GOVERNANCE](GOVERNANCE.md) · [SECURITY](SECURITY.md) · [CODE OF CONDUCT](CODE_OF_CONDUCT.md)

[Apache License 2.0](LICENSE) · [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)

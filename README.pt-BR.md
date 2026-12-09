# NekoLattice

<p align="center">
  <img src="docs/assets/nekolattice-logo.webp" alt="NekoLattice" width="420" />
</p>

**Languages:** [English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md)

[![CI](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml/badge.svg)](https://github.com/Hisakazu333/NekoLattice/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Hisakazu333/NekoLattice)](https://github.com/Hisakazu333/NekoLattice/releases)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)](docs/product/STATUS.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Infraestrutura de código aberto para comunicação entre dispositivos e computação distribuída pessoal, para pessoas e agentes de IA.**

Transfira arquivos, pastas, texto e pacotes estruturados diretamente entre macOS e Windows. Acesse espaços de trabalho remotos experimentais, edite arquivos e use o terminal em dispositivos confiáveis. Descoberta automática na LAN, conexões diretas ou retransmissão iroh / QUIC opcionais, sem armazenamento em nuvem.

NekoDrop passou a se chamar NekoLattice e NekoLink, NekoLattice Core / Protocol. Formatos de comunicação e identidades dos dispositivos são preservados. Os instaladores publicados da v0.1.1 mantêm os nomes antigos. [Migração de marca](docs/dev/BRAND_MIGRATION.md)

> [!CAUTION]
> **Alerta de segurança (2026-12-08):** `neko-drop[.]com` não é um canal oficial. A [issue #270](https://github.com/Hisakazu333/NekoLattice/issues/270) relata suspeita de uso indevido do nome e um instalador Windows não verificado. Não baixe nem execute esses arquivos, não contorne o SmartScreen e não conceda privilégios de administrador. Baixe somente pelo GitHub Releases e confira `SHA256SUMS.txt`. Caso já tenha executado um arquivo suspeito, interrompa o uso, desconecte o dispositivo da rede e faça uma análise de segurança.

## Uma base, três produtos

Core / Protocol compartilha identidade dos dispositivos, pareamento, sessões criptografadas, transporte, pacotes e mensagens de operações. NekoLattice é a implementação desktop independente (transferência implementada, espaço remoto experimental). NekoPapa (agente de IA desktop) e NekoBuddy (aprendizagem e companhia de IA móvel) planejam usar a mesma base; integração real e interoperabilidade móvel ainda não implementadas. A infraestrutura independe de modelos, frameworks de agentes e formatos privados; inferência e planejamento ficam a cargo dos produtos superiores.

## Recursos

| Recurso | Estado |
| --- | --- |
| Arquivos, pastas e texto | Implementado: múltiplos arquivos, manifestos, arrastar e soltar, confirmação, SHA-256, cópia opcional para a área de transferência |
| Descoberta e transporte entre redes | mDNS / DNS-SD, código ou IP:porta, travessia de NAT com iroh / QUIC, relay n0 opcional; recepção entre redes implementada |
| Confiança e transferência confiável | Identidade persistente, pareamento, chave pública fixada, aceitação automática confiável, fila persistente, limites de velocidade, cancelamento, pausa/retomada, tentativas e histórico |
| Espaço de trabalho remoto | Experimental, apenas LAN: explorar, criar, editar, renomear e excluir arquivos, shell do destino |
| Bundle / Local Bridge | Parcial: empacotamento, verificação, preparação, importação, reversão, autorização, estado e eventos |
| CLI | Implementado: planejamento, envio, recepção e texto |
| Tarefas de agentes, MCP e integração | Planejado: descoberta de capacidades, delegação autorizada, progresso, resultados e cancelamento; nenhum servidor MCP disponível |

Os recursos do código-fonte não estão necessariamente presentes na v0.1.1. [Estado atual](docs/product/STATUS.md)

## Visão: Personal Computing Fabric

Um ambiente distribuído pessoal que conecta dispositivos do usuário com permissões explícitas. Direções de pesquisa: espaço unificado e sistema de arquivos virtual, busca distribuída, compartilhamento de capacidades de aplicativos, hardware e computação (inferência, renderização, builds), automação por eventos, continuidade de tarefas e migração de ambientes, cofre criptografado com versões e recuperação, plugins de capacidades, colaboração temporária, notificações autorizadas e interação com janelas individuais. Canais de dados, operações, contexto e resultados sustentam a visão. Não são recursos entregues ou cronogramas garantidos. NekoLattice permanece independente. [Visão](docs/product/VISION.md)

## Arquitetura e segurança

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

Linhas contínuas representam caminhos existentes; tracejadas representam planos. O espaço remoto usa apenas TCP; o transporte comum é a arquitetura-alvo, não controle remoto via iroh já implementado.

Desktop: Tauri 2, React 19, TypeScript, Vite, Tailwind CSS. Local Bridge, Adapter e sidecar Rust fornecem integração local. Nomes internos preservados para compatibilidade: `nekolink-protocol` (mensagens, identidade, sessões), `nekodrop-core` (domínio), `nekodrop-network` (TCP/iroh, quadros), `nekodrop-service` (orquestração, limites de velocidade, preparação de texto), `nekodrop-storage` (escrita, verificação, retomada, histórico, pacotes), `remote_access` (operações remotas experimentais).

TCP na LAN por padrão. iroh `direct` atravessa NAT sem relay público, podendo falhar em NAT restritivo; `relay` encaminha dados cifrados via n0, com metadados de conexão visíveis; `off` desativa por padrão apenas a recepção entre redes. Relay próprio e transporte móvel planejados.

Identidade estável, chave pública Ed25519 de longo prazo e impressão digital, X25519, HKDF-SHA256, vínculo de identidade assinado, AEAD e janela antirreplay. Sessões confiáveis verificam a chave salva; quadros de arquivo vinculam ID da transferência, caminho e deslocamento. SHA-256 e `.nekodrop-part` permitem retomada. O modo antigo em texto claro permite apenas recepção manual de arquivos comuns, sem identidade confiável ou importação de pacotes sensíveis. Armazenamento de chaves em OS Keychain / Credential Manager e rotação ainda pendentes.

## Integração de agentes e aplicativos

### Bundle

`session` (resumo e continuidade), `skill` (descrição, código, recursos; revisão e instalação sem execução automática), `workspace` (fragmento escolhido, caminhos e conflitos), `agent_profile` (perfil, capacidades e preferências não sensíveis), `config_snapshot` (configuração não sensível, migração e restauração). Preparação, verificação, plano de importação, recusa de sobrescrita/renomeação/omissão, recibo e reversão conservadora na área de importação local. Pacotes sensíveis exigem sessão criptografada autenticada; aplicativos são responsáveis por sua migração e reversão transacional. Não incluir por padrão tokens, chaves privadas, credenciais ou diretórios privados inteiros.

```text
bundle.json       type, version, origin, manifest
files/            payload
checksums.json    integrity checks
permissions.json permissions and import declarations
```

### Local Bridge / Adapter

Somente loopback: `POST /bridge/request`. Ações: `devices.list`, `bundle.detail`, `bundle.send`, `bundle.import`, `bundle.rollback`, `transfer.status`, `events.poll`, `actions.results`. Autorização temporária e revogável confirmada pelo usuário, chaves de idempotência, fila e consulta de resultados. O adaptador genérico demonstra exportação, autorização, envio, observação, importação e reversão. Adaptadores reais dos produtos ainda não integrados.

### Espaço de trabalho remoto (experimental)

> [!IMPORTANT]
> O espaço remoto vem desativado por padrão. O computador de destino só escuta na porta TCP 45822 depois que o usuário o ativa nas Configurações e escolhe uma pasta compartilhada com o próprio seletor de pastas; o pareamento sozinho não concede acesso e o lado que controla não pode escolher nem ver outros caminhos. Mensagens criptografadas autenticadas `AgentCommand` / `AgentResult` permitem operar arquivos dentro da pasta compartilhada; edição de texto até 256 KiB. O terminal remoto é uma chave separada: executa com os privilégios do usuário de destino, sem aprovação por comando e sem a restrição da pasta compartilhada. Ative-o apenas para dispositivos plenamente confiáveis e nunca exponha a porta à internet. Pipes stdin/stdout não são PTY: sem aplicativos de tela cheia como vim/top ou redimensionamento de terminal. Controle remoto via iroh não implementado. Permissões granulares, isolamento e auditoria são necessários.

### NekoLattice MCP (planejado)

Servidor MCP gratuito, local e de código aberto para chamar ferramentas, recursos e agentes explicitamente registrados e autorizados nos dispositivos pareados. Descoberta → autorização do usuário → execução remota → progresso, cancelamento e resultados. MCP não substitui permissões, execução nem isolamento. Nenhum shell arbitrário por padrão; pareamento por si só não deverá conceder direitos futuros de execução. APIs de modelos, dispositivos e relays podem gerar custos. Ainda não existe serviço MCP nem comando de instalação.

```mermaid
flowchart LR
    A["Third-party MCP client"] -.-> M["NekoLattice MCP (planned)"]
    M -.-> P["Discovery / permissions / tasks (planned)"]
    P -.-> C["NekoLattice Core"]
    C -.-> B["Agent / tools on trusted device (planned)"]
```

Cenários futuros: continuar tarefas de PC no celular, delegar a outro PC, migrar espaços de trabalho por bundles, colaboração entre pessoas e agentes com base em resultados reais. Ainda não há um agendador completo entre produtos.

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

## Plataformas e download

macOS Apple Silicon / Intel: DMG; Windows 10/11 x64: NSIS. Linux/headless: sidecar Rust compilável do código-fonte, sem instalador desktop Linux oficial. Android/iOS/HarmonyOS, NAS e outros nós de agentes planejados. Não é interoperabilidade nativa com AirDrop, Quick Share ou LocalSend.

Instaladores oficiais somente pelo GitHub Releases. v0.1.1 conserva o nome NekoDrop. Instaladores não assinados, atualizações apenas notificam. Não execute se a origem ou hash divergir ou houver alerta de malware.

| Arquivo | Plataforma |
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

Abra o aplicativo em ambos os dispositivos, verifique pasta de recebimento e permissões de rede, descubra/pareie ou use código/IP, envie, confirme a recepção e aguarde a verificação. A aceitação automática exige sessão autenticada e chave pública correspondente. Entre redes, habilite o modo de recepção e compartilhe o código iroh. Se a descoberta falhar, verifique rede privada do Windows, acesso à rede local do macOS, VPN/adaptadores virtuais, isolamento do roteador e mDNS. Suporte a diretórios grandes, retomada, descriptografia em fluxo e limitação de velocidade; não há benchmark reproduzível suficientemente completo para afirmar um máximo universal.

## Roteiro

1. Comunicação confiável: implementada; reduzir compatibilidade em texto claro, melhorar armazenamento de chaves e testes reais.
2. Troca de dados: base implementada; compatibilidade e adaptadores reais.
3. Operações de agentes: espaço remoto experimental, separar permissões, aprovação, auditoria, timeout e cancelamento.
4. NekoPapa: primeira tarefa ponta a ponta.
5. NekoBuddy: descoberta móvel, pareamento e continuidade; respeitar sandbox e permissões do sistema.
6. Colaboração: descoberta, delegação, recuperação, SDK/MCP.

Artifact Attestations, Authenticode, assinatura/notarização Developer ID, atualizações assinadas e site oficial ainda não entregues.

## Desenvolvimento e documentação

Rust stable, Node.js 22+, npm 10+, macOS 13+ ou Windows 10+; Linux para verificação de build no CI.

```bash
npm ci
npm run build
cargo test --workspace
npm run tauri dev
```

```bash
cargo run -p nekodrop-sidecar -- --help
```

CLI: `plan`, `receive`, `receive-iroh`, `send`, `text`. Recepção iroh pela CLI não trata pareamento; usar apenas em ambiente controlado. Validar desktop no Tauri e em dispositivos reais. Pacote macOS `./scripts/package-desktop.sh --dmg`, Windows `npm run package:windows -- -Bundles nsis`.

[PRODUCT](docs/product/PRODUCT.md) · [STATUS](docs/product/STATUS.md) · [ROADMAP](docs/product/ROADMAP.md) · [VISION](docs/product/VISION.md) · [ARCHITECTURE](docs/dev/ARCHITECTURE.md) · [MODULES](docs/dev/MODULES.md) · [PROTOCOL](docs/dev/PROTOCOL.md) · [SECURITY](docs/dev/SECURITY.md) · [BUNDLE](docs/dev/BUNDLE_SPEC.md) · [ADAPTER](docs/dev/ADAPTER_SPEC.md) · [DEVELOPMENT](docs/dev/DEVELOPMENT.md) · [TEST MATRIX](docs/testing/LARGE_FILE_TRANSFER_MATRIX.md) · [BRAND MIGRATION](docs/dev/BRAND_MIGRATION.md) · [CHANGELOG](CHANGELOG.md) · [INDEX](docs/README.md)

## Segurança, privacidade, contribuição e licença

Não é necessário ter conta na nuvem nem armazenar arquivos transferidos em servidor central. Relays públicos veem metadados de conexão. Relate problemas com versão, SO, reprodução e logs higienizados; não publique chaves, tokens ou dados pessoais. Comunique vulnerabilidades não divulgadas em privado. Contribuições voluntárias e não remuneradas são bem-vindas: fork, branch a partir de `develop` upstream, PR para `develop`. Discuta mudanças grandes antes. Somente o proprietário @Hisakazu333 pode mesclar PRs, publicar versões e gerenciar permissões; CI bem-sucedido não equivale a aprovação. Apache-2.0; licenças de componentes de terceiros e produtos superiores permanecem independentes.

[GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) · [Issues](https://github.com/Hisakazu333/NekoLattice/issues) · [Fork](https://github.com/Hisakazu333/NekoLattice/fork) · [CONTRIBUTING](CONTRIBUTING.md) · [GOVERNANCE](GOVERNANCE.md) · [SECURITY](SECURITY.md) · [CODE OF CONDUCT](CODE_OF_CONDUCT.md)

[Apache License 2.0](LICENSE) · [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md)

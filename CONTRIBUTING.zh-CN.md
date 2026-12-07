# 贡献指南

[English](CONTRIBUTING.md) · [简体中文](CONTRIBUTING.zh-CN.md)

NekoLattice 面向所有开发者开放 Issue、Fork、技术讨论与 PR。参与是自愿、无薪的开源合作；不限学历，不要求固定工时，也不因贡献自动取得核心仓库权限。

仓库唯一有权合并上游 PR、管理权限与发布版本的维护者是 [@Hisakazu333](https://github.com/Hisakazu333)。社区可以评审和提出建议，但不能代替所有者作最终合并决定。完整规则见 [GOVERNANCE.md](GOVERNANCE.md)。

## 第一次参与

1. 阅读 [README](README.zh-CN.md)、[当前状态](docs/product/STATUS.md)、[路线图](docs/product/ROADMAP.md) 与 [长期愿景](docs/product/VISION.md)。从 `good first issue`、`help wanted` 或明确的 bug 中选择任务。
2. 在 Issue 中说明拟解决的问题、方案、影响范围与验证方式；大型改动先获得维护者对范围的确认，避免重复实现。
3. Fork 仓库，在自己的 Fork 创建主题分支，开发并测试；向上游 `develop` 提交 PR。
4. 维护者审查后可以要求修改、暂缓或拒绝；CI 通过不代表自动合并。最终是否合并由 @Hisakazu333 决定。

## 参与入口

- 想报告问题或提功能建议：先开 [issue](https://github.com/Hisakazu333/NekoLattice/issues) 讨论。
- 想报告安全漏洞：看[安全报告流程](SECURITY.md) 与 [安全模型](docs/dev/SECURITY.md)，不要在公开 issue 里写漏洞细节。
- 参与讨论请遵守[行为准则](CODE_OF_CONDUCT.md)。

## 项目现状

NekoLattice 处于早期 Beta，已有 macOS / Windows 文件互传、认证加密会话、TCP / iroh 跨网传输、实验远程工作区与 Bundle / Local Bridge 基础。NekoLattice Core 面向通用跨设备通信，长期探索个人分布式计算；不绑定特定 Agent 或私有应用格式。当前功能与探索方向分别以 STATUS、ROADMAP 和 VISION 为准。

最适合的 PR 是小的、边界清楚的：

**欢迎**：文档修正、翻译、真实网络测试、错误提示改进、打包脚本小修、边界清晰的 protocol / storage 改动、给已有 bug 写复现测试。

**先开 Issue 讨论**：协议或权限变更、Bundle 兼容性、真实应用 Adapter、Bridge 事件流、密钥管理、远程操作、iroh / relay / P2P、移动端及 Linux 适配、资源共享与自动化。探索方向不代表已经安排开发。

**不要直接提 PR**：大 UI 重写、绕过 NekoLattice Core 协议自加传输方式、自动导入 session / skill / workspace、默认同步密钥或隐私目录、把未完成能力写成已完成（[STATUS.md](docs/product/STATUS.md) 是状态的唯一事实来源，README 不得超出它）。

## 开发环境

| 依赖 | 版本 |
| --- | --- |
| Rust | 最新 stable（`rustup update`） |
| Node.js | ≥ 22 |
| npm | ≥ 10 |
| 平台 | macOS 13+ 或 Windows 10+（Linux 仅供 CI 构建验证） |

```bash
# 在 GitHub 点击 Fork；将 YOUR_GITHUB_ID 换成自己的用户名
git clone https://github.com/YOUR_GITHUB_ID/NekoLattice.git
cd NekoLattice
git remote add upstream https://github.com/Hisakazu333/NekoLattice.git
git fetch upstream
git switch -c fix/transfer-timeout upstream/develop
npm ci

# Tauri 桌面开发（npm run dev 仅启动前端）
npm run tauri dev

# 前端构建 / 本机桌面构建
npm run build
npm run tauri build
```

## 代码结构

```text
apps/
  desktop/        Tauri 2 桌面应用（React 19 + TypeScript + Vite）
    src/          前端：组件、状态、类型
    src-tauri/    Rust 命令层、应用状态、系统集成
  sidecar/        无 UI 的 CLI，支持文件和文本收发
crates/
  nekolink-protocol   协议库：信封、加密会话、bundle、local bridge 模型
  nekodrop-core       领域类型：设备、清单、传输任务、配对
  nekodrop-network    连接码、TCP / iroh transport、网络帧
  nekodrop-storage    路径安全、checksum、partial/resume、bundle 暂存
  nekodrop-service    收发编排：把 protocol / storage / network 串起来
docs/              按读者分组：product/ dev/ testing/ examples/ archive/
scripts/           打包与审计脚本
```

**模块边界**（改代码时不要跨层调用）：

- `nekolink-protocol` 不依赖 Tauri、React、桌面 UI。
- `nekodrop-storage` 不做网络连接，不做 UI 状态。
- `nekodrop-network` 不写入最终文件。
- 桌面前端只展示状态和发命令；文件扫描、hash、落盘、信任策略不写在前端。
- UI 改动与协议 / Rust 改动分 PR 提交。

## 分支模型与 PR

```text
Fork 的 feat/fix/docs/test/refactor/chore/<topic>
    -> upstream develop（维护者审查、CI、合并）
    -> upstream main（维护者 release PR）
    -> 官方 tag / Release
```

完成改动后：

```bash
git status
git add <本次改动文件>
git commit -m "fix(network): handle transfer timeout"
git push -u origin fix/transfer-timeout
```

在 GitHub 新建 PR，base repository 选择 `Hisakazu333/NekoLattice`、base 选择 `develop`，head 选择自己的 Fork 与主题分支。默认分支为 main，请手动核对目标。尚未完成的工作使用 Draft PR。

- 一个 PR 只做一件事；关联 Issue，说明实现与验证证据、已知限制。
- 在自己的 Fork 更新主题分支；必要时 fetch upstream 后 rebase 自己的主题分支并解决冲突。不要重写上游共享分支。
- 维护者确认通过 CI、代码审查及安全边界后方可合并；日常 PR 默认 squash。
- 所有工作分支（包括治理文档及紧急安全修复）均向 develop 提 PR；只有所有者从 develop 向 main 发起发布 PR。仅保留 main / develop 两条长期分支，每项工作一个主题分支，合并后删除。
- 发布后保留历史并同步 main，优先随下一项工作分支完成；包含历史同步的 PR 使用 merge commit 而非 squash。main 保持线性历史，禁止 reset/force push 覆盖共享 develop 或丢弃未发布改动。

## 提交规范

使用 [Conventional Commits](https://www.conventionalcommits.org/zh-hans/)，格式 `type(scope): subject`：

```text
feat(desktop): 添加传输邀请接受界面
fix(network): 修复接收线程缺少读超时导致的挂死
docs: 重写贡献指南
refactor(storage): 统一 partial 文件生命周期
test(protocol): 补齐回放窗口边界用例
chore(deps): 升级 postcss
```

常用 type：`feat` `fix` `docs` `test` `refactor` `perf` `chore`。scope 可选（crate 名或模块名）。subject 用一句话说清改动，中文或英文均可但不要混排。

## 测试与质量门

提 PR 前按范围运行下列检查，并填写实际结果。CI 会运行其规定的构建、测试与依赖审计；clippy 是额外本地质量检查。纯文档变更检查链接、事实、命令与 diff，不必声称运行了代码测试。

```bash
cargo fmt --all --check                            # 格式检查
cargo clippy --workspace --all-targets             # 静态检查
cargo test --workspace                             # Rust 全部测试
node --test apps/desktop/test/*.test.*             # 前端测试
npm run build                                      # tsc 类型检查 + vite 构建
npm audit --omit=dev
npm run security:audit
npm run test:security-audit
git diff --check
```

测试要求：

- 新逻辑配测试；修 bug 先写复现测试再修。
- `nekolink-protocol` 和 `nekodrop-storage` 是测试重点区。
- 前端测试请写行为断言，避免只对源码做正则匹配的"文本断言"。

## PR 检查清单

提 PR 前自查：

- [ ] PR 只做一件事，标题符合 Conventional Commits
- [ ] 已记录实际运行的检查、结果和未验证项
- [ ] 新增能力同步更新了 [STATUS.md](docs/product/STATUS.md)（不夸大）
- [ ] 涉及协议 / 安全模型的改动附测试证据
- [ ] 没有引入未讨论过的新依赖
- [ ] UI 改动附截图；跨平台行为说明清楚

## 文档

文档在 [docs/](docs/README.md) 按读者分组：`product/`（产品、状态、路线图）、`dev/`（开发、架构、协议、规范）、`testing/`、`examples/`、`archive/`（历史归档，不代表当前方向）。改动文档时保持索引（docs/README.md）与正文一致：

- 新功能合并后先更新 [STATUS.md](docs/product/STATUS.md)。
- README 只写用户现在能理解和能验证的能力。
- 协议细节写[协议文档](docs/dev/PROTOCOL.md)，安全边界写[安全模型](docs/dev/SECURITY.md)，bundle 规则写 [Bundle 规范](docs/dev/BUNDLE_SPEC.md)。
- 不要把 roadmap 里的东西写成已经完成。

## 发布

仅仓库所有者从 `develop` 向 `main` 发 release PR；审核并合并后：

```bash
git tag -a v0.x.0 -m "release: v0.x.0"
git push origin v0.x.0
bash scripts/package-desktop.sh        # macOS DMG
```

发布时至少记录：安装包与 SHA256、对应 commit、已验证的系统版本、已知限制。当前仍为早期 Beta：认证加密、重放窗口与跨网收件已有实现；细粒度远程权限、密钥安全存储、更多实机验证和安装包签名仍待完善。社区构建不得冒充官方安装包。

变更记录写入 [CHANGELOG.md](CHANGELOG.md)。

## 贡献来源与许可

贡献须由你原创或有权提交，并依本仓库 [Apache-2.0](LICENSE)（含第 5 条 Contribution）条款提供；保留第三方版权与许可声明。不得提交公司私有代码、未获授权的素材、密钥或真实个人数据。使用 AI 辅助开发不免除贡献者对代码来源、正确性和安全性的核查责任。对于来源不清、缺少测试或难以解释的补丁，维护者可拒绝合并。无需将版权转让给维护者，本项目当前不额外要求 CLA。

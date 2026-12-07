# Contributing to NekoLattice

[English](CONTRIBUTING.md) · [简体中文](CONTRIBUTING.zh-CN.md)

Issues, forks, technical discussion and pull requests are open to everyone. Participation is voluntary and unpaid, with no education or fixed-hours requirement. Contribution does not grant upstream write access. [@Hisakazu333](https://github.com/Hisakazu333) is the sole repository owner authorized to merge upstream PRs, manage permissions and publish releases. Community review is welcome but cannot replace the owner's final decision. See [governance](GOVERNANCE.md).

## First contribution

1. Read the [README](README.md), [status](docs/product/STATUS.md), [roadmap](docs/product/ROADMAP.md) and [vision](docs/product/VISION.md). Choose a good first issue, help wanted task or reproducible bug.
2. Describe the problem, approach, scope and verification in an issue. Confirm major changes with the owner before implementation.
3. Fork, branch from upstream develop, implement and test. Open a PR targeting develop.
4. The owner may request changes, defer or decline a PR; CI success is not approval.

Use [Issues](https://github.com/Hisakazu333/NekoLattice/issues) for bugs and proposals, [SECURITY.md](SECURITY.md) for private vulnerability reporting, and follow the [code of conduct](CODE_OF_CONDUCT.md).

## Scope

NekoLattice is early beta: desktop transfer, authenticated encrypted sessions, TCP/iroh transport, experimental remote workspace, Bundle and Local Bridge foundations. Core is application-independent.

Small documentation, localization, network testing, error messages, packaging fixes, bounded protocol/storage improvements and regression tests are welcome. Discuss protocol/permission changes, compatibility, real adapters, bridge events, key management, remote operations, relay/P2P, mobile/Linux support, shared resources and automation first. Do not submit wholesale UI rewrites, bypass the protocol, auto-import sensitive bundles, sync credentials/private directories by default or claim planned capabilities are implemented. [STATUS.md](docs/product/STATUS.md) is the implementation-status reference.

## Environment and workflow

Rust stable, Node.js 22+, npm 10+; macOS 13+ or Windows 10+. Linux is used for CI build verification.

```bash
git clone https://github.com/YOUR_GITHUB_ID/NekoLattice.git
cd NekoLattice
git remote add upstream https://github.com/Hisakazu333/NekoLattice.git
git fetch upstream
git switch -c fix/transfer-timeout upstream/develop
npm ci
npm run tauri dev
npm run build
npm run tauri build
```

Replace YOUR_GITHUB_ID with your username after forking. The browser-only frontend uses `npm run dev`.

## Module boundaries

| Module | Responsibility |
| --- | --- |
| apps/desktop/src | React frontend |
| apps/desktop/src-tauri | Rust commands, application state, OS integration |
| apps/sidecar | Headless file/text transfer |
| nekolink-protocol | Envelope, encryption, bundle and bridge contracts |
| nekodrop-core | Domain types |
| nekodrop-network | Connection codes, TCP/iroh, frames |
| nekodrop-storage | Path safety, integrity, partial/resume, staging |
| nekodrop-service | Transfer orchestration |
| docs/ · scripts/ | Documentation, packaging and audits |

Protocol must not depend on Tauri/React; storage does not connect to networks or manage UI state; network does not write final files. Frontend displays state and invokes commands, not scans, hashes, writes or decides trust. Separate unrelated UI and protocol/Rust changes.

## Branches and PRs

```text
Fork topic branch -> upstream develop -> owner release PR to main -> tag / Release
```

```bash
git status
# git add only the actual changed files
git add path/to/changed-file
git commit -m "fix(network): handle transfer timeout"
git push -u origin fix/transfer-timeout
```

In GitHub choose compare across forks: base repository Hisakazu333/NekoLattice, base develop; head repository your fork, compare your topic branch. Use draft PRs for incomplete work. One PR, one objective; include the issue, approach, evidence and limitations. Rebase your own topic branch as necessary; never rewrite upstream history. Owner approval, CI and security checks are required; ordinary topic PRs default to squash. All topic PRs, including governance and urgent security fixes, target develop. Only develop opens release PRs to main. Keep only main and develop as long-lived branches; use one topic branch per coherent change and delete it after merging. After release, synchronize main history without discarding unreleased changes, preferably in the next topic branch. A PR that includes such synchronization must use a merge commit, not squash; never force-push/reset shared develop. Main remains linear.

Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/): feat, fix, docs, test, refactor, perf, chore, with optional scope and a concise subject in English or Chinese.

## Verification

Run applicable checks and state real results, including unverified items. CI runs its build, tests and dependency audit; clippy is an additional local check. For documentation-only changes validate links, facts, commands and diffs.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
node --test apps/desktop/test/*.test.*
npm run build
npm audit --omit=dev
npm run security:audit
npm run test:security-audit
git diff --check
```

Add behavioral tests for new logic and reproduction tests for bugs. Protocol and storage are important test areas. Avoid frontend tests that merely match source text.

Before submission: one objective, Conventional Commit title, actual test results, update STATUS for new capabilities, test evidence for protocol/security changes, discuss new dependencies, screenshots for UI and cross-platform notes.

## Documentation and translations

Use [docs/README.md](docs/README.md) as the index. Product status/roadmap/vision are under docs/product; technical architecture/protocol/security/bundle contracts are under docs/dev; testing and examples have their own directories; archives are historical. Update STATUS first when a feature is merged; never describe roadmap items as completed. Maintain README language versions together for feature, security and release facts. See [translation maintenance](docs/dev/README_TRANSLATIONS.md).

## Releases

Only the owner opens release PRs from develop to main, merges, tags and publishes.

```bash
git tag -a v0.x.0 -m "release: v0.x.0"
git push origin v0.x.0
bash scripts/package-desktop.sh
```

Record installer hashes, commit, tested OS versions and known limitations; update [CHANGELOG.md](CHANGELOG.md). Early beta has authenticated encryption, replay windows and cross-network receiving; fine-grained remote permissions, secure key storage, additional device tests and signing remain unfinished. Community builds must not impersonate official releases.

## Provenance and licensing

Submit only original or authorized contributions under [Apache-2.0](LICENSE), including section 5 on contributions. Preserve third-party copyright and licenses. Never submit proprietary employer code, unauthorized assets, secrets or personal data. AI-assisted development does not remove responsibility for provenance, correctness and safety. The owner may reject unclear, untested or unexplained patches. No copyright transfer or extra CLA is currently required.

## 改动 / Summary

关联 Issue / Related issue:
解决的问题 / Problem:
实现方式 / Changes:

## 范围 / Scope

- [ ] Bug fix / 修复
- [ ] Feature / 功能
- [ ] Documentation / 文档
- [ ] Tests / 测试
- [ ] UI / 界面
- [ ] Protocol, security, dependencies or release / 协议、安全、依赖或发布（先讨论）

## 验证 / Verification

列出实际运行的命令、结果、测试环境；未运行的检查请说明原因。UI 附截图，协议改动附兼容性及回归证据。

- [ ] `git diff --check`
- [ ] `cargo fmt --all --check` / `cargo clippy --workspace --all-targets` / `cargo test --workspace`（Rust 适用时）
- [ ] `node --test apps/desktop/test/*.test.*` / `npm run build`（前端适用时）
- [ ] `npm audit --omit=dev` / `npm run security:audit`（依赖或安全适用时）
- [ ] 已说明实机验证、兼容性、权限影响及未验证项。

## 提交确认 / Contributor checklist

- [ ] 所有工作分支 PR 指向 develop；只有 develop → main 是发布 PR。 / Topic PRs target develop; only develop opens release PRs to main.
- [ ] 单一目标、已核查来源及 Apache-2.0 许可，无私有代码、凭据或个人数据。
- [ ] 已更新受影响文档，未把计划中功能描述为已完成。
- [ ] 已阅读 [贡献指南](../CONTRIBUTING.md) 和 [治理规则](../GOVERNANCE.md)，理解只有 @Hisakazu333 可以合并上游 PR；CI 通过不等于批准。

## 已知限制 / Remaining limitations


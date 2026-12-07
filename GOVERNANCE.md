# 项目治理 / Project Governance

## 维护者与决策权

NekoLattice 是 Apache-2.0 开源项目，由仓库所有者 [@Hisakazu333](https://github.com/Hisakazu333) 负责维护。社区贡献为自愿、无薪；参与不形成雇佣、股权或未来报酬承诺。贡献者保留其依法享有的版权，并按项目许可证提供贡献。

| 操作 | 社区贡献者 | @Hisakazu333 |
| --- | --- | --- |
| Issue、讨论、Fork、PR、公开评审建议 | 允许 | 允许 |
| 上游分支写入、PR 最终合并 | 不授予 | 唯一负责 |
| 正式版本 tag、Release、官方安装包发布 | 不授予 | 唯一授权，现有发布工作流代为执行 |
| 权限、保护规则、Actions、发布凭据管理 | 不授予 | 唯一负责 |

贡献、长期协作或被列为贡献者不自动取得写权限。不要开启 PR 自动合并、Merge Queue 自动合并或授予第三方 bot 合并权限。CI 通过和社区赞成均不等于合并批准。维护者本人提交的 PR 也要通过 CI 与适用规则，不以自审通过来冒充独立评审。

## 贡献流程

1. 在公开 Issue 提出问题、设计和预期结果；简单文档修正可以直接提 PR。
2. 较大功能、协议、依赖、权限、发布或安全改动先讨论边界和兼容方案，由所有者确认范围。
3. Fork → 自己的主题分支 → 上游 develop PR。注明来源、影响范围、复现、测试与未验证项。
4. 维护者检查变更，视情况邀请社区协助评审；只有所有者操作合并或关闭。
5. 发布由所有者从 develop 向 main 发 PR，并根据验收结果决定版本和发布时间。长期愿景不代表必须接受对应功能。

所有工作分支（包括维护者治理文档和紧急修复）均向 develop 提 PR；只有 develop 向 main 提发布 PR。仅保留 main / develop 两条长期分支，每项工作一个主题分支，合并后删除。发布后通过保留历史的同步合并接入 main（优先随下一主题分支完成），同步 PR 使用 merge commit，不使用 squash；不得强制重置共享分支。存在冲突或未发布改动时先处理并验证差异。

## 安全与信任边界

外部 PR 代码按不可信代码处理。只在受控、无发布密钥的环境运行测试；CI 使用 pull_request 事件、最小化令牌权限，不将外部代码放到有写权限的 pull_request_target 作业或受信自托管 Runner 中执行。对首次贡献者的 Actions 运行先审查工作流和依赖安装脚本，再由所有者批准（按仓库设置执行）。

任何敏感改动须审查授权、撤销、错误路径、数据泄露、依赖来源和跨平台行为。涉及设备配对、文件系统、远程执行、网络协议、更新与发布的变更不得绕过安全评审。禁止从外部 PR 直接发布官方安装包。未公开漏洞按 [SECURITY.md](SECURITY.md) 私下报告。

## 仓库设置验收（所有者执行）

本节是目标配置与人工核对清单；文档和 CODEOWNERS 本身不是权限控制，不能证明后台设置已完成。

- [ ] Collaborators / Manage access：确认仅所有者具有写入、维护或管理员权限；外部贡献者只使用 Fork。
- [ ] main / develop：要求 PR 和 Build and Test 成功，禁止删除及强推；main 维持线性历史。develop 的同步合并必须能保留祖先关系，因此不要求 develop 线性历史。不要给外部账号或第三方自动化授权绕过保护。
- [ ] 保留 CODEOWNERS 的所有者评审请求；只有一个所有者时，不开启阻塞其本人 PR 的必需 CODEOWNERS 自审规则。依靠权限、CI 与手动合并，不将文档约定描述成已强制执行的独立审核。
- [ ] Tags / Releases：核对 v* tag 与发布权限仅属于所有者及经授权的官方发布工作流；不公开发布凭据。
- [ ] Actions：默认最小权限；禁止 Actions 创建/批准 PR 的权限（若项目确需自动化，单独评估）；外部贡献者工作流审批选项按所有者审查要求设置。不运行来自外部 PR 的特权发布任务。
- [ ] 禁用自动合并，核对 main 采用 squash、develop 同步 PR 可使用 merge commit，不开启自动 Merge Queue。
- [ ] 开启私下漏洞报告（如 GitHub 支持），并核对可用入口。
- [ ] 使用非写权限的外部账号验收：能 Fork、能向 develop 提 PR；不能推送上游分支、合并 PR 或发布正式版本。

发现未满足项时按实际状态记录，不能仅以本文件已合并作为验收通过。

## 英文摘要

Public issues, forks, discussions, reviews and pull requests are welcome. Collaboration is voluntary and unpaid. Only the repository owner, @Hisakazu333, is authorized to merge upstream pull requests, manage permissions, or authorize official releases. All topic PRs target develop; only develop opens release PRs to main. CI and owner review are required. Do not run untrusted fork code with privileged credentials or publish releases from contributor PRs. See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

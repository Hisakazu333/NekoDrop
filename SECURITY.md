# 安全问题报告 / Security Policy

当前项目仍处于早期 Beta。最新正式发布与源码状态分别见 [Releases](https://github.com/Hisakazu333/NekoLattice/releases) 和 [STATUS.md](docs/product/STATUS.md)。优先处理当前主线及最新正式版本的安全问题；不承诺固定的维护期限或修复时间。

## 报告方式

- 未公开漏洞：优先使用 [GitHub 私下漏洞报告](https://github.com/Hisakazu333/NekoLattice/security/advisories/new)（若仓库已启用）。若入口不可用，通过 [@Hisakazu333](https://github.com/Hisakazu333) 的公开联系渠道请求私下沟通；不要将漏洞细节贴在公开 Issue。
- 已公开的仿冒站点、可疑第三方安装包或公开安全提示，可在 [Issues](https://github.com/Hisakazu333/NekoLattice/issues) 报告；请使用去活化网址，不上传可执行样本、凭据或用户私密数据。
- 提供版本与 commit、系统环境、受影响模块、最小复现、预期与实际行为、影响范围、脱敏日志或校验值；不要测试未获授权的第三方设备。
- 维护者将评估报告、协调修复与披露；希望报告者在修复或商定披露前保持漏洞细节私密。本项目暂无付费漏洞赏金计划。

## 安全边界

真实安全实现和限制见 [安全模型](docs/dev/SECURITY.md)。实验性远程工作区仅连接完全可信设备，不向公网暴露。官方安装包仅从 [GitHub Releases](https://github.com/Hisakazu333/NekoLattice/releases) 下载并核验对应 SHA-256；校验不等同于代码签名。

Report undisclosed vulnerabilities privately through GitHub private vulnerability reporting if enabled, or request a private channel from @Hisakazu333. Do not post exploit details or secrets publicly. No bounty or response-time guarantee is offered.

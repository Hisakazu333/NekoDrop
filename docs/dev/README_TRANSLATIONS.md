# README translation maintenance

The English [README](../../README.md) is the default and reference for product scope, feature status, security notices and release facts. The [Simplified Chinese version](../../README.zh-CN.md) retains the previous detailed README. Other localized versions cover the same major topics in a more compact form and reuse diagrams and command examples. Technical references are linked rather than duplicated in every language.

Maintain ten language entries: English, zh-CN, zh-TW, ja, ko, de, fr, ru, es, pt-BR. Update all versions whenever a security warning, release asset, feature status, permission boundary, or contribution rule changes. Keep product names, protocol identifiers, command syntax and historical filenames exact. Keep `[!CAUTION]` for the impersonation incident and link issue #270. Do not imply the planned MCP service is available.

Translations are initial machine-assisted drafts; native-speaker review and corrections are welcome. Do not silently label condensed versions as literal translations. Technical source of truth remains [STATUS.md](../product/STATUS.md) and the corresponding specifications.

Workflow: use one topic branch per coherent change, target `develop` for all contribution PRs, then submit a release PR from `develop` to `main`. Only the repository owner merges. Synchronize released main history back into develop without discarding unpublished changes; where possible include necessary history reconciliation in the next topic branch instead of opening redundant synchronization branches.

Before submission, check that language links are reciprocal and local links exist, diagrams and code fences remain valid, and current/planned capabilities are correctly distinguished.

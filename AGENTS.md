# Working on cubrid-cookbook-rust

Read the PRD, roadmap and local contributor guide before changing content. This planning baseline contains documents only. Recipes, CI and releases start under separately authorized work items.

Preserve the project boundary: a cookbook, not another driver, ORM or reusable framework. A recipe is a small self-contained crate that a reader can copy out and build. Do not present an unimplemented, unreleased or unverified capability as available; state its actual status and link its tracking issue.

Every recipe runs against a disposable CUBRID 11.4 database that the reader creates for it. Recipes touch only tables they create under a unique prefix and never log credentials. Record the server build and the exact driver revision or version each recipe ran against. A skipped live check is not a pass.

Apply the [organization PR review standard](https://github.com/cubrid-lab/.github/blob/main/docs/PR_REVIEW_STANDARD.md). Check the current head, applicable checks and outstanding reviews. Obtain independent review for published guidance, release notes and delivery workflows. Resolve review comments before merge.

## Human-led and bounded autonomous contributions

Human-only and human-directed AI-assisted contributions are equally welcome under the existing unclaimed-work path; no agent tool or tool-specific reviewer is required.

`good first issue` and any newcomer-reserved task are exclusively for human-led contributors, including people who direct AI assistance. Autonomous agents (external or maintainer-operated) must never claim, comment on, edit, assign, relabel, close, implement, submit PRs for, or otherwise take over or bypass existing newcomer-reserved issues. There are no exceptions, even with specific maintainer authorization. Human maintainers manage any newcomer issue lifecycle; agents may discover and report new opportunities without taking ownership or touching existing newcomer-reserved issues.

External or maintainer-operated autonomous agents may participate only on explicitly authorized, narrowly scoped, non-reserved local issues with an accountable human operator and a verified GitHub assignee. Check ownership and overlapping PRs, record acceptance criteria, affected files, non-goals and stop conditions before work, and stop when scope, permission, safety or evidence is uncertain. This is not authorization for other work, workflow privileges, merge or release. Report material agent involvement, actual checks and results, omitted checks, residual risks and the extent of human verification truthfully. No evaluation score or author/self-review replaces applicable CI, independent review or required human approval; a separate agent review may satisfy an existing independent-review requirement only where local policy permits, never a required human approval.

Preserve the planning baseline and separately authorized recipe work, isolated disposable DB and evidenced driver version; no invented availability claims. Existing local engineering, testing, security, review and release requirements remain unchanged. Record and review actual evidence from a bounded pilot before expanding autonomous participation.

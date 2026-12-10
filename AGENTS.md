# Working on cubrid-cookbook-rust

Read the PRD, roadmap and local contributor guide before changing content. This planning baseline contains documents only. Recipes, CI and releases start under separately authorized work items.

Preserve the project boundary: a cookbook, not another driver, ORM or reusable framework. A recipe is a small self-contained crate that a reader can copy out and build. Do not present an unimplemented, unreleased or unverified capability as available; state its actual status and link its tracking issue.

Every recipe runs against a disposable CUBRID 11.4 database that the reader creates for it. Recipes touch only tables they create under a unique prefix and never log credentials. Record the server build and the exact driver revision or version each recipe ran against. A skipped live check is not a pass.

Apply the [organization PR review standard](https://github.com/cubrid-lab/.github/blob/main/docs/PR_REVIEW_STANDARD.md). Check the current head, applicable checks and outstanding reviews. Obtain independent review for published guidance, release notes and delivery workflows. Resolve review comments before merge.

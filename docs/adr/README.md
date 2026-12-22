# Decision record index

A maintainer records the decision date, context, options, tradeoffs and evidence before marking an entry accepted. Replaced decisions remain discoverable. Nothing below is accepted.

| Decision awaiting evidence | State | Required evidence | Work item |
|---|---|---|---|
| [Driver dependency form while the crates are unpublished](0001-driver-dependency-form.md): pin one full `cubrid-rs` git revision, development-only | Proposed | Clean-clone build of a recipe with the pinned source revision; the update procedure | COOK-02 |
| [Web framework for the API recipe](0002-web-framework.md): axum 0.8 | Proposed; `recipes/web-api` built and exercised live on 2026-12-22 | A small API built and exercised live; maintenance and dependency review of the candidate | web API recipe |
| Self-contained recipe crates inside a verification workspace | Proposed; `getting-started` copied out and built alone on 2026-12-22 | One recipe copied out of the repository and built alone | COOK-01 |

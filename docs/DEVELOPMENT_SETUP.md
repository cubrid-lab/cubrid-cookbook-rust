# Development setup

For planning contributions, clone this repository, read the [requirements](../PRD.md) and check relative document links and issue dependencies. No Rust installation or database is required for documentation work.

For future recipe work, use a stable Rust toolchain and record the lowest version that builds the recipe. Start a disposable CUBRID 11.4 database for the recipe (for example the `cubrid/cubrid:11.4` container bound to localhost), wait until it accepts SQL (first initialization can take longer than the readiness check), and remove it when finished. Never run recipe SQL against a database you do not own. Record the exact server build, driver revision and OS in the recipe. Use ephemeral credentials and keep connection strings out of logs and issue reports. See [qualification criteria](SUPPORT_MATRIX.md).

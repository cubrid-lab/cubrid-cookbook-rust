# Disposable database and recipe layout

Every recipe runs against a CUBRID 11.4 database that you start for it, on your own machine, and remove afterwards. Nothing in this repository connects to a database you did not create for the cookbook.

## Start, wait, remove

Requires Docker. Run from the repository root:

```sh
scripts/cubrid-up.sh      # start the container, bound to 127.0.0.1 only
scripts/cubrid-wait.sh    # wait until SQL and the broker answer; prints the server build
# ... run recipes ...
scripts/cubrid-down.sh    # remove the container and its data
```

`cubrid-up.sh` refuses to reuse an existing container, so every run starts from an empty database. It labels its container `cookbook.managed=true`, and `cubrid-down.sh` removes only a container with that label: a container of the same name that something else created is left alone (choose another `COOKBOOK_CONTAINER`). The first start of an image runs `createdb`; on a slow or cold machine this takes longer than later starts, which is why `cubrid-wait.sh` waits up to 300 seconds by default (`COOKBOOK_WAIT_SECONDS`). On a warm machine with the image pulled, readiness took about 10 seconds on CUBRID 11.4.7.

The equivalent commands without the scripts:

```sh
docker run -d --name cubrid-cookbook -p 127.0.0.1:33000:33000 \
  -e CUBRID_DB=cookbook -e CUBRID_USER=cookbook -e CUBRID_PASSWORD=cookbook-local-only \
  cubrid/cubrid:11.4
docker exec cubrid-cookbook csql -u cookbook -p cookbook-local-only cookbook -c "SELECT 1"   # repeat until it succeeds
docker rm -f -v cubrid-cookbook
```

## Settings

| Variable | Read by | Default | Purpose |
|---|---|---|---|
| `CUBRID_DSN` | recipes | none; a recipe exits with a message when it is unset | Connection string, `cubrid://user:password@host:port/database` |
| `COOKBOOK_CONTAINER` | scripts | `cubrid-cookbook` | Container name |
| `CUBRID_IMAGE` | scripts | `cubrid/cubrid:11.4` | Image; override only to use a mirror of the same tag |
| `COOKBOOK_PORT` | scripts | `33000` | Host port, always bound to `127.0.0.1` |
| `COOKBOOK_DB`, `COOKBOOK_USER`, `COOKBOOK_PASSWORD` | scripts | `cookbook`, `cookbook`, `cookbook-local-only` | Database and an ordinary (non-`dba`) user created inside the container |
| `COOKBOOK_WAIT_SECONDS` | `cubrid-wait.sh` | `300` | Readiness limit |

With the defaults, set:

```sh
export CUBRID_DSN='cubrid://cookbook:cookbook-local-only@127.0.0.1:33000/cookbook'
```

The default password exists only inside a container that listens on localhost and is deleted after use. It is not a credential to reuse anywhere else. Recipes never print `CUBRID_DSN`, and their error output is written so that it does not repeat it.

## Recipe layout

```text
recipes/<topic>/
  Cargo.toml        # standalone manifest: no workspace inheritance, no path dependencies
  README.md         # prerequisites, commands, expected output from a real run, versions, relied-on behaviors
  src/main.rs       # the recipe
  expected.txt      # the exact output of a real run, compared by the live check
```

- `<topic>` is lower-case kebab case, for example `getting-started` or `sync-queries`; the crate is named `cookbook-<topic>`.
- A recipe never uses `workspace = true`, `path =` dependencies or files outside its directory, and may repeat a small helper rather than share one. `scripts/copy-out-build.sh recipes/<topic>` copies the directory to an empty temporary location and builds it there.
- The repository root becomes a Cargo workspace over `recipes/*` once the first recipe exists, only so CI can build all recipes at once.

## Tables a recipe may touch

A recipe creates every table it uses and drops it before it exits, also on failure where the connection still works. Table names start with `cookbook_<topic>_` (hyphens become underscores) and end with a suffix unique to the run, such as the process id, so two runs against the same database cannot touch each other's tables. A recipe never reads or writes a table it did not create, never uses the `dba` account and never assumes a sample database such as `demodb`.

## Live checks

`scripts/check-recipe.sh recipes/<topic>` runs one recipe against `CUBRID_DSN` and compares its output with `expected.txt`; only the `server version:` line may differ. `scripts/check-recipes.sh` runs every recipe and fails when there are no recipes, a recipe has no `expected.txt`, `CUBRID_DSN` is unset or any check fails: a skipped check is never reported as a pass. Each check prints the `cubrid-rs` revision from the recipe's manifest and the server version the recipe reported. The `Recipes` workflow runs these on every pull request and push to `main`, with read-only permissions and the database bound to `127.0.0.1`. A separate job builds every recipe outside the repository on the Rust floor named in [the support matrix](SUPPORT_MATRIX.md), with a fresh dependency resolution, so a dependency that raises the floor fails CI instead of surprising a reader.

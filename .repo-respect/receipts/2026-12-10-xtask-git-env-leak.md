# Receipt: Xtask Git Env Leak

Task:
Stop `xtask` fixture tests from acting on the real repository when the pre-commit hook runs in a linked worktree. `git_command` now clears the inherited `GIT_DIR`, `GIT_WORK_TREE` and `GIT_COMMON_DIR`, so a hook's repository selectors cannot redirect the tests' `git init`, `add`, `commit` and `config` calls. Found by the workers on flyingrobots/bunny#368 and #384, whose branches and indexes were polluted, and confirmed by the shared `.git/config` carrying `core.bare=true`, a `Bunny Test` identity and `commit.gpgsign=false`.

Files read:
xtask/src/git_helpers.rs, xtask/src/code_dojo.rs, xtask/src/topic_docs.rs, xtask/src/repo_respect.rs, CHANGELOG.md, the workers' reports

Files edited:
- `CHANGELOG.md`
- `xtask/src/git_helpers.rs`

Topic docs:
None - host tooling change, no topic chapter describes `git_command`.

Generated artifacts:
None

Checks run:
- `cargo test --locked -p xtask git_helpers` (new test failed first with `removed: []`, then passed)
- `cargo run --locked -p xtask -- code-dojo --all`
- `cargo run --locked -p xtask -- repo-respect check --staged`

Known risks:
The three `git rev-parse --show-toplevel` calls still read the ambient repository on purpose. The spawned `cargo` commands in `code_dojo.rs` still clear only `GIT_INDEX_FILE`. They are covered because every fixture git call goes through `git_command`, but a future test that calls `git` directly would reopen the leak.

Human reviewer:
James Ross, who approved fixing this in its own pull request first.

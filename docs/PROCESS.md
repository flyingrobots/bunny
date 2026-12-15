# Bunny - Process

Bunny plans its work with [Taskalisk](https://github.com/flyingrobots/taskalisk). GitHub Issues are the only plan: there is no roadmap, backlog or status file in the repository. One issue is one independently mergeable change, and one pull request closes it.

## Planning with Taskalisk

Bunny's plan is a set of GitHub issues in a fixed hierarchy: one ROADMAP issue, a milestone issue for each release train, and the task issues inside each milestone. Each issue declares its place and its prerequisites in `issue-dag/2` frontmatter, and Taskalisk compiles those declarations into a graph, ranks the tasks that are ready, and proposes a batch that can run in parallel. Table 1 shows how each Taskalisk concept appears in Bunny.

| Taskalisk concept | In Bunny |
| --- | --- |
| ROADMAP | One container issue titled `ROADMAP`. Its children are milestones. |
| Milestone | One container issue titled `Milestone: NAME` for one achievement, which in Bunny is the scope of a release, such as `Milestone: v0.8.0 Collision and Contact`. It is not Taskalisk's Release container. Its children are tasks, and a task belongs to one milestone. |
| Workstream | An informal container issue titled `Workstream: NAME`. It replaces the old goalposts as a grouping and has no roadmap role. |
| Task | One issue filed from a template in `.github/ISSUE_TEMPLATE/`, with its prerequisites in `.blocked_by`. |
| Evidence | A test, command, CI result, fixture or doc anchor that proves a claim. |

_Table 1. How Taskalisk concepts map to Bunny issues. Only milestones group the roadmap; workstreams are an optional second grouping of the same tasks._

Every issue carries a fenced `yaml` block with `.dag`, `.id`, `.kind` and, for a task, `.type` and `.blocked_by`. Run the three commands in Listing 1 from the repository root. Set `ROADMAP` to the ROADMAP issue's reference first, as `owner/repo#N`; the third command stops with a message if it is unset.

```bash
taskalisk doctor --human
taskalisk plan --human
taskalisk views render --repo . --roadmap "${ROADMAP:?set ROADMAP to the ROADMAP issue as owner/repo#N}" --human
```

_Listing 1. The three read-only Taskalisk commands (illustrative, output not shown). `doctor` reports frontmatter findings and runs before and after any issue write, `plan` prints the ranked frontier and the dispatch batch, and `views render` previews the ROADMAP and milestone views._

Taskalisk changes issues in two ways only: `taskalisk edit` records one `.blocked_by` edge, and `taskalisk create` files a new task. Every other issue write is proposed to the maintainer first and applied only once approved. A task with no recorded blockers is not thereby independent. When review or implementation finds a real prerequisite, record it with `taskalisk edit --add-edge`.

A GitHub milestone with the same name as a Milestone issue is kept for filtering and release notes, and the Milestone issue is the plan. In short, the issues are the plan, and the commands above are how you read and change it.

## Operating loop

A task moves from the compiled frontier to a merged pull request in the steps below, and the plan is recompiled after each merge so the next task comes from a fresh frontier.

1. Pick a task from the open frontier and confirm that no open pull request or branch already claims it.
2. Create the task branch, commit and push the repo-respect receipt and the planned test-plan cases, and open a draft pull request that closes the issue.
3. Write the failing test and show it failing, then implement until it passes and commit the passing change.
4. Run the local gates and self-review.
5. Get a fresh-context review. Undraft the pull request once that review returns `READY`, the acceptance criteria hold and CI is green, then wait for the review bot.
6. Merge, then recompile with `taskalisk plan`.

Every loop must preserve repo truth. If a claim is not backed by implementation, tests, CI, or an explicit evidence artifact, it is not done.

## Branches

Task branches carry the issue number, so a branch name leads back to its issue. Table 2 lists the branch patterns.

| Branch type | Pattern | Example |
| --- | --- | --- |
| Task | `<type>/<issue>-<slug>` | `feat/149-2d-rays-polygons` |
| Documentation | `docs/slug` | `docs/rewrite-process` |
| Maintenance | `maint-slug` | `maint-update-lockfile` |

_Table 2. Branch patterns. A task branch names its issue, which is how a reader finds the work a branch belongs to._

Do not use agent prefixes in branch names, commit messages, or PR titles. Do not rebase, amend or force-push. Resolve divergence with a merge. These are contributor rules verified during review and handoff; they are not presented as local hook guarantees.

## Drafts and claims

A draft pull request is Bunny's claim on a task. Commit and push the receipt and the planned test-plan cases first, so the branch differs from `main`, then open a draft pull request with `Closes flyingrobots/bunny#N` in its body before implementing a Taskalisk task, so the compiler marks the task as in flight. Undraft it only after a fresh-context review returns `READY`, the acceptance criteria hold and CI is green. A pull request that does not come from the Taskalisk frontier is opened ready for review. This is the one case where Bunny wants a draft.

## Change discipline

Each change follows the same steps, from a stated claim to a committed result, and documentation-only changes follow them too.

1. State the claim or bug in one sentence.
2. Add the smallest deterministic failing test or evidence check.
3. Implement the smallest fix that satisfies the claim.
4. Run focused verification first.
5. Broaden verification when public APIs, shared contracts, or CI behavior changed.
6. Commit the completed, passing change as its own new commit. The pre-commit hook runs the workspace tests, so the failing-test demonstration in step 2 stays uncommitted.

Documentation-only changes still need verification: Markdown lint, diff checks, and source anchors where claims are factual. A change that skips a step has no evidence for its claim.

## Documentation Source Of Truth

Current feature behavior belongs in a living reference document that is updated in place as the code changes. Historical design documents, issues, and pull requests explain why decisions happened; they must not become competing current references. A living topic chapter describes behavior that exists in `HEAD`; it must not describe intended behavior before implementation and evidence exist.

When a feature changes:

1. Write or update a proposal, RFC, or rationale note when genuine design discussion is needed.
2. Update the topic test plan before implementation with planned cases, explicit oracles, evidence type, status, and stable IDs.
3. Write failing executable evidence for the planned cases.
4. Implement the behavior.
5. Update the living topic chapter so it describes the now-landed behavior.
6. Mark planned cases as implemented evidence and record the actual test names, fixtures, or artifact anchors.
7. Leave historical design documents intact unless they are factually wrong.
8. Add a short superseded note to historical documents when readers could otherwise mistake them for current truth.
9. Keep release chronology in `CHANGELOG.md`.

Examples of living references include `docs/NUMERIC_CONSTITUTION.md`, `docs/topics/coordinate-law/`, and `docs/MATH_GEOMETRY_CAPABILITY_MAP.md`.

Durable concepts that will be changed by more than one pull request should use the topic-folder shape documented in `docs/README.md`:

```text
docs/topics/<topic>/
  README.md
  test-plan.md
  architecture.md  # optional
  rationale.md     # optional
```

`README.md` is current behavior. `test-plan.md` is current verification design. Historical proposals belong in `docs/design/`, and delivery evidence belongs in the topic test plan, `CHANGELOG.md` and the merged pull request.

Topic test plans use fenced `toml` metadata blocks as the machine-readable contract graph. Visual Markdown tables are for readers only. The local contract checker validates stable requirement IDs, case IDs, oracles, evidence types, planned versus implemented status, and implemented Rust test names:

```bash
cargo run --locked -p xtask -- topic-docs
```

## Code Dojo

The repository uses Code Dojo as its local and CI enforcement layer. Install the repo-local hooks once per clone:

```bash
bash scripts/install-githooks.sh
```

Before handoff, run:

```bash
cargo run --locked -p xtask -- code-dojo --all
```

Every pull request must add or update a repo-respect receipt under `.repo-respect/receipts/`, and every non-merge commit must reference that receipt with a `Repo-Respect-Receipt:` trailer. Create the receipt template with:

```bash
cargo run --locked -p xtask -- repo-respect receipt <short-topic>
```

Every section of the generated receipt (Task, Files read, Files edited, Topic docs, Generated artifacts, Checks run, Known risks and Human reviewer) must be filled in, or the commit-msg hook rejects the commit. Receipts are historical evidence and are never rewritten. Older receipts link to files that no longer exist, such as `ROADMAP.md` and `docs/goalposts/`, and those dead links are expected.

Local hooks check staged Rust policy, commit subject shape, universal repo-respect receipt trailers, branch receipt coverage, topic documentation contract metadata, and the full pre-push quality gate. The full gate runs workspace tests, doctests, topic-docs, and repo-respect checks. The hooks are guardrails; CI remains the final merge gate.

## Review Discipline

Self-review happens before PR and after substantial review feedback. It should look for:

* False completion labels.
* Missing rejection paths.
* Non-deterministic behavior.
* Hidden allocation claims without witnesses.
* Panics in library code.
* Docs that describe future intent as current truth.
* CI claims that do not match workflow files.

Findings are fixed with new commits. They are not hidden by softening the acceptance criteria after the fact.

## Pull Requests

A PR for a Taskalisk task starts as a draft claim and is undrafted for review as described above; any other PR is opened ready for review. A PR body must explain:

* What changed.
* Why it changed.
* The user or downstream impact.
* Any root cause for fixes.
* The exact validation commands that passed.

Merge only when CI is green, a fresh-context review has returned `READY`, review threads are resolved, no review request is open, and the active merge policy is satisfied. Workers do not merge; the coordinator or the maintainer does. A task whose frontmatter says `.type: decision` needs the maintainer's sign-off and the maintainer's own merge.

## Post-Merge Sync

After a PR lands on `main`:

1. Fetch and update local `main`.
2. Confirm the merge commit and PR state.
3. Confirm the closed issue and recompile with `taskalisk plan`, so the next task comes from a fresh frontier. Branch, PR, CI and assignment state stay in GitHub.
4. Update `CHANGELOG.md` if release-visible behavior changed.
5. Start the next task branch from current `main`.

## Release Publication

Release tags must match the publishable workspace crate version exactly: `v<workspace.package.version>`. The GitHub Release `published` event triggers `.github/workflows/release.yml`, which verifies package archives and then publishes all public Bunny crates to crates.io in dependency order.

The release workflow requires the repository secret `CARGO_REGISTRY_TOKEN` with crates.io publish permission for the Bunny crates. `xtask` is intentionally not published.

Before publishing a GitHub Release, run the release archive gate locally:

```bash
scripts/publish-crates.sh verify
```

`ALLOW_DIRTY=1` may be used only for local `verify` or `dry-run` diagnostics while preparing a PR. It passes Cargo's `--allow-dirty` flag to packaging commands and prints a warning that the mode is local-only. `publish` mode unconditionally refuses dirty worktrees, even when `ALLOW_DIRTY=1` is set.

`verify` also runs `scripts/publish-crates.sh packaged-tests`, which builds the tests of every crate from its unpacked archive (see [`topics/release-packaging`](topics/release-packaging/README.md)).

For the first crates.io publication of a Bunny version, `verify` fully packages the independent root crates and checks the package file lists for crates whose internal Bunny dependencies are not visible in the crates.io index yet. The `publish` mode still runs `cargo publish` verification for every crate after its internal dependencies have landed.

Manual workflow dispatch may run `verify`, `dry-run`, or `publish` against an explicit tag and checkout ref. Before a Bunny version exists in crates.io, `dry-run` follows the same first-publication split as `verify`; after internal dependencies exist in the registry, set `VERIFY_REGISTRY_DEPS=1` to dry-run every crate against the registry. The `publish` mode is idempotent: it skips crate versions that are already visible and retries dependency-resolution failures caused by crates.io registry propagation. The normal release path is still: merge to `main`, tag the verified release commit, publish the GitHub Release, then let the workflow push the crates.

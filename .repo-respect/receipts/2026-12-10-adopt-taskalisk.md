# Receipt: Adopt Taskalisk

Task:
Adopt Taskalisk as Bunny's planning system. Remove `ROADMAP.md`, `docs/BEARING.md` and `docs/goalposts/` (GitHub Issues are the plan), keep the compressed mesh byte profile as `docs/topics/compressed-mesh/profile-v1.md`, rewrite `docs/PROCESS.md` and `CONTRIBUTING.md` around Taskalisk, add `AGENTS.md` and the Taskalisk issue templates. The GitHub side (ROADMAP and milestone issues, frontmatter for unmodeled issues) is proposed separately and not part of this change.

Files read:
ROADMAP.md, docs/BEARING.md, docs/PROCESS.md, docs/goalposts/*, CONTRIBUTING.md, docs/README.md, docs/MATH_GEOMETRY_CAPABILITY_MAP.md, .coderabbit.yaml, .markdownlint.json
Taskalisk skill templates (`templates/issue/`), `taskalisk plan` and `taskalisk doctor` output
GitHub issues #167 to #183 and the open issue list

Files edited:

- `.github/ISSUE_TEMPLATE/bug.md`
- `.github/ISSUE_TEMPLATE/config.yml`
- `.github/ISSUE_TEMPLATE/decision.md`
- `.github/ISSUE_TEMPLATE/feature.md`
- `.github/ISSUE_TEMPLATE/investigation.md`
- `.github/ISSUE_TEMPLATE/milestone.md`
- `.github/ISSUE_TEMPLATE/release.md`
- `.github/ISSUE_TEMPLATE/research.md`
- `.github/ISSUE_TEMPLATE/roadmap.md`
- `.github/ISSUE_TEMPLATE/spike.md`
- `.github/ISSUE_TEMPLATE/task.md`
- `.github/ISSUE_TEMPLATE/workstream.md`
- `AGENTS.md`
- `CHANGELOG.md`
- `CONTRIBUTING.md`
- `README.md`
- `ROADMAP.md`
- `bunny_technical_teardown.md`
- `crates/bunny-codec/examples/decode_compressed_mesh.rs`
- `crates/bunny-codec/src/compressed.rs`
- `crates/bunny-codec/src/compressed_encode.rs`
- `crates/bunny-codec/tests/compressed_encode_tests.rs`
- `crates/bunny-codec/tests/fixtures/README.md`
- `crates/bunny-geom/README.md`
- `docs/BEARING.md`
- `docs/MATH_GEOMETRY_CAPABILITY_MAP.md`
- `docs/PROCESS.md`
- `docs/README.md`
- `docs/TECHNICAL_TEARDOWN.md`
- `docs/TESTING.md`
- `docs/VISION.md`
- `docs/goalposts/post-v0.4.0-standards-alignment.md`
- `docs/goalposts/v0.1.0-gp1.md`
- `docs/goalposts/v0.1.0-gp2.md`
- `docs/goalposts/v0.1.0-gp3.md`
- `docs/goalposts/v0.1.1-gp1.md`
- `docs/goalposts/v0.1.1-gp2.md`
- `docs/goalposts/v0.1.1-gp3.md`
- `docs/goalposts/v0.2.0-gp1.md`
- `docs/goalposts/v0.2.0-gp2.md`
- `docs/goalposts/v0.2.0-gp3.md`
- `docs/goalposts/v0.3.0-gp1.md`
- `docs/goalposts/v0.3.0-gp2.md`
- `docs/goalposts/v0.4.0-gp1.md`
- `docs/goalposts/v0.4.0-gp2.md`
- `docs/goalposts/v0.4.0-pre-gp2.md`
- `docs/topics/compressed-mesh/README.md`
- `docs/topics/compressed-mesh/profile-v1.md`
- `docs/topics/compressed-mesh/test-plan.md`

Topic docs:
docs/topics/compressed-mesh/ (README.md, test-plan.md link to the moved profile; profile-v1.md added from the GP3 goalpost note)

Generated artifacts:
`.github/ISSUE_TEMPLATE/*` copied from the Taskalisk skill templates with the repository name filled in.

Checks run:
markdownlint-cli2 on every changed Markdown file (0 errors)
wide-md --check AGENTS.md docs/PROCESS.md docs/topics/compressed-mesh/profile-v1.md
cargo fmt --all -- --check
cargo run --locked -p xtask -- topic-docs
git diff --check

Known risks:
Older repo-respect receipts still link to the deleted files. They are historical evidence and are left as written.
The PROCESS.md and AGENTS.md draft-PR rule now differs from the previous "no draft pull requests" rule, by the maintainer's decision.
No ROADMAP or milestone issue exists yet, so the README links to an issue search until it does.
Pending: human editorial pass and target-reader review of AGENTS.md and docs/PROCESS.md.

Human reviewer:
The maintainer, by instruction in the session of 2026-12-10, to adopt Taskalisk and retire the file-based roadmap.

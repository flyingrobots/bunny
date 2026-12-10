# Receipt: Sin Cos Error Sweep

Task:
Retain the sampled maximum error and its reproducer for FixedAngle::sin_cos, one slice of flyingrobots/bunny#244.

Files read:
AGENTS.md, CONTRIBUTING.md, CODE_STANDARDS.md, docs/PROCESS.md,
crates/bunny-num/tests/fixed_angle_tests.rs, crates/bunny-num/tests/ease_sine_tests.rs,
docs/topics/angle-trigonometry/README.md and its test-plan.md.

Files edited:
docs/topics/angle-trigonometry/test-plan.md,
crates/bunny-num/tests/fixed_angle_sweep_tests.rs, crates/bunny-num/tests/ease_sine_tests.rs,
crates/bunny-num/tests/sine_oracle/mod.rs, docs/topics/angle-trigonometry/README.md,
docs/topics/ease/test-plan.md

Topic docs:
The angle README gives the rerun command, sample domain, measured maxima and bound.
AT-TP-040 maps to the retained sweep. The ease test plan names the shared oracle.

Generated artifacts:
None.

Checks run:
Claim: topic-docs and repo-respect check --staged passed. The pre-commit and pre-push
Code Dojo gates passed. The initial RED witness visited zero angles (expected 4194304).
The focused native sweep visited 4194304 distinct angles and reported the first maxima
for sine and cosine at 0x3ee70c0000000000 and 0x0118f40000000000. Both are 500046572
billionths of a raw unit when rounded down. A separate 65-digit decimal sine/cosine
series reproduced the witness errors. The six existing ease tests passed after sharing the oracle. The implementation
commit passed its full native pre-commit hook.

Known risks:
The grid samples a finite number of binary angles. It cannot establish a tighter bound over every angle.

Human reviewer:
James Ross is the project maintainer. Independent review is pending.

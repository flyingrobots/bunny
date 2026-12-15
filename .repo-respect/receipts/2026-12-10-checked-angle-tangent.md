# Receipt: Checked angle tangent

Task:
Implement the checked Q32.32 tangent contract for flyingrobots/bunny#244.

Files read:
AGENTS.md, CONTRIBUTING.md, CODE_STANDARDS.md, docs/PROCESS.md,
the angle-trigonometry chapter and test plan, fixed_angle.rs, angle_oracle/mod.rs
and fixed_angle_inverse_ratio_tests.rs.

Files edited:
This receipt, docs/topics/angle-trigonometry/test-plan.md, CHANGELOG.md,
crates/bunny-num/src/fixed_angle.rs, fixed_angle/tangent.rs, fixed_q32_32.rs,
crates/bunny-num/tests/fixed_angle_tangent_tests.rs, crates/bunny-num/README.md
and docs/topics/angle-trigonometry/README.md.

Topic docs:
The angle chapter specifies the domain and proves both all-input bounds. The test-plan
contract graph records AT-REQ-030 and AT-TP-041 through AT-TP-043. The crate README links the API.

Generated artifacts:
None. The integer angle representation is unchanged.

Checks run:
Taskalisk doctor and plan, open-PR and branch inventory. Initial topic-docs,
repo-respect check --staged, and normal pre-commit and pre-push code-dojo gates passed.
The native integration test failed with E0599 before implementation and passed all three
cases after it. Crate Clippy passed. wasm-pack 0.14.0 ran all three tests successfully on
Headless Node. The independent ARM64/WASI working-tree comparison agreed bit-for-bit on
65,786 angles (60 refusals); an 85-digit oracle found a largest sampled error of 0.575621
raw units rounded upward. The all-input mathematical proof is separate from that sample.

Known risks:
Q32.32 sine and cosine lose too much precision near poles. The output range is signed and
asymmetric. Test the last overflow and first finite raw angle on both sides of both poles.

Human reviewer:
@flyingrobots

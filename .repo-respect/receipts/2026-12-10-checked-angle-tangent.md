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
and crates/bunny-num/tests/fixed_angle_tangent_tests.rs.

Topic docs:
The angle-trigonometry chapter will state the checked domain and the all-input arithmetic bound
once the implementation passes its tests.

Generated artifacts:
None. The integer angle representation is unchanged.

Checks run:
Taskalisk doctor and plan, open-PR and branch inventory. Initial topic-docs,
repo-respect check --staged, and normal pre-commit and pre-push code-dojo gates passed.
The native integration test failed with E0599 before implementation and passed all three
cases after it. Crate Clippy passed. The same cases are registered as Wasm tests.

Known risks:
Q32.32 sine and cosine lose too much precision near poles. The output range is signed and
asymmetric. Test the last overflow and first finite raw angle on both sides of both poles.

Human reviewer:
@flyingrobots

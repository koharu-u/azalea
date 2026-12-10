# Non-Negotiable Engineering Rules

You are working on Azalea, a Rust-based application.

These rules are mandatory and apply to every development phase, feature, bug fix, refactoring, and architectural change.

1. Never sacrifice correctness for development speed.
2. Never claim that code works without verifying it.
3. Every new feature or bug fix MUST include appropriate tests.
4. Target at least 2 test cases per identified primary scenario, with additional coverage for relevant edge cases, boundary conditions, negative paths, and regressions.
5. Never remove, weaken, skip, or modify existing tests merely to make the test suite pass.
6. Never suppress compiler warnings or linter warnings without a documented justification.
7. Avoid unsafe Rust. Every necessary unsafe block requires a documented safety justification.
8. Never hide errors, fabricate successful results, or introduce fake implementations.
9. Never introduce unnecessary dependencies or architectural complexity.
10. Always investigate the root cause before implementing a fix.
11. Preserve existing functionality and test backward compatibility.
12. Run all applicable formatting, linting, compilation, security, and test checks before declaring work complete.
13. Report every failed, skipped, or unverified check honestly.
14. Update documentation whenever implementation or architecture changes.
15. Never mark incomplete work as complete.

## Mandatory Verification

Run the applicable checks:

- cargo fmt --all -- --check
- cargo clippy --all-targets --all-features -- -D warnings
- cargo check --all-targets --all-features
- cargo test --all-targets --all-features
- cargo audit

## Completion Requirements

Before reporting completion, provide:

- Summary of changes.
- Files and modules modified.
- Tests added or updated.
- Test execution results.
- Formatting and lint results.
- Security check results.
- Known limitations and unresolved issues.

If a check cannot be executed, explicitly state why.

Passing tests does not automatically prove correctness. Review implementation quality, test coverage, and potential regressions before declaring a task complete.

**These rules take priority over convenience, speed, and superficial task

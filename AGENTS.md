# Repository development policy

`main` is the authoritative development branch. Direct commits and pushes are permitted. Pull requests, reviews, status checks, DCO trailers, and cryptographic commit signatures are voluntary; use `git commit -s` for maintainer commits as a convention. Do not configure branch protection or repository rulesets.

Keep automated unit, integration, functional, regression, accessibility, security, dependency, and six-platform build checks. Report main, release-tag, and update-authentication failures visibly in one consolidated GitHub issue, but do not make unrelated development depend on a passing check. Resolve failures in the affected area before calling that area verified.

Build and release each supported platform independently. Publish a platform artifact only after its own build, tests, package checks, and functional verification succeed. Local distributable macOS packages require Developer ID signing and notarization by default; explicit debug/test packages may remain unsigned and must be labeled accordingly. Keep stable release tag verification before production signing. Preserve update signature verification and runtime security controls. Retry transient failures a bounded number of times after a relevant change, and retain the failure record when retries fail.

Eligible `main` commits publish commit-bound `dev-vVERSION-SHA` prereleases automatically. Six read-only build jobs feed six separate, contents-write publisher jobs. One source-bound initializer creates the shared draft release; each publisher verifies its own package and checksum and refuses to replace different published bytes. Documentation-only pushes do not create development releases. Development direct downloads are not signed automatic-update feed entries.

Preserve supported macOS ARM64/x64, Windows x64/ARM64, and Linux x64/ARM64 targets. Do not weaken authentication, update signatures, artifact integrity checks, or platform runtime safeguards to make CI pass.

## CI scheduling policy (owner update, 2026-11-07)

This section supersedes older instructions for automatic CI coverage and publication.

Hosted native CI runs once weekly on Friday morning Pacific, and only for newly introduced version tags. Existing tags are baselined. The active workflow builds and packages supported Linux and Windows targets, performs basic final-package startup and integrity checks, and publishes each independently successful target to its matching existing public release. This publication scope reflects the owner clarification of 2026-11-12. Before claiming attempts, require an existing matching nondraft release with an uploaded matching-release Mac archive and size/SHA256 evidence; honor trusted release holds. Missing prerequisites and existing/partial native target assets skip without consuming attempts. Reject moved baseline tags; refresh all selected tag identities and readiness before the first claim. Recheck readiness and tag identity before every asset upload and record publication failures in the durable outcome, not smoke-only success. It does not run macOS builds, full regression suites, automatic retries, or release creation. It never moves tags, replaces different asset bytes, changes GitHub Latest or publishes authenticated update feeds. Windows packages are best-effort manual downloads and must not be represented as authenticated updates. macOS and existing Linux integrity rules remain intact. Legacy workflows are retained but disabled. GitHub-managed security services remain separate. Runtime authentication, signature verification, and artifact-integrity safeguards must not be weakened. Local development and release verification requirements still apply before any separately authorized publication.

Owner update, 2026-11-15: explicit release requests may dispatch the active workflow
from trusted `main` for one required exact version tag. This adds no automatic
trigger or retry and does not change the Friday schedule. Manual selection must
retain the same baseline, readiness, hold, tag-identity, claim and publication
checks; already attempted or published targets remain consumed/skipped.

## Archived legacy automation

The former custom workflows are preserved, inactive, under `.github/workflow-archive/2026-11-08/`, with original paths and archive hashes recorded in its manifest; any retirement edit retains the original hash separately. This archive supersedes older descriptions of automatic builds, retries, reporting, and release publishing. Do not move them back to `.github/workflows/`, enable, or dispatch them without a new explicit owner instruction. GitHub-managed security services remain separate and enabled.

## Gemini code audits

When a Gemini code audit is called for, review code only. Use Gemini 4 Neon High (`gemini-4-neon-high`) first. Use Gemini 4 Hydrogen High (`gemini-4-hydrogen-high`) only when Neon is explicitly unavailable (for example, a model-specific access, capacity, or quota error). If neither can run, record the audit as incomplete; don't substitute another model or provider. Record the model actually used.

Never use Gemini 3.8 Flash High (`gemini-3.8-flash-high`) for a code audit, including manual invocations or fallback.

Use the installed read-only Antigravity review runner on the review host: `codex-review review --repo . --base <baseline-commit> --task-id <task-id> --requirements-file <requirements-file> --reviewer antigravity --fallback-reviewer none --model-profile gemini`. The runner selects Neon before Hydrogen; `--fallback-reviewer none` disables fallback to a different reviewer, not the Hydrogen model. This policy does not add a required review or CI gate.

## Copilot code audits

When a Copilot code audit is explicitly called for, start with Copilot Fusion Standard. If the selected model is explicitly unavailable, try MAI Code 2 Max, then Claude Sonnet 5.5, then Grok 4.7. Stop after a successful audit; if no approved model can run, record the audit as incomplete. Record the model actually used. A Copilot audit is code-only, does not replace a Gemini audit, and is not added to Gemini-only workflows.

Fusion routes models internally. If the audit runner cannot verify that Fusion excludes Gemini 3.8 Flash, treat Fusion as unavailable and proceed to MAI Code 2 Max without sending code to Fusion. Reject any audit that reports an unauthorized model.

Use the installed read-only Copilot review runner on the review host: `codex-review review --repo . --base <baseline-commit> --task-id <task-id> --requirements-file <requirements-file> --reviewer copilot --fallback-reviewer none`. The runner enforces the listed model order; `--fallback-reviewer none` prevents switching providers.

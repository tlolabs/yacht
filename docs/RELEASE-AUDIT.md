# Release audit loop

When the maintainer requests this release audit, run **Codex → Gemini → Codex → Copilot → Codex**. The primary Codex agent coordinates reviews, makes changes, and verifies the release. External reviewers inspect read-only source snapshots. Use the normal Gemini-only policy for ordinary coding tasks.

## 1. Codex prepares and reviews the candidate

Record the starting commit, pre-existing changes, exact release intent, and one task ID in a private directory outside the repository. Keep the original requirements in a plain text file. Compare local work with current remote `main` and identify the files intended for release. Keep local evidence, credentials, build outputs, and third-party material outside the review packet. Keep the baseline, task ID, requirements, and runner state directory for both provider stages and any later attempts.

Review the complete candidate diff and affected callers. Record evidence, impact, and a verification method for every finding.

| Area | Evidence to inspect |
| --- | --- |
| Security | Untrusted CSV and presets, paths and temporary files, HTML output and preview handling, update authentication, dependency changes, and tag-to-package integrity. |
| Memory safety | Rust `unsafe` and C ABI ownership, allocation and buffer lengths, callback lifetimes, cancellation, and Swift and Qt teardown. |
| Performance | Large inputs, bounded previews, allocation and copying, UI-thread work, and cancellation latency. Compare the same workload against the baseline before making performance claims. |
| Native fit and finish | macOS and Qt behavior, keyboard and assistive technology, light and dark appearance, scaling, dialogs, file handling, and install and startup behavior. Record where a native host is needed. |

Fix substantiated findings and run the affected checks in [Testing](TESTING.md). Save the commands and their actual results.

## 2. Gemini reviews the first snapshot

Use the installed `codex-review` runner with its read-only adapter and inherited permissions. Point it at the exact candidate checkout. For a bounded code-only review, prepare a JSON array of exact UTF-8 source paths that covers the highest-risk changed code and enough context to assess it. The runner's inline limit may require a narrower scope. Record the omitted surfaces and cover them in the Codex and native checks. Freeze the candidate source until each provider invocation finishes.

Set `candidate` to the checkout, `baseline` to the original commit, and `task_id` to the recorded ID. Set `requirements`, `review_state`, and `review_paths` to the absolute paths for the requirements file, runner state directory, and JSON path list.

```sh
codex-review review --repo "$candidate" --base "$baseline" --task-id "$task_id" \
  --requirements-file "$requirements" --state-dir "$review_state" \
  --review-paths-file "$review_paths" \
  --reviewer antigravity --fallback-reviewer none --model-profile gemini \
  --test "$snapshot_check"
```

The profile selects Gemini 4 Neon High first. The runner may select Gemini 4 Hydrogen High once after a model-specific access, capacity, or quota rejection. Each `--test` takes one shell-free command that can run in the actual copied scope. Omit it when the copy lacks the dependencies or fixtures and record the independently run checks. Native and package checks run separately.

## 3. Codex assesses and fixes Gemini findings

Read `result.json` and `review.md` from the returned run directory. Record the reviewed snapshot hash, path scope, requested and selected model, provider-reported identity if available, coverage, and actual test results. Check that the report matches the captured source and approved model. A successful exit still requires inspection of coverage and validation. A source-change rejection or exhausted review budget leaves the stage incomplete unless an applicable accepted report already exists. Use the same procedure for Copilot.

Evaluate every finding against the code and requirements, including valid findings from partial reports. Record why any finding is unsubstantiated. Fix substantiated issues, rerun the relevant checks, and inspect the fixes before handing Copilot a fresh snapshot. Keep the earlier report with its original hash. If a provider is blocked, record the missing coverage and continue with the available checks.

## 4. Copilot reviews the post-Gemini candidate

Use the same baseline, task ID, requirements, and state directory. Update the exact path scope when needed to cover a fix and record the new scope. Verify the remaining completed-report budget before invoking the runner.

```sh
codex-review review --repo "$candidate" --base "$baseline" --task-id "$task_id" \
  --requirements-file "$requirements" --state-dir "$review_state" \
  --review-paths-file "$review_paths" \
  --reviewer copilot --fallback-reviewer none \
  --test "$snapshot_check"
```

The installed runner uses the ordered model policy in [AGENTS.md](../AGENTS.md). Fusion Standard requires verified exclusion of Gemini 3.8 Flash before sending source. When that exclusion cannot be verified, the runner skips Fusion and tries MAI Code 2 Max, with Claude Sonnet 5.5 and Grok 4.7 reserved for explicit model unavailability. An incomplete result or conflicting model identity cannot establish review coverage.

## 5. Codex verifies and ships the final source

Assess Copilot's findings, fix substantiated issues, and review the resulting diff and affected tests. Record which changes were made after each reviewed snapshot. Keep incomplete checks visible and distinguish an available CLI model selection from a separately reported backend identity.

Follow [Releasing YACHT](RELEASING.md) to verify the clean source version and annotated tag, build each target, and verify final package startup and integrity. For macOS, verify Developer ID, Apple notarization acceptance, stapling, and Gatekeeper on the released archive. Verify native functional and accessibility evidence by platform. Publish successful artifacts for the exact authorized tag and identify unavailable targets in the release notes. Use the guarded native workflow for eligible Windows and Linux artifacts. Preserve authenticated update controls and keep direct downloads separate from update feeds.

Confirm the remote tag points to the verified commit and compare published asset names, sizes, and SHA-256 digests with the verified artifacts. Record any incomplete provider review, target check, build, or publication with the reason.

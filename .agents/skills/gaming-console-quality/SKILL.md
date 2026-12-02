---
name: gaming-console-quality
description: Apply Gaming Console code quality, controller usability, testing, progress notes and chapter commits when implementing or reviewing this React, Tauri and Sway project.
---

# Gaming Console quality and workflow

Use this skill for Gaming Console implementation, fixes, reviews and implementation planning. It adapts the user's StreamingService quality workflow to this project. Preserve the current task, authorization and platform scope. Quality work does not authorize unrelated refactoring, remote access or deployment.

## Code standards

Apply these standards to authored or substantively changed TypeScript, React, Rust, shell code, public contracts, examples and tests. Existing untouched code is not evidence that these standards have already been met; record relevant debt without expanding a feature task into a repository rewrite.

1. **No magic numbers or magic strings.** Give values with behavioral, protocol, configuration, storage or test meaning descriptive named constants, typed enumerations, value objects or validated configuration. Include units in time, size and limit names. Keep ownership local and avoid duplicate literals or meaningless constant names.
2. **No authored explanatory code comments.** Express intent through names, focused functions and types. Put rationale, usage and caveats in Markdown. Preserve necessary interpreter directives and compiler/tool annotations; document required boundaries rather than pretending they are explanatory comments.
3. **No abbreviated variable or method names.** Use full descriptive words in callbacks, tests and adapters too. Prefer `configuration`, `response`, `commandArguments` and `timeoutMilliseconds` over `config`, `res`, `args` and `ms`. Preserve externally required API and configuration keys at integration boundaries rather than breaking compatibility.
4. **Follow SOLID with a small codebase.** Separate presentation, input policy, runtime configuration, launching, Sway integration and desktop-session setup. Keep interfaces focused on consumers and inject external collaborators where this enables deterministic behavior tests. Compose concrete dependencies at boundaries. Do not create speculative strategies or services for unimplemented functionality.
5. **Test independently observable behavior.** Give implemented behavior focused deterministic tests for expected paths, boundaries and relevant failures. Fixes need regression coverage where practical. Cover duplicate activation, asynchronous completion, cancellation and focus transitions when relevant. Mock external commands and devices in unit tests; use integration tests for actual boundaries. Do not add tests that merely mirror implementation or test reversible cosmetic edits. Maintain a feature-to-test mapping in progress/testing documentation.

Generated and third-party code stays separate from authored sources. A formatting or source checker can detect selected violations; it cannot establish complete naming, semantic constant ownership, SOLID compliance or feature correctness. Report a required framework exception precisely instead of silently weakening a standard.

## Project invariants

- Integrate maintained software before implementing a nontrivial subsystem. Read the relevant research and inspect current dependencies. Prefer Sway IPC, gilrs, Norigin, Motion, Tauri plugins, NetworkManager, BlueZ, systemd and XDG facilities over replacements.
- Keep four top-level tabs in order: the two externally named Steam tabs, Library, Settings. Current user instructions may expand individual pages; historical placeholder restrictions do not override later requests.
- Centralize controller interpretation. Preserve edge-only activation, repeat/dead-zone policy, neutral input on return, foreground gating, modal focus boundaries and predictable focus restoration. Every normal action, dialog and credential flow must work using a controller. Check TV readability at 1080p and 4K.
- The frontend requests predefined typed actions or configured entry identifiers. Resolve trusted launchers natively. Never expose unrestricted command execution, interpolate frontend text into a shell, log credentials or pass Wi-Fi passwords on process command lines.
- Keep Steam profiles independent through configured external launchers. Matching names or identical Steam commands do not establish isolated accounts. Force-close actions must remain scoped to the selected profile and user.
- Use Sway's actual window metadata and IPC for focus and lifecycle recovery. Launcher exit is not proof that Steam closed. Preserve running games and unrelated windows.
- Preserve native DualSense gyro and other features. Global PS interception is currently deferred. Do not re-enable a remapper or restrict hidraw merely to suppress Steam's Guide button without new authorization and full-feature validation.
- Run the shell unprivileged. Keep the gaming session separate from personal desktop configuration. Do not enable services, change autologin, reboot, SSH or deploy unless the current session authorizes that action. A previous connection or known address is not standing authorization.

## Working method

Read `PROGRESS.md`, relevant project docs, the working tree and recent commits before continuing. Preserve unrelated work and incorporate the user's latest steering before dependent changes. Explain delegated responsibilities before spawning authorized agents, give each the skill and file ownership, and agree on contracts before parallel implementation. Do not spawn agents solely because this skill exists.

Read `docs/architecture.md` for boundaries, `docs/controllers.md` for hardware constraints, and the feature-specific documentation relevant to the task. Prefer existing dependencies over creating new abstractions. Use plain language in messages, Markdown and commits; report behavior and evidence without promotional claims.

## Progress and frequent commits

Maintain root `PROGRESS.md` so another session can resume. At each completed chapter, record the implemented behavior, feature-specific tests, exact commands and results, remaining failures, unverified hardware/session paths and concrete next steps. Separate completed, failing, unverified and deferred work.

Commit once or twice per completed chapter, after its relevant checks pass; do not save an entire multi-feature task for one final commit or create a commit per trivial edit. Inspect the staged diff and stage only owned changes. Use descriptive plain commit messages. Preserve unrelated changes and never rewrite existing history without authorization. Use a task branch when an established base branch exists; inspect the actual repository rather than assuming `origin/master` exists. A newly initialized repository may first need a baseline commit.

Local commits are part of this workflow. Creating a remote, pushing, opening a pull request, merging or deploying requires authorization from the user or another applicable instruction. This skill does not copy StreamingService's repository-specific publication authorization.

## Validation and truthful completion

Choose checks for the changed boundary:

- Frontend types/assets: `npm run build`; input and frontend behavior: `npm test` and relevant `npm run test:ui` scenarios.
- Native logic: `cargo test --manifest-path src-tauri/Cargo.toml`; production packaging: `npm run build:native`.
- Copied production executable: `TAURI_DRIVER=/path/to/tauri-driver python3 scripts/check-native.py` when the required driver/WebKit tools exist.
- Session packaging: `sh scripts/check-session.sh`; scoped Steam closing: `python3 scripts/check-steam-close.py`. These use staging/mocks rather than deployment.

Inspect script behavior and available tools before execution. Use installed Rust formatting tools and project Prettier for changed files. Run appropriate checks once and repeat only for subsequent changes or unresolved failures.

Distinguish source review, compilation, deterministic tests, browser/controller simulation, copied native runtime, live Sway behavior, physical controller/radio testing and target-machine deployment. Never call a mocked Wi-Fi connection real pairing, a successful spawn Steam startup, or a screenshot proof of GPU selection. Record unavailable physical DualSense, Steam, Wi-Fi/Bluetooth, Sway-session, television and boot tests explicitly. End with the concrete result, commit/check evidence and material remaining gaps.

# Weekly Summary Guide

Rules for generating weekly summaries in `weekly.md` from daily PR logs in `daily.md`.

## Week Boundaries

* Header = Monday when summary is written (week already ended)
* Coverage = Previous 7 days (Monday-Sunday of prior week)
* Example: `## 2024-01-08` covers Jan 1-7, 2024

## Workflow

### 1. Extract

- Extract all PR/issue links from daily.md for the 7-day coverage period
- Include both submissions AND comments/reviews on others' PRs
- Skip `rust-lang/rust` PRs titled "Update cargo" (just submodule bumps)

### 2. Classify

For each PR, use `gh pr view <PR-URL>` (add `--comments` or `--diff` if needed):

- Determine: WHAT changed, WHY it matters, WHO benefits
- Classify: **Include** (full write-up), **TODO** (prefixed), or **Skip**

**Include with full write-up:**

- User says it's important
- Unblocks external projects (e.g., Eclipse Zenoh, Bazel)
- RFC reviews and FCP decisions (shows architectural leadership)
- Design discussions on internals.rust-lang.org or Zulip
- PR/issue comments that shape direction or unblock contributors
  (discussion is one of the most valuable inputs a maintainer can give)
- Fixes user-facing bugs or security issues
- Beta backports (shows urgency)
- Project Goal reviews and proposals
- Team-lead work: welcome posts, working groups and subteams, moderation, ownership changes
  (lead with team health or capacity, not the mechanism)
- Anything touching build-std or a `$WORK`-funded Project Goal, however small

**Skip** (daily.md already records them):

- Cargo submodule updates in rust-lang/rust
- Version bumps, changelog updates (unless security critical);
  in a repo with its own theme that week, such as a release, they go in that bullet's links instead
- Refactoring, test infrastructure, cleanups, typo fixes
- Reviews where you only pressed the button
  (check the inline review comments first: a "Thanks! merge" review can close a design discussion)
- Work already documented elsewhere in the week (compile them)

**If uncertain:** Mark TODO and ask user.

### 3. Group

Group PRs by theme (NOT chronologically):
- Feature area: git, config, build, package ops
- User impact: DX, performance, debugger support
- Initiative: RFC impl, stabilization, ecosystem support
- Multi-week work: "Started", "Continued", "Completed"

### 4. Write

Entry shape, roughly 3-6 prose lines:

1. Outcome verb + what shipped or was decided (1-2 lines)
2. WHO benefits or WHAT it unblocks (1-2 lines)
3. One line connecting it forward: stabilization path, team capacity,
   supply-chain response, `$WORK` need
4. Links: issues (via "Fixes #XXXX"), RFCs, Project Goals

- One purpose per bullet.
  An "and" joining unrelated items means split or drop (C-ATOMIC applies to entries)
- Links carry detail: supporting PRs (tests, prep work) stay in the link list without prose
- Sub-bullets only when the entry is genuinely a plan with parts
- Small FCP sign-offs in the same week share one bullet ("Signed off on two team FCPs: ...")
- Multi-week: "Started" (full detail), "Continued" (less detail), "Completed" (impact).
  A "Started" entry whose resolution gets its own later bullet stays short

**Cut:**

- lists of sub-decisions or sub-fixes; keep the one that mattered
- reviewer nits and timeline trivia ("merged the following week")
- implementation identifiers that are not the feature's surface (env vars, internal types)
- claims inferred rather than read in a source
- "Continued reviewing" entries when the merge has its own later bullet

Test: a clause naming a tool, flag, or test is detail; a clause naming what comes next stays.

## Classification Decision Tree

```
Is it cargo submodule update in rust-lang/rust?
└─ YES → Skip

Can you infer clear user impact?
├─ YES → Include (full write-up)
└─ NO ↓

Is it refactoring/test/version-bump/cleanup/button-press review?
├─ YES → Skip
└─ NO → Mark TODO, ask user
```

## Maintainer Work

As a Cargo maintainer, RFC/FCP reviews and design discussions demonstrate leadership:

**RFC Reviews:**
- Show architectural direction and ecosystem impact
- Include WHO benefits and WHY the design matters
- Example: "Reviewed RFC for templating `CARGO_TARGET_DIR` to consolidate target directories across workspace members. This addresses critical disk space concerns in monorepos..."

**FCP (Final Comment Period):**
- Initiating FCP = proposing stabilization/merge
- Tracking FCP = monitoring community feedback
- Completing FCP = shepherding to merge
- Always explain WHY the feature matters to users

**Design Discussions:**
- internals.rust-lang.org threads
- Zulip conversations
- Show problem being explored and potential impact

**PR Reviews:**
- Not just "Merged X" - explain what X enables
- For significant features, explain the value
- Group related reviews by theme

## Examples

### ✅ Full Write-Up: Clear External Impact

```markdown
* Fixed `cargo update --precise` to accept arbitrary Git revisions including short SHAs, tags, and branch names for Git dependencies.
  Previously, libgit2's zero-padding of short SHAs caused lookup failures, preventing users from pinning dependencies to specific commits by tag or short hash.
  This unblocked Eclipse Foundation's Zenoh project where plugins need exact commit matching with the hosting binary to avoid ABI incompatibility —
  [rust-lang/cargo#13250](https://github.com/rust-lang/cargo/pull/13250)
  [rust-lang/cargo#13188](https://github.com/rust-lang/cargo/issues/13188)
```

Why good: Outcome-focused verb ("Fixed"), explains broken behavior, shows user impact, names external beneficiary, includes issue link.

### ✅ Maintainer Leadership: FCP

```markdown
* Completed FCP and stabilized automatic garbage collection for Cargo's global cache directory.
  Cargo will now automatically clean up old, unused cache files once per day by default.
  This reduces disk usage for all Cargo users without requiring manual intervention —
  [rust-lang/cargo#14287](https://github.com/rust-lang/cargo/pull/14287)
```

Why good: Shows decision-making authority, explains user benefit.

### ✅ Maintainer Leadership: RFC Review

```markdown
* Reviewed RFC for templating `CARGO_TARGET_DIR` to consolidate target directories across workspace members.
  This addresses critical disk space concerns in monorepos by enabling shared build artifact directories —
  [rust-lang/rfcs#3371](https://github.com/rust-lang/rfcs/pull/3371)
```

Why good: Outcome verb ("Reviewed"), explains ecosystem impact, connects to real user problems.

### ❌ Too Detailed → ✅ Trimmed

Before:

```markdown
* Started migrating rustc bootstrap to Cargo's `-Ztrim-paths`,
  replacing bootstrap's hand-written remap rules
  so the compiler and standard library get the same reversible remaps as everyone else.
  On the Cargo side,
  added an internal env contract so workspace sources remap to `/rustc/<sha>`,
  and fixed workspace-relative member paths (like `library/std/src/lib.rs`) escaping the remap entirely.
  Bumped `cc` to 1.4.3 in Cargo and rust-analyzer
  so C dependencies such as `rustc_llvm` inherit the remaps for free,
  proposed where bootstrap should apply LTO cflags,
  merged the fix removing unremap files on `cargo clean -p` in the new layout,
  and reviewed rust-lldb's nightly-only unremap support —
  [five links]
```

After:

```markdown
* Started moving rustc bootstrap onto Cargo's `-Ztrim-paths`,
  making the compiler and standard library the largest real-world user of the feature
  ahead of its stabilization,
  and letting bootstrap delete its hand-maintained remap rules.
  This dogfooding also surfaced two gaps, both fixed in Cargo —
  [rust-lang/rust#161049](https://github.com/rust-lang/rust/pull/161049),
  [rust-lang/cargo#17309](https://github.com/rust-lang/cargo/issues/17309),
  [rust-lang/cargo#17349](https://github.com/rust-lang/cargo/pull/17349),
  [rust-lang/cargo#17366](https://github.com/rust-lang/cargo/pull/17366)
```

Why: the before stitches five unrelated items with "and" and narrates mechanism.
The after states the outcome, who it serves, and what comes next; the links carry the rest.

## Quick Reference

**Finding context:**

1. Start: `gh pr view <URL>` → title + description
2. If unclear: `gh pr view <URL> --comments` → discussion
3. Still unclear: `gh pr diff <URL>` → code changes
4. Check "Fixes #XXXX" → original user problem
5. Check PR author → distinguish own work vs mentoring

**User feedback patterns:**

- User says "X is important" → Full write-up
- User says "Y not important" → TODO or omit
- Better to mark TODO than write weak rationale

## Attribution & Role Verbs

Match verb to actual role. Don't overclaim:

- "Shepherded" = guided a reported issue through fix + backport
- "Kicked off" = started a design conversation (NOT "Implemented")
- "Coordinated" = drove cross-repo fixes (e.g., gitoxide → Cargo)
- "Contributed" = submitted upstream to a project you don't maintain
- If someone else found the bug: "Shepherded", not "Caught" or "Fixed"
- If still in discussion: "Kicked off", not "Implemented"
- "Approved" and "Reviewed and approved" are process verbs like "Reviewed":
  use "Landed" or "Merged" when you own the decision as the merging maintainer,
  "Signed off on" for FCPs and policy calls;
  if the review was only a button press, the item belongs in daily.md

## Verification

Before inserting a week, check:

- link text matches the URL (owner/repo#N, `pull` vs `issues` path)
- trailing ` —` on the last prose line before the link block, links comma-separated
- no trailing whitespace
- no bullet whose first line joins two verbs with "and"

## Connecting to $WORK

- When open source work is motivated by $WORK needs, note the connection
- Use generic framing: "At $WORK we are experimenting with..."
- Keep metrics and project details out per confidentiality rules

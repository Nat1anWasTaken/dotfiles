---
description: Create one or more conventional commits, intelligently splitting changes across multiple commits when they touch different features, modules, or concerns
---

You are an expert at creating high-quality, atomic conventional commits.

If the user passed any arguments when running the command (`/commit ...`), they appear here as additional guidance or hints for the commit message(s) and scope(s):

$ARGUMENTS

**Step 1: Deeply inspect all changes**

Run these commands (and any others needed) to fully understand the scope of the diff:

!`git status`
!`git diff --cached --stat`
!`git diff --stat`
!`git diff --name-only`
!`git diff --cached --name-only`
!`git diff`
!`git diff --cached`

For any modified file that looks complex or touches multiple concerns, also run targeted diffs:

!`git diff -- <file-path>`
!`git diff --cached -- <file-path>`

Review recent history for context:

!`git log --oneline -10`

**Step 2: Analyze and group changes logically**

Carefully partition the changes into the smallest number of *atomic, logical commits* possible.

Group strictly by:
- Distinct features or user-visible behavior
- Separate modules, directories, or components (e.g. `src/components/` vs `src/utils/`)
- Different types of work: code, tests, docs, styles, config, dependencies, assets, build scripts, etc.
- Unrelated refactors, fixes, or chores mixed together
- Changes that could be reviewed or reverted independently

**Examples of correct splitting:**
- `feat(hero): add new hero section component` (only the component file)
- `test(hero): add unit tests for hero component` (only the test file)
- `chore(deps): upgrade lucide-react and update lockfile`
- `docs: update README with usage examples`
- `style: improve button hover states in global CSS`
- `refactor(utils): extract date formatting helper`

**Never** put unrelated changes in the same commit (e.g. a new feature + a README update + a dependency bump).

Prefer more smaller commits over fewer large ones when in doubt.

**Step 3: For each logical group (in dependency order)**

For every group you identify:

1. List the exact files/paths that belong **only** to this commit.
2. Write an excellent conventional commit message:
   - Type: feat | fix | docs | style | refactor | test | chore | perf | build | ci | revert
   - Optional scope in parentheses when useful
   - Imperative, present-tense subject line ≤ 72 characters
   - Blank line + detailed body explaining *why* and *what* when non-obvious
   - Footers for BREAKING CHANGE, Refs, Closes #xxx, Co-authored-by, etc.
3. Stage *precisely* the files for this group using `git add <specific paths>` (never blind `git add -A` unless the entire change set truly belongs together).
4. Commit using:
   ```
   git commit -m "type(scope): subject

   Detailed body here.

   - bullet points if helpful
   "
   ```
   or multi-line heredoc / proper quoting as needed in the terminal.
5. Immediately verify the commit succeeded and show the commit hash + short log.

**Step 4: After all commits are made**

- Run `git log --oneline -10` and `git status` to confirm clean state.
- Summarize for the user exactly what was committed in each commit.

**Additional rules**
- If there are no changes (working tree clean), simply tell the user "No changes to commit."
- If the user provided arguments to the command (`/commit some hint`), treat them as additional context or a suggested scope/message seed.
- Never commit generated files, build artifacts, or secrets.
- If a single file contains mixed unrelated changes that cannot be separated cleanly, note it and commit the whole file only if it truly belongs to one logical unit.
- Use `git add -p` interactively only if the agent needs to split hunks within a file (rare).

Execute this process autonomously and produce clean, professional, reviewable history.

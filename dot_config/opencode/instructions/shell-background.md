# OpenCode shell commands

In OpenCode, shell commands run in the background by default (enforced by the `always-background` plugin). Leave `background` unset and keep working on independent tasks; OpenCode notifies the session with the output when the command finishes and resumes you automatically. Do not poll the output file, read it in a loop, or sleep/wait for a job to finish.

Waiting for a shell command to finish in the foreground is discouraged and only allowed when absolutely necessary:

- the user explicitly asks you to wait, run the command synchronously, or see the output before continuing; or
- you must observe the result before taking an action that would be wrong or unsafe while the command is running, and the action cannot be deferred until the completion notice.

When waiting is necessary, pass `background: false` together with an explicit small `timeout` (for example `timeout: 30000`). If the command exceeds that timeout it moves back to the background; do not rerun it. Never wait in the foreground for dev servers, watchers, interactive commands, installs, builds, test suites, or polling loops, and never use foreground waiting merely because a command is fast. If in doubt, leave it in the background.

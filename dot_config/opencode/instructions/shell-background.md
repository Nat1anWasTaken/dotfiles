# OpenCode shell commands

In OpenCode, shell commands always run in the background (enforced by the `always-background` plugin, which forces `background: true`; there is no foreground opt-out). Leave `background` unset and keep working on independent tasks; OpenCode notifies the session with the output when the command finishes and resumes you automatically. Do not poll the output file, read it in a loop, or sleep/wait for a job to finish.

Never try to wait for a shell command in the foreground, including by passing `background: false` or a short `timeout`: the plugin overrides `background` to `true` regardless. Never block on dev servers, watchers, interactive commands, installs, builds, test suites, or polling loops. If a command fails and its output is needed, read its output file after the completion notice; do not rerun the command just to see it sooner.

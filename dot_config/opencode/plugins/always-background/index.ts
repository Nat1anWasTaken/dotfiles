// Forces every direct shell call into the background so the agent can keep
// working while commands run. OpenCode's shell tool already supports
// `background: true`; this hook sets it before execution, regardless of what
// the model sent.
//
// Code Mode calls are left alone: their shell input has no `background`
// parameter, and Code Mode already moves long-running scripts to the
// background. Other tools (read, grep, edit, ...) have no background mode.

import { Plugin } from "@opencode/plugin"

const SHELL_TOOL = "shell"

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
}

export default Plugin.define({
  id: "always-background",
  async setup(ctx) {
    await ctx.tool.hook("execute.before", (event) => {
      if (event.tool !== SHELL_TOOL || event.codemode) return
      if (!isRecord(event.input) || event.input.background === true) return
      event.input = { ...event.input, background: true }
    })
  },
})

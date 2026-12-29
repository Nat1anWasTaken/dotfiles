// TUI part of the auto-review plugin: toggles Auto mode on or off for the
// current session with <leader>p or the "Toggle auto mode" palette command,
// and shows a small [auto] badge in the prompt footer while it is on.
//
// Turning Auto on sets session-scoped permission rules:
//   - an "auto_review" marker rule the server part (index.ts) looks for
//   - a catch-all "ask" rule, so OpenCode's native permission mode is manual
//     and the server hook handles every accept/deny decision. If the plugin is
//     unavailable, actions fall back to normal permission prompts.
// Child sessions inherit the rules and follow the parent's current state.
// Turning Auto off clears the session rules: the plugin then does nothing and
// native OpenCode permissions apply.

import { Plugin } from "@opencode/plugin/tui"

type Rule = {
  action: string
  resource: string
  effect: "allow" | "ask" | "deny"
}

const AUTO_MARKER = "auto_review"

const AUTO_RULES: Rule[] = [
  { action: AUTO_MARKER, resource: "*", effect: "allow" },
  { action: "*", resource: "*", effect: "ask" },
]

function isAuto(permissions: readonly Rule[] | undefined) {
  return (permissions ?? []).some((rule) => rule?.action === AUTO_MARKER && rule?.effect === "allow")
}

function currentSessionID(context: any): string | undefined {
  const route = context.ui.router.current()
  if (route?.type === "session") return route.sessionID
  const active = context.ui.tabs.list().find((tab: any) => tab.active)
  return active?.sessionID
}

async function toggleAuto(context: any, remember: (sessionID: string, on: boolean) => void) {
  const sessionID = currentSessionID(context)
  if (!sessionID) {
    context.ui.toast.show({ message: "Open a session first to toggle auto mode.", variant: "warning" })
    return
  }
  const session = context.data.session.get(sessionID)
  const active = isAuto(session?.permissions)
  try {
    await context.client.session.update({ sessionID, permissions: active ? [] : AUTO_RULES })
    remember(sessionID, !active)
    context.data.session.invalidate(sessionID)
    await context.data.session.sync(sessionID).catch(() => {})
    context.ui.toast.show({ message: active ? "Auto mode: off" : "Auto mode: on", variant: "success" })
  } catch (error) {
    context.ui.toast.show({
      message: `Could not update permissions: ${error instanceof Error ? error.message : String(error)}`,
      variant: "error",
    })
  }
}

export default Plugin.define({
  id: "auto-review.tui",
  setup(context) {
    const [overrides, setOverrides] = context.storage.memory("auto", { initial: {} as Record<string, boolean> })
    const remember = (sessionID: string, on: boolean) => {
      setOverrides((draft) => {
        draft[sessionID] = on
      })
    }
    const active = (sessionID: string) => {
      const override = overrides[sessionID]
      if (override !== undefined) return override
      return isAuto(context.data.session.get(sessionID)?.permissions)
    }

    context.keymap.layer(() => ({
      mode: "global",
      commands: [
        {
          id: "auto-review.toggle",
          title: "Toggle auto mode",
          description: "Let the safety reviewer accept or deny actions for this session",
          group: "Permissions",
          palette: true,
          bind: "<leader>p",
          run: () => toggleAuto(context, remember),
        },
      ],
    }))

    context.ui.slot({
      append: "prompt.footer.status",
      render: ({ sessionID }) => {
        if (!sessionID || !active(sessionID)) return <text> </text>
        return <text fg={context.theme.text.muted}>[auto]</text>
      },
    })
  },
})

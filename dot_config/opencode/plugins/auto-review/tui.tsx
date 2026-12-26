// TUI part of the auto-review plugin: adds /permissions to switch the current
// session's permission mode, plus a small footer indicator showing the mode.
//
// Modes are stored as session-scoped permission rules, so they persist with the
// session, are inherited by child sessions, and work with OpenCode's normal
// rule evaluation. The "auto" mode sets a custom "auto_review" rule that the
// server part (index.ts) looks for.

import { Plugin } from "@opencode/plugin/tui"

type Mode = "auto" | "ask" | "readonly" | "allow"

type Rule = {
  action: string
  resource: string
  effect: "allow" | "ask" | "deny"
}

const AUTO_MARKER = "auto_review"

const MODES: Array<{ value: Mode; title: string; description: string }> = [
  { value: "auto", title: "Auto", description: "Routine actions run; a safety reviewer asks before risky ones" },
  { value: "ask", title: "Ask first", description: "Ask before shell, edits, web fetches, and MCP tools" },
  { value: "readonly", title: "Read-only", description: "Allow reads and web search; block writes and shell" },
  { value: "allow", title: "Allow all", description: "Run everything without asking (OpenCode default)" },
]

const SAFE_RULES: Rule[] = [
  { action: "read", resource: "*", effect: "allow" },
  { action: "glob", resource: "*", effect: "allow" },
  { action: "grep", resource: "*", effect: "allow" },
  { action: "websearch", resource: "*", effect: "allow" },
  { action: "question", resource: "*", effect: "allow" },
  { action: "skill", resource: "*", effect: "allow" },
  { action: "subagent", resource: "*", effect: "allow" },
  { action: "execute", resource: "*", effect: "allow" },
]

const RULES: Record<Mode, Rule[]> = {
  auto: [{ action: AUTO_MARKER, resource: "*", effect: "allow" }],
  allow: [{ action: "*", resource: "*", effect: "allow" }],
  ask: [
    { action: "*", resource: "*", effect: "ask" },
    ...SAFE_RULES,
    { action: "read", resource: "*.env", effect: "ask" },
    { action: "read", resource: "*.env.*", effect: "ask" },
    { action: "read", resource: "*.env.example", effect: "allow" },
  ],
  readonly: [
    { action: "*", resource: "*", effect: "deny" },
    ...SAFE_RULES,
    { action: "read", resource: "*.env", effect: "deny" },
    { action: "read", resource: "*.env.*", effect: "deny" },
    { action: "read", resource: "*.env.example", effect: "allow" },
  ],
}

function detectMode(permissions: readonly Rule[] | undefined): Mode | undefined {
  const rules = permissions ?? []
  if (rules.some((rule) => rule?.action === AUTO_MARKER && rule?.effect === "allow")) return "auto"
  for (const mode of ["ask", "readonly", "allow"] as const) {
    if (rules.length === RULES[mode].length && JSON.stringify(rules) === JSON.stringify(RULES[mode])) return mode
  }
  if (rules.length === 0) return "allow"
  return undefined
}

function currentSessionID(context: any): string | undefined {
  const route = context.ui.router.current()
  if (route?.type === "session") return route.sessionID
  const active = context.ui.tabs.list().find((tab: any) => tab.active)
  return active?.sessionID
}

async function chooseMode(context: any, remember: (sessionID: string, mode: Mode) => void) {
  const sessionID = currentSessionID(context)
  if (!sessionID) {
    context.ui.toast.show({ message: "Open a session first to choose its permission mode.", variant: "warning" })
    return
  }
  const session = context.data.session.get(sessionID)
  const current = detectMode(session?.permissions)
  const chosen = await context.ui.dialog.select<Mode>({
    title: "Permission mode",
    placeholder: "Select a permission mode for this session",
    current,
    options: MODES.map((mode) => ({ title: mode.title, value: mode.value, description: mode.description })),
  })
  if (!chosen) return
  try {
    await context.client.session.update({ sessionID, permissions: RULES[chosen] })
    remember(sessionID, chosen)
    context.data.session.invalidate(sessionID)
    await context.data.session.sync(sessionID).catch(() => {})
    const mode = MODES.find((item) => item.value === chosen)
    context.ui.toast.show({ message: `Permission mode: ${mode?.title ?? chosen}`, variant: "success" })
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
    const [modes, setModes] = context.storage.memory("modes", { initial: {} as Record<string, Mode> })
    const remember = (sessionID: string, mode: Mode) => {
      setModes((draft) => {
        draft[sessionID] = mode
      })
    }

    context.keymap.layer(() => ({
      mode: "global",
      commands: [
        {
          id: "auto-review.permissions",
          title: "Permissions",
          description: "Switch the permission mode for this session",
          group: "Permissions",
          palette: true,
          slash: { name: "permissions", aliases: ["permission"] },
          run: () => chooseMode(context, remember),
        },
      ],
    }))

    context.ui.slot({
      append: "prompt.footer.status",
      render: ({ sessionID }) => {
        if (!sessionID) return <text> </text>
        const fromSession = detectMode(context.data.session.get(sessionID)?.permissions)
        const mode = modes[sessionID] ?? fromSession
        const label = mode ?? "custom"
        return <text fg={context.theme.text.muted}>[{label}]</text>
      },
    })
  },
})

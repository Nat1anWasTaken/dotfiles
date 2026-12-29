// TUI companion to always-background.
//
// Because every direct shell call runs in the background, each command emits a
// synthetic "↳ Shell finished · <command>" notice when it completes. Those
// successful completions are noise in the transcript, so hide them from the
// TUI view. Failed (non-zero exit, signal, timeout, killed), cancelled, and
// errored notices stay visible, and other synthetic notices (subagents, Code
// Mode scripts, ...) are untouched.
//
// Only the TUI's local view is filtered: the messages stay in the session for
// the model and other clients.

import { Plugin } from "@opencode/plugin/tui"

type UnknownRecord = Record<string, unknown>

function isRecord(value: unknown): value is UnknownRecord {
  return typeof value === "object" && value !== null && !Array.isArray(value)
}

// Mirrors core's ShellResult.notification metadata. state "completed" also
// covers commands that exited non-zero, so keep any completion that carries a
// failure signal visible.
function isCompletedShellNotice(metadata: unknown): boolean {
  if (!isRecord(metadata)) return false
  if (metadata.source !== "shell" || metadata.state !== "completed") return false
  if (metadata.signal !== undefined || metadata.timeout === true || metadata.killed === true) return false
  if (metadata.exit !== undefined && metadata.exit !== 0) return false
  return true
}

function isHiddenMessage(message: unknown): boolean {
  if (!isRecord(message) || message.type !== "synthetic") return false
  return isCompletedShellNotice(message.metadata)
}

function isHiddenEvent(type: string, event: unknown): boolean {
  if (!isRecord(event) || !isRecord(event.data)) return false
  if (type === "session.synthetic") return isCompletedShellNotice(event.data.metadata)
  if (type === "session.inbox.enqueued") {
    const item = event.data.item
    if (!isRecord(item) || item.type !== "synthetic") return false
    const payload = item.payload
    return isRecord(payload) && isCompletedShellNotice(payload.metadata)
  }
  return false
}

export default Plugin.define({
  id: "always-background.tui",
  setup(context) {
    const data = context.data as any
    const messages = data.session.message
    const originalList = messages.list
    const originalGet = messages.get
    const originalOn = data.on

    const list = (sessionID: string) => {
      const all = originalList(sessionID)
      if (!all.some(isHiddenMessage)) return all
      return all.filter((message: unknown) => !isHiddenMessage(message))
    }

    const get = (sessionID: string, messageID: string) => {
      const message = originalGet(sessionID, messageID)
      return isHiddenMessage(message) ? undefined : message
    }

    const on = (type: string, handler: (event: unknown) => void) => {
      if (type !== "session.synthetic" && type !== "session.inbox.enqueued") return originalOn(type, handler)
      return originalOn(type, (event: unknown) => {
        if (isHiddenEvent(type, event)) return
        handler(event)
      })
    }

    messages.list = list
    messages.get = get
    data.on = on

    return () => {
      if (messages.list === list) messages.list = originalList
      if (messages.get === get) messages.get = originalGet
      if (data.on === on) data.on = originalOn
    }
  },
})

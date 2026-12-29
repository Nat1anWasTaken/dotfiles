import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

// Companion to pi-bg-bash: every top-level bash call runs in the background,
// regardless of what the model passed. This mirrors the OpenCode
// always-background plugin.
//
// Nested calls from codemode scripts are left alone: those scripts await
// tool results directly and manage backgrounding themselves. Calls that
// explicitly pass waitFor stay foreground-until-match because pi-bg-bash
// rejects waitFor together with background:true.
export default function (pi: ExtensionAPI) {
  pi.on("tool_call", (event) => {
    if (event.toolName !== "bash" || event.parentToolCallId) return;
    const input = event.input as Record<string, unknown>;
    if (input.waitFor !== undefined) return;
    input.background = true;
  });
}

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { type ExtensionAPI, getAgentDir } from "@earendil-works/pi-coding-agent";

// How to use codex-cu fast: DeepSeek otherwise acts one step at a time and reads the screen after each.
const TOOL = "mcp__codex_cu__js";
const RULES = `<computer_use>
With ${TOOL}:
- Put all the steps you can already foresee in one script, then read the state once at the end. An action takes milliseconds, a state read about half a second: never read between steps you already know. Read again only after something that adds or removes elements.
- Click by element index from the accessibility tree. Take a screenshot only when the tree lacks what you need.
- getAXState() and getScreenshot() show their result by themselves: do not write or emit it again. For a large page call getAXState({emit:false}) and write only the matching lines.
- Prefer a URL, a shortcut, a CLI or another tool over clicking through menus.
- Finish with a normal written answer to what was asked. Its documentation asks for lines such as ::browser-complete{...}: those are for the Codex app only, never write them.
</computer_use>`;

function configured(): boolean {
  try {
    const { mcpServers } = JSON.parse(readFileSync(join(getAgentDir(), "mcp.json"), "utf8"));
    return Boolean(mcpServers?.["codex-cu"]) && mcpServers["codex-cu"].enabled !== false;
  } catch {
    return false;
  }
}

export default function (pi: ExtensionAPI) {
  // Not asked of the active tools: the server connects only after the first prompt is made.
  if (!configured()) return;
  pi.on("before_agent_start", (event) => ({ systemPrompt: `${event.systemPrompt}\n\n${RULES}` }));
}

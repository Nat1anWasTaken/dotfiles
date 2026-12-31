/**
 * Compact bash rows for the TUI.
 *
 * Collapsed: one line, `$ command` on the left and its status on the right
 * (`✓ 0.3s · 12 lines`, `✗ exit 1 · 0.3s`, `#4 running`). Successful output is
 * hidden; a failed command keeps its last few lines. ctrl+o expands the row to
 * the full command and output.
 *
 * Only rendering is replaced (registerToolRenderer), so async-bash keeps
 * running commands exactly as before. Remove this file and /reload to go back.
 */
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { Container, Text, truncateToWidth, visibleWidth, type Component } from "@earendil-works/pi-tui";

/** Collapsed preview lines shown under a finished row. */
const SUCCESS_PREVIEW_LINES = 0;
const ERROR_PREVIEW_LINES = 3;

type RowState = { hasResult?: boolean };

type RowContext = {
  args?: any;
  state: RowState;
  executionStarted: boolean;
  isPartial: boolean;
  isError: boolean;
  durationMs?: number;
  outputPad: number;
  invalidate: () => void;
};

const EMPTY_LINES: readonly string[] = [];

class Empty implements Component {
  render(): readonly string[] {
    return EMPTY_LINES;
  }
  invalidate(): void {}
}

/** One full-width line with left and right text; the left side gives way first. */
class CompactRow implements Component {
  buildLeft: () => string;
  buildRight: () => string;
  buildExtra: () => readonly string[];
  paddingX: number;

  constructor(
    buildLeft: () => string,
    buildRight: () => string,
    buildExtra: () => readonly string[],
    paddingX: number,
  ) {
    this.buildLeft = buildLeft;
    this.buildRight = buildRight;
    this.buildExtra = buildExtra;
    this.paddingX = paddingX;
  }

  render(width: number): readonly string[] {
    const pad = " ".repeat(this.paddingX);
    const inner = Math.max(1, width - this.paddingX);
    const left = this.buildLeft();
    const right = this.buildRight();
    let head: string;
    if (!right) {
      head = truncateToWidth(left, inner);
    } else {
      const rightWidth = visibleWidth(right);
      if (rightWidth + 2 >= inner) {
        head = truncateToWidth(`${left} ${right}`, inner);
      } else {
        const shortenedLeft = truncateToWidth(left, inner - rightWidth - 1);
        const gap = Math.max(1, inner - visibleWidth(shortenedLeft) - rightWidth);
        head = `${shortenedLeft}${" ".repeat(gap)}${right}`;
      }
    }
    const lines = [pad + head];
    for (const line of this.buildExtra()) lines.push(pad + truncateToWidth(line, inner));
    return lines;
  }

  invalidate(): void {}
}

function textOf(result: any): string {
  return (result?.content ?? [])
    .filter((block: any) => block?.type === "text")
    .map((block: any) => block.text ?? "")
    .join("\n")
    .replace(/\r/g, "");
}

/** Pull the shell tool's trailing "Command exited ..." line out of the output. */
function splitStatus(text: string): { body: string; status?: string } {
  const lines = text.trimEnd().split("\n");
  let status: string | undefined;
  const last = lines[lines.length - 1]?.trim() ?? "";
  if (/^Command (?:exited with code \d+|timed out after |aborted$|terminated without an exit code)/.test(last)) {
    status = last;
    lines.pop();
    while (lines.length && lines[lines.length - 1].trim() === "") lines.pop();
  }
  return { body: lines.join("\n"), status };
}

function formatDuration(ms: number | undefined): string {
  if (ms === undefined) return "";
  const seconds = ms / 1000;
  if (seconds < 60) return `${seconds.toFixed(1)}s`;
  const total = Math.floor(seconds);
  const minutes = Math.floor(total / 60);
  if (minutes < 60) return `${minutes}m ${total % 60}s`;
  return `${Math.floor(minutes / 60)}h ${minutes % 60}m`;
}

function collapsedCommand(args: any, theme: any): string {
  const raw = typeof args?.command === "string" ? args.command : "";
  const prompt = theme.fg("toolTitle", theme.bold("$"));
  if (!raw.trim()) return `${prompt} ${theme.fg("toolOutput", "…")}`;
  const oneLine = raw
    .replace(/\r/g, "")
    .replace(/\t/g, " ")
    .replace(/\s*\n\s*/g, " ⏎ ")
    .replace(/[ ]+/g, " ")
    .trim();
  return `${prompt} ${theme.fg("accent", oneLine)}`;
}

function expandedCommand(args: any, theme: any): string {
  const raw = typeof args?.command === "string" ? args.command.replace(/\r/g, "") : "";
  const lines = (raw.trim() ? raw : "…").split("\n");
  const prompt = theme.fg("toolTitle", theme.bold("$ "));
  return lines
    .map((line, index) => `${index === 0 ? prompt : "  "}${theme.fg("accent", line.replace(/\t/g, "  "))}`)
    .join("\n");
}

function errorLabel(status: string | undefined, rawText: string): string {
  const source = status ?? rawText;
  const exit = /Command exited with code (\d+)/.exec(source);
  if (exit) return `exit ${exit[1]}`;
  if (source.includes("timed out")) return "timeout";
  if (source.includes("aborted")) return "aborted";
  if (source.includes("terminated without an exit code")) return "terminated";
  return "failed";
}

export default function (pi: ExtensionAPI) {
  pi.registerToolRenderer((toolName, next) => {
    if (toolName !== "bash") return next();
    return {
      renderShell: "self",
      renderCall(args: any, theme: any, context: RowContext) {
        if (context.state.hasResult) return new Empty();
        const prompt = collapsedCommand(args, theme);
        const label = context.executionStarted && context.isPartial ? theme.fg("dim", "running…") : "";
        return new CompactRow(
          () => prompt,
          () => label,
          () => EMPTY_LINES,
          context.outputPad,
        );
      },
      renderResult(result: any, options: any, theme: any, context: RowContext) {
        const state = context.state;
        const firstResult = !state.hasResult;
        state.hasResult = true;
        // The call slot was drawn before this result in the same update. Redraw once
        // so the call line disappears and the result slot can show the whole row.
        if (firstResult) queueMicrotask(context.invalidate);

        const details = result?.details ?? {};
        const rawText = textOf(result);
        const { body, status } = splitStatus(rawText);
        const isError = Boolean(result?.isError ?? context.isError);
        const asyncTask = details.asyncTask != null ? String(details.asyncTask) : undefined;
        const lines = body ? body.split("\n").length : 0;
        const truncated = Boolean(details.truncation?.truncated);
        const failed = isError || Boolean(status && !/^Command exited with code 0/.test(status));

        let right: string;
        let markerTone: "success" | "error" | "warning" | undefined;
        if (options.isPartial) {
          right = theme.fg("dim", "running…");
        } else if (asyncTask) {
          const ready = /^Service #\d+ is ready\b/.test(rawText.trim());
          right = ready ? theme.fg("success", `#${asyncTask} ready`) : theme.fg("warning", `#${asyncTask} running`);
        } else {
          const meta: string[] = [];
          const duration = formatDuration(context.durationMs);
          if (duration) meta.push(duration);
          if (lines > 0) meta.push(`${lines} ${lines === 1 ? "line" : "lines"}`);
          if (truncated) meta.push("truncated");
          if (failed) {
            right = theme.fg("error", `✗ ${errorLabel(status, rawText)}`);
            markerTone = "error";
          } else {
            right = theme.fg("success", "✓");
            markerTone = "success";
          }
          if (meta.length) right += ` ${theme.fg("dim", meta.join(" · "))}`;
        }

        const previewCount = options.expanded
          ? 0
          : failed
            ? ERROR_PREVIEW_LINES
            : SUCCESS_PREVIEW_LINES;
        const preview: string[] = [];
        if (previewCount > 0 && body) {
          const bodyLines = body
            .split("\n")
            .map((line) => line.replace(/\t/g, "  "))
            .filter((line) => line.trim() !== "")
            .slice(-previewCount);
          for (const line of bodyLines) {
            preview.push(markerTone === "error" ? theme.fg("toolOutput", line) : theme.fg("dim", line));
          }
        }

        const left = () => collapsedCommand(context.args, theme);
        const summary = () => right;

        if (!options.expanded) {
          return new CompactRow(left, summary, () => preview, context.outputPad);
        }

        const box = new Container();
        const timeout = context.args?.timeout ? theme.fg("dim", ` (timeout ${context.args.timeout}s)`) : "";
        box.addChild(new Text(expandedCommand(context.args, theme) + timeout, context.outputPad, 0));
        box.addChild(new Text(right, context.outputPad, 0));

        if (body) {
          const styled = body
            .split("\n")
            .map((line) => theme.fg("toolOutput", line.replace(/\t/g, "  ")))
            .join("\n");
          box.addChild(new Text(`\n${styled}`, context.outputPad, 0));
        }

        const notes: string[] = [];
        if (details.fullOutputPath) notes.push(`Full output: ${details.fullOutputPath}`);
        else if (details.fullOutputError) notes.push(`Could not save the full output: ${details.fullOutputError}`);
        if (details.truncation?.truncated) {
          const t = details.truncation;
          notes.push(
            t.truncatedBy === "lines"
              ? `Truncated: showing ${t.outputLines} of ${t.totalLines} lines`
              : `Truncated: ${t.outputLines} lines shown`,
          );
        }
        if (notes.length) {
          box.addChild(new Text(`\n${theme.fg("warning", `[${notes.join(". ")}]`)}`, context.outputPad, 0));
        }

        return box;
      },
    };
  });
}

import Foundation

/// The tmux fields read for every pane of a session, tab-separated.
public let paneFormat =
    "#{window_index}\t#{window_name}\t#{pane_current_path}\t#{pane_current_command}\t#{pane_title}"

/// Panes running these show tmux's own popups when run in a window, never
/// the session's work, so they are left out.
public let pickers: Set<String> = ["tmux-sessions", "tmux-layout", "tmux-name"]

/// One pane of the session being named.
public struct Pane: Equatable, Sendable {
    public var window: String
    public var windowName: String
    public var path: String
    public var command: String
    public var title: String

    public init(window: String, windowName: String, path: String, command: String, title: String) {
        self.window = window
        self.windowName = windowName
        self.path = path
        self.command = command
        self.title = title
    }
}

/// Parses `list-panes -F paneFormat` output, skipping malformed lines.
public func parsePanes(_ output: String) -> [Pane] {
    output.split(separator: "\n").compactMap { line in
        let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        guard f.count == 5 else { return nil }
        return Pane(window: f[0], windowName: f[1], path: f[2], command: f[3], title: f[4])
    }
}

/// A git checkout a pane sits in.
public struct Repo: Equatable, Sendable {
    public var name: String
    public var branch: String

    public init(name: String, branch: String) {
        self.name = name
        self.branch = branch
    }
}

/// Replaces the home directory prefix with `~`.
public func abbreviate(_ path: String, home: String) -> String {
    if path == home { return "~" }
    if !home.isEmpty, path.hasPrefix(home + "/") { return "~" + path.dropFirst(home.count) }
    return path
}

/// A pane title is noise when it only repeats the host name, the command or
/// the directory, which shells and tmux set by default.
public func isUsefulTitle(_ title: String, pane: Pane, host: String, home: String) -> Bool {
    let t = title.trimmingCharacters(in: .whitespaces)
    let h = host.lowercased(), lower = t.lowercased()
    if t.isEmpty || (!h.isEmpty && (lower == h || lower.hasPrefix(h + "."))) { return false }
    let path = abbreviate(pane.path, home: home)
    // Commands can carry an extension the title leaves off (claude.exe).
    let commands = [pane.command, String(pane.command.split(separator: ".").first ?? "")]
    return !([path] + commands + commands.map { "\($0) \(path)" }).contains(t)
}

/// Captured lines with fewer than three letters or digits are drawing:
/// rules, box borders and bare prompts. So is a shell prompt with nothing
/// typed after it, which only repeats the directory.
public func isUsefulLine(_ line: String) -> Bool {
    let t = line.trimmingCharacters(in: .whitespaces)
    if let last = t.last, "%$#>❯".contains(last) { return false }
    return t.unicodeScalars.filter { CharacterSet.alphanumerics.contains($0) }.count >= 3
}

/// What an agent's history says the session is about: Claude Code's latest
/// `※ recap:` (with the lines it wraps onto) and the last few prompts typed
/// at a `❯` or `›` input. Most recent last; empty when there is neither.
public func highlights(_ history: [String], prompts: Int = 3) -> [String] {
    let lines = history.map { $0.trimmingCharacters(in: .whitespaces) }
    var recap: [String] = []
    if let start = lines.lastIndex(where: { $0.hasPrefix("※ recap:") }) {
        recap.append(String(lines[start].dropFirst("※ recap:".count)).trimmingCharacters(in: .whitespaces))
        for line in lines[(start + 1)...].prefix(4) {
            guard isUsefulLine(line), !line.hasPrefix("❯"), !line.hasPrefix("›") else { break }
            recap.append(line)
        }
    }
    let typed = lines.compactMap { line -> String? in
        for marker in ["❯", "›"] where line.hasPrefix(marker) {
            let text = line.dropFirst(marker.count).trimmingCharacters(in: .whitespaces)
            return isUsefulLine(text) ? "you typed: " + text : nil
        }
        return nil
    }
    var out: [String] = []
    if !recap.isEmpty { out.append("recap: " + recap.joined(separator: " ")) }
    return out + typed.suffix(prompts)
}

/// Whether the facts hold anything to name a session after: a git repo, a
/// pane title that is not a default, or captured output.
public func hasSignal(
    panes: [Pane], repos: [String: Repo], host: String, home: String,
    scrollback: [String: [String]], summary: [String: [String]]
) -> Bool {
    !repos.isEmpty
        || panes.contains { isUsefulTitle($0.title, pane: $0, host: host, home: home) }
        || scrollback.values.contains { !$0.isEmpty }
        || summary.values.contains { !$0.isEmpty }
}

/// The facts the model names a session from, as plain lines. Repeated lines
/// (several panes in one directory) are dropped; `scrollback` maps a window
/// to the last lines of its active pane and `summary` to its `highlights`;
/// both are included only when given, the summary first.
public func describe(
    panes: [Pane], repos: [String: Repo], host: String, home: String,
    scrollback: [String: [String]] = [:], summary: [String: [String]] = [:]
) -> String {
    var lines: [String] = []
    for window in summary.keys.sorted() {
        guard let text = summary[window], !text.isEmpty else { continue }
        lines.append("task summary for window \(window):")
        lines.append(contentsOf: text.map { "  \($0)" })
    }
    var seen = Set<String>()
    func add(_ line: String) {
        if seen.insert(line).inserted { lines.append(line) }
    }
    for pane in panes {
        add("window \(pane.window): \(pane.windowName)")
        var where_ = "  in \(abbreviate(pane.path, home: home))"
        if let repo = repos[pane.path] {
            where_ += " (git repo \(repo.name), branch \(repo.branch))"
        }
        add(where_ + ", running \(pane.command)")
        if isUsefulTitle(pane.title, pane: pane, host: host, home: home) {
            add("  title: \(pane.title)")
        }
    }
    for window in scrollback.keys.sorted() {
        guard let text = scrollback[window], !text.isEmpty else { continue }
        lines.append("recent output in window \(window):")
        lines.append(contentsOf: text.map { "  | \($0)" })
    }
    return lines.joined(separator: "\n")
}

// tmux-name suggests a short name for a tmux session with Apple's on-device
// model. It reads the session's windows, directories, git repos, running
// commands and pane titles; with --scrollback N it also reads the last N
// lines of each window's active pane. Nothing leaves this Mac.
//
//   tmux-name [-L socket] [--facts] [--scrollback N] <session>
//
// Prints the name on stdout. --facts prints what the model would read and
// stops. Exit status: 0 named, 1 error, 2 model unavailable, 3 nothing to
// name the session after (no repo, title or scrollback), 64 usage.

import Foundation
import FoundationModels
import TmuxNameCore

let usage = "usage: tmux-name [-L socket] [--facts] [--scrollback N] <session>"

func fail(_ message: String, _ code: Int32) -> Never {
    FileHandle.standardError.write(Data(("tmux-name: " + message + "\n").utf8))
    exit(code)
}

/// Runs a program and returns its stdout, or nil when it fails.
func run(_ program: String, _ args: [String]) -> String? {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
    process.arguments = [program] + args
    let out = Pipe()
    process.standardOutput = out
    process.standardError = FileHandle.nullDevice
    do { try process.run() } catch { return nil }
    let data = out.fileHandleForReading.readDataToEndOfFile()
    process.waitUntilExit()
    guard process.terminationStatus == 0 else { return nil }
    return String(decoding: data, as: UTF8.self)
}

// MARK: Arguments

struct Options {
    var socket: String?
    var factsOnly = false
    var scrollbackLines = 0
    var target = ""

    static func parse(_ arguments: [String]) -> Options {
        var options = Options()
        var target: String?
        var args = arguments[...]
        while let arg = args.popFirst() {
            switch arg {
            case "-L":
                guard let value = args.popFirst() else { fail(usage, 64) }
                options.socket = value
            case "--facts":
                options.factsOnly = true
            case "--scrollback":
                guard let value = args.popFirst(), let n = Int(value), n >= 0 else { fail(usage, 64) }
                options.scrollbackLines = min(n, 200)
            case "-h", "--help":
                print(usage)
                exit(0)
            default:
                guard target == nil, !arg.hasPrefix("-") else { fail(usage, 64) }
                target = arg
            }
        }
        guard let target else { fail(usage, 64) }
        options.target = target
        return options
    }
}

let options = Options.parse(Array(CommandLine.arguments.dropFirst()))
let target = options.target
let scrollbackLines = options.scrollbackLines

func tmux(_ args: [String], socket: String? = options.socket) -> String? {
    run("tmux", (socket.map { ["-L", $0] } ?? []) + args)
}

// MARK: Facts

guard let paneOutput = tmux(["list-panes", "-s", "-t", target, "-F", paneFormat]) else {
    fail("no session \(target)", 1)
}
let panes = parsePanes(paneOutput).filter { !pickers.contains($0.command) }
let home = FileManager.default.homeDirectoryForCurrentUser.path
// gethostname, not ProcessInfo.hostName: the latter resolves through DNS
// and can return a VPN's name instead of this Mac's.
let host: String = {
    var buffer = [CChar](repeating: 0, count: 256)
    guard gethostname(&buffer, buffer.count) == 0 else { return "" }
    let name = String(decoding: buffer.prefix { $0 != 0 }.map(UInt8.init(bitPattern:)), as: UTF8.self)
    return name.split(separator: ".").first.map(String.init) ?? ""
}()

var repos: [String: Repo] = [:]
for path in Set(panes.map(\.path)) {
    guard let out = run("git", ["-C", path, "rev-parse", "--show-toplevel", "--abbrev-ref", "HEAD"])
    else { continue }
    let parts = out.split(separator: "\n").map(String.init)
    guard parts.count == 2 else { continue }
    repos[path] = Repo(name: URL(fileURLWithPath: parts[0]).lastPathComponent, branch: parts[1])
}

var scrollback: [String: [String]] = [:]
var summary: [String: [String]] = [:]
if scrollbackLines > 0 {
    for window in Set(panes.map(\.window)) {
        // Agents redraw their screen, so their recap and prompts can sit far
        // above the last lines; read deep history for those, and keep the
        // last non-blank lines as recent output.
        let text = tmux(["capture-pane", "-p", "-J", "-t", "\(target):\(window).", "-S", "-2000"])
        let history = (text ?? "").split(separator: "\n").map(String.init)
        summary[window] = highlights(history)
        let lines = history.map { $0.trimmingCharacters(in: .whitespaces) }.filter(isUsefulLine)
        scrollback[window] = Array(lines.suffix(scrollbackLines))
    }
}

let facts = describe(
    panes: panes, repos: repos, host: host, home: home,
    scrollback: scrollback, summary: summary)
if options.factsOnly {
    print(facts)
    exit(0)
}
guard hasSignal(
    panes: panes, repos: repos, host: host, home: home,
    scrollback: scrollback, summary: summary)
else {
    fail("nothing to name \(target) after; try --scrollback", 3)
}

// MARK: Model

let model = SystemLanguageModel.default
if case .unavailable(let reason) = model.availability {
    let why =
        switch reason {
        case .appleIntelligenceNotEnabled:
            "Apple Intelligence is off (System Settings > Apple Intelligence & Siri)"
        case .modelNotReady: "the on-device model is still downloading"
        case .deviceNotEligible: "this Mac cannot run Apple Intelligence"
        @unknown default: "the on-device model is unavailable"
        }
    fail(why, 2)
}

let instructions = """
    You name tmux sessions. Given what a session's terminals are doing, reply \
    with a short name for the project or task, one to three words in Title \
    Case, such as "Debug Forager", "Tmux Customization" or "Sitcon Website". \
    When a task summary is given, name the task it describes; otherwise \
    prefer git repository names and the task described by pane titles or \
    recent output. Never use generic words like Terminal, Session, Shell, \
    Window or Downloads, and never name the tool in use (Claude, Codex, \
    Fish, Zsh, Vim) unless it is the subject of the work. Reply with the \
    name only, at most 24 characters, without quotes or explanation.
    """

let own = tmux(["display-message", "-p", "-t", target, "#{session_name}"])?
    .trimmingCharacters(in: .newlines)
let taken = Set((tmux(["list-sessions", "-F", "#{session_name}"]) ?? "").split(separator: "\n").map(String.init))
// Output often mentions other sessions by name; a near copy of one is
// never what is wanted.
let others = taken.subtracting(own.map { [$0] } ?? []).sorted()
var prompt = "What this tmux session is doing:\n\n" + facts
if !others.isEmpty {
    prompt += "\n\nNames other sessions already use, not to repeat: " + others.joined(separator: ", ")
}

let session = LanguageModelSession(instructions: instructions)
let raw: String
do {
    let response = try await session.respond(
        to: prompt,
        options: GenerationOptions(sampling: .greedy)
    )
    raw = response.content
} catch {
    fail("the model gave no name: \(error)", 1)
}

// The small model sometimes answers with the request itself.
guard let name = clean(raw), !name.lowercased().contains("session") else {
    fail("the model gave no usable name: \(raw)", 1)
}
print(unique(name, taken: taken, own: own))

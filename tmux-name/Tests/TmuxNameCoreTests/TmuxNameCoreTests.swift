import Testing
import TmuxNameCore

@Test func cleanStripsQuotesAndForbiddenCharacters() {
    #expect(clean("\"Tmux: Customization.\"") == "Tmux Customization")
}

@Test func cleanKeepsFirstLineAndCollapsesSpaces() {
    #expect(clean("  Debug   Forager \nbecause it debugs") == "Debug Forager")
}

@Test func cleanCutsAtWordBoundary() {
    #expect(clean("Sitcon Website Registration Flow") == "Sitcon Website")
}

@Test func cleanCutsOneLongWord() {
    #expect(clean(String(repeating: "x", count: 30)) == String(repeating: "x", count: 24))
}

@Test func cleanRejectsEmpty() {
    #expect(clean(" .:\"' ") == nil)
}

@Test func uniqueAddsNumberThatFits() {
    #expect(unique("Debug", taken: ["Debug"]) == "Debug 2")
    #expect(unique("Debug", taken: ["Debug", "Debug 2"]) == "Debug 3")
    let long = "Abcdefghij Klmnopqrstuv"  // 23 characters
    let result = unique(long, taken: [long])
    #expect(result.count <= maxLength)
    #expect(result.hasSuffix(" 2"))
}

@Test func uniqueLetsSessionKeepItsName() {
    #expect(unique("Debug", taken: ["Debug"], own: "Debug") == "Debug")
}

@Test func describeDedupesAndAddsRepos() {
    let panes = parsePanes(
        "1\tnvim\t/Users/me/src/app\tnvim\tmain.rs\n"
            + "1\tnvim\t/Users/me/src/app\tfish\tmac\n"
            + "2\tfish\t/Users/me\tfish\t~\n"
    )
    let text = describe(
        panes: panes, repos: ["/Users/me/src/app": Repo(name: "app", branch: "main")],
        host: "mac", home: "/Users/me")
    #expect(
        text == """
            window 1: nvim
              in ~/src/app (git repo app, branch main), running nvim
              title: main.rs
              in ~/src/app (git repo app, branch main), running fish
            window 2: fish
              in ~, running fish
            """)
}

@Test func describeAddsScrollbackOnlyWhenGiven() {
    let panes = parsePanes("1\tfish\t/tmp\tfish\t\n")
    let text = describe(
        panes: panes, repos: [:], host: "mac", home: "/Users/me",
        scrollback: ["1": ["cargo test", "ok"]])
    #expect(text.hasSuffix("recent output in window 1:\n  | cargo test\n  | ok"))
}

@Test func highlightsTakeLatestRecapAndPrompts() {
    let history = [
        "※ recap: old task",
        "❯ first prompt here",
        "some output",
        "  ※ recap: We're adding AI session naming",
        "  to tmux with the on-device model.",
        "",
        "❯ enabled, try",
        "❯ ",
    ]
    #expect(
        highlights(history) == [
            "recap: We're adding AI session naming to tmux with the on-device model.",
            "you typed: first prompt here",
            "you typed: enabled, try",
        ])
    #expect(highlights(["plain output"]).isEmpty)
}

@Test func noSignalWithoutRepoTitleOrOutput() {
    let panes = parsePanes("1\tclaude.exe\t/Users/me/dl\tclaude.exe\tclaude ~/dl\n")
    #expect(!hasSignal(panes: panes, repos: [:], host: "mac", home: "/Users/me", scrollback: [:], summary: [:]))
    #expect(hasSignal(panes: panes, repos: [:], host: "mac", home: "/Users/me", scrollback: [:], summary: ["1": ["recap: x"]]))
}

@Test func drawingLinesAreNoise() {
    #expect(!isUsefulLine("──────────────"))
    #expect(!isUsefulLine("❯"))
    #expect(isUsefulLine("cargo test --locked"))
    #expect(!isUsefulLine("me@mac Downloads %"))
    #expect(!isUsefulLine("me@mac ~/src/app> "))
    #expect(isUsefulLine("me@mac Downloads % make deploy"))
}

@Test func titleRepeatingCommandAndPathIsNoise() {
    let pane = Pane(window: "1", windowName: "x", path: "/Users/me/dl", command: "claude", title: "")
    #expect(!isUsefulTitle("claude ~/dl", pane: pane, host: "mac", home: "/Users/me"))
    var exe = pane
    exe.command = "claude.exe"
    #expect(!isUsefulTitle("claude ~/dl", pane: exe, host: "mac", home: "/Users/me"))
    #expect(!isUsefulTitle("mac.local", pane: pane, host: "mac", home: "/Users/me"))
    #expect(!isUsefulTitle("Mac.local", pane: pane, host: "mac", home: "/Users/me"))
    #expect(isUsefulTitle("mac.local", pane: pane, host: "", home: "/Users/me"))
    #expect(isUsefulTitle("✳ Fix login bug", pane: pane, host: "mac", home: "/Users/me"))
}

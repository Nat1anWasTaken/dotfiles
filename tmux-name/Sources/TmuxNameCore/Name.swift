import Foundation

/// The status bar badge shows at most this many characters of a name.
public let maxLength = 24

/// Turns the model's answer into a usable tmux session name: one line,
/// without quotes or the `.` and `:` tmux rejects, words joined by single
/// spaces and cut at a word boundary to `maxLength`. Returns nil when
/// nothing usable is left.
public func clean(_ raw: String) -> String? {
    let firstLine = raw.split(whereSeparator: \.isNewline).first.map(String.init) ?? ""
    let dropped: Set<Character> = [".", ":", "\"", "'", "`", "*", "#"]
    let kept = String(firstLine.map { dropped.contains($0) ? " " : $0 })
    let words = kept.split(whereSeparator: \.isWhitespace)
    var name = ""
    for word in words {
        let next = name.isEmpty ? String(word) : name + " " + word
        if next.count > maxLength { break }
        name = next
    }
    if name.isEmpty, let word = words.first { name = String(word.prefix(maxLength)) }
    return name.isEmpty ? nil : name
}

/// Makes `name` differ from every name in `taken` by adding " 2", " 3" and
/// so on, shortening the name so the result still fits `maxLength`.
/// `own` is the session's current name, which it may keep.
public func unique(_ name: String, taken: Set<String>, own: String? = nil) -> String {
    let others = own.map { taken.subtracting([$0]) } ?? taken
    if !others.contains(name) { return name }
    var n = 2
    while true {
        let suffix = " \(n)"
        let base = String(name.prefix(maxLength - suffix.count))
            .trimmingCharacters(in: .whitespaces)
        let candidate = base + suffix
        if !others.contains(candidate) { return candidate }
        n += 1
    }
}

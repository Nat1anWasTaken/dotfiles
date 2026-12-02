-- Rex config, migrated from tmux, zellij and Herdr.

-- Every prefix binding also works as cmd+key in the app, except keys macOS
-- keeps (cmd+tab, cmd+q, shift+cmd+q, screenshots) and cmd+c (copy).
local no_cmd = {
  ["ctrl+b"] = true, c = true, q = true, tab = true,
  ["shift+q"] = true, ["shift+4"] = true, ["shift+5"] = true,
}
local function prefix(key, action, args)
  rex.bind("ctrl+b>" .. key, action, args)
  if not no_cmd[key] then
    rex.bind("cmd+" .. key, action, args)
  end
end

-- tmux (~/.tmux.conf), prefix ctrl+b
prefix("ctrl+b", "pane.send_key", { key = "ctrl+b" })
prefix("h", "pane.focus", { direction = "left" })
prefix("j", "pane.focus", { direction = "down" })
prefix("k", "pane.focus", { direction = "up" })
prefix("l", "pane.focus", { direction = "right" })
prefix("d", "pane.split", { direction = "right" })
prefix("shift+d", "pane.split", { direction = "down" })
prefix("c", "client.tab.new")
prefix("t", "client.tab.new")
prefix("shift+5", "pane.split", { direction = "right" })
prefix("shift+'", "pane.split", { direction = "down" })
rex.mode("pane-close", { exclusive = true })
rex.bind("pane-close/escape", "client.mode.exit")
rex.bind("pane-close/w", "pane.close")
prefix("r", "client.tab.rename")
prefix("shift+r", "session.rename")

-- Herdr (~/.config/herdr/config.toml), prefix ctrl+b
prefix("left", "pane.focus", { direction = "left" })
prefix("down", "pane.focus", { direction = "down" })
prefix("up", "pane.focus", { direction = "up" })
prefix("right", "pane.focus", { direction = "right" })
-- pane.close leaves a tab's last pane open, so close the tab instead
rex.action{
  name  = "close_pane_or_tab",
  title = "Close the pane, or its tab if it is the last pane",
  args  = {},
  run   = function(ctx, args)
    local view = rex.call("session.view", { session_id = ctx.session_id })
    for _, w in ipairs(view.windows or {}) do
      local n, here = 0, false
      for _, l in ipairs(w.layers or {}) do
        for _, b in ipairs(l.blocks or {}) do
          n = n + 1
          if b.block_id == ctx.block_id then here = true end
        end
      end
      if here then
        rex.client.queue(n > 1 and "pane.close" or "client.tab.close")
        return
      end
    end
    rex.client.queue("pane.close")
  end,
}
prefix("w", "close_pane_or_tab")
prefix("x", "close_pane_or_tab")
prefix("o", "pane.focus_next")
prefix("tab", "pane.focus_next")
prefix("shift+[", "pane.move", { direction = "left" })
prefix("shift+]", "pane.move", { direction = "right" })
prefix("z", "pane.zoom")
prefix("ctrl+left", "pane.resize", { direction = "left" })
prefix("alt+left", "pane.resize", { direction = "left" })
prefix("ctrl+down", "pane.resize", { direction = "down" })
prefix("alt+down", "pane.resize", { direction = "down" })
prefix("ctrl+up", "pane.resize", { direction = "up" })
prefix("alt+up", "pane.resize", { direction = "up" })
prefix("ctrl+right", "pane.resize", { direction = "right" })
prefix("alt+right", "pane.resize", { direction = "right" })
prefix("p", "client.tab.previous")
prefix("alt+n", "client.tab.next")
prefix("1", "client.tab.goto", { index = 1 })
prefix("2", "client.tab.goto", { index = 2 })
prefix("3", "client.tab.goto", { index = 3 })
prefix("4", "client.tab.goto", { index = 4 })
prefix("5", "client.tab.goto", { index = 5 })
prefix("6", "client.tab.goto", { index = 6 })
prefix("7", "client.tab.goto", { index = 7 })
prefix("8", "client.tab.goto", { index = 8 })
prefix("9", "client.tab.goto", { index = 9 })
prefix(",", "client.tab.rename")
prefix("shift+7", "client.tab.close")
prefix("s", "session.switch")
prefix("n", "session.new")
prefix("shift+4", "session.rename")
prefix("shift+q", "session.close")
prefix("shift+s", "client.settings")
rex.mode("resize", { exclusive = true })
rex.bind("resize/enter", "client.mode.exit")
rex.bind("resize/escape", "client.mode.exit")
prefix("alt+r", "client.mode.enter", { name = "resize" })
rex.bind("resize/left", "pane.resize", { direction = "left" })
rex.bind("resize/down", "pane.resize", { direction = "down" })
rex.bind("resize/up", "pane.resize", { direction = "up" })
rex.bind("resize/right", "pane.resize", { direction = "right" })
prefix("ctrl+r", "client.config.reload")
prefix("g", "session.switch")
prefix("q", "session.switch")

-- zellij (~/.config/zellij/config.kdl), clear-defaults=true
rex.action{
  name  = "then_normal",
  title = "Run an action and return to normal mode",
  args  = { action = "string", args = "object?" },
  run   = function(ctx, args)
    rex.client.queue(args.action, args.args or {})
    rex.client.queue("client.mode.exit_all")
  end,
}

rex.mode("pane", { exclusive = true })
rex.mode("tab", { exclusive = true })
rex.mode("move", { exclusive = true })
-- resize is declared exclusive above, with Herdr's bindings

-- shared_except "locked": in normal mode and every migrated mode
for _, m in ipairs({ "", "pane/", "tab/", "resize/", "move/" }) do
  rex.bind(m .. "alt+left", "pane.focus", { direction = "left" })
  rex.bind(m .. "alt+down", "pane.focus", { direction = "down" })
  rex.bind(m .. "alt+up", "pane.focus", { direction = "up" })
  rex.bind(m .. "alt+right", "pane.focus", { direction = "right" })
  rex.bind(m .. "alt+h", "pane.focus", { direction = "left" })
  rex.bind(m .. "alt+i", "client.tab.move", { direction = "backward" })
  rex.bind(m .. "alt+j", "pane.focus", { direction = "down" })
  rex.bind(m .. "alt+k", "pane.focus", { direction = "up" })
  rex.bind(m .. "alt+l", "pane.focus", { direction = "right" })
  rex.bind(m .. "alt+n", "pane.split", { direction = "auto" })
  rex.bind(m .. "alt+o", "client.tab.move", { direction = "forward" })
end

-- mode switches: each key enters its mode, and leaves it from inside
for key, mode in pairs({ ["ctrl+h"] = "move", ["ctrl+t"] = "tab", ["ctrl+p"] = "pane", ["ctrl+n"] = "resize" }) do
  for _, m in ipairs({ "", "pane", "tab", "resize", "move" }) do
    if m == mode then
      rex.bind(m .. "/" .. key, "client.mode.exit_all")
    elseif m == "" then
      rex.bind(key, "client.mode.enter", { name = mode })
    else
      rex.bind(m .. "/" .. key, "client.mode.enter", { name = mode })
    end
  end
end

-- enter and esc return to normal (resize keeps Herdr's)
for _, m in ipairs({ "pane", "tab", "move" }) do
  rex.bind(m .. "/enter", "client.mode.exit_all")
  rex.bind(m .. "/escape", "client.mode.exit_all")
end

-- pane mode
rex.bind("pane/h", "pane.focus", { direction = "left" })
rex.bind("pane/j", "pane.focus", { direction = "down" })
rex.bind("pane/k", "pane.focus", { direction = "up" })
rex.bind("pane/l", "pane.focus", { direction = "right" })
rex.bind("pane/left", "pane.focus", { direction = "left" })
rex.bind("pane/down", "pane.focus", { direction = "down" })
rex.bind("pane/up", "pane.focus", { direction = "up" })
rex.bind("pane/right", "pane.focus", { direction = "right" })
rex.bind("pane/d", "then_normal", { action = "pane.split", args = { direction = "down" } })
rex.bind("pane/f", "then_normal", { action = "pane.zoom" })
rex.bind("pane/n", "then_normal", { action = "pane.split", args = { direction = "auto" } })
rex.bind("pane/p", "pane.focus_next")
rex.bind("pane/r", "then_normal", { action = "pane.split", args = { direction = "right" } })
rex.bind("pane/x", "then_normal", { action = "pane.close" })

-- tab mode
rex.bind("tab/left", "client.tab.previous")
rex.bind("tab/down", "client.tab.next")
rex.bind("tab/up", "client.tab.previous")
rex.bind("tab/right", "client.tab.next")
rex.bind("tab/h", "client.tab.previous")
rex.bind("tab/j", "client.tab.next")
rex.bind("tab/k", "client.tab.previous")
rex.bind("tab/l", "client.tab.next")
for i = 1, 9 do
  rex.bind("tab/" .. i, "then_normal", { action = "client.tab.goto", args = { index = i } })
end
rex.bind("tab/b", "then_normal", { action = "pane.move_to_new_tab" })
rex.bind("tab/n", "then_normal", { action = "client.tab.new" })
rex.bind("tab/r", "then_normal", { action = "client.tab.rename" })
rex.bind("tab/x", "then_normal", { action = "client.tab.close" })

-- resize mode (arrows come from Herdr)
rex.bind("resize/h", "pane.resize", { direction = "left" })
rex.bind("resize/j", "pane.resize", { direction = "down" })
rex.bind("resize/k", "pane.resize", { direction = "up" })
rex.bind("resize/l", "pane.resize", { direction = "right" })

-- move mode
rex.bind("move/left", "pane.move", { direction = "left" })
rex.bind("move/down", "pane.move", { direction = "down" })
rex.bind("move/up", "pane.move", { direction = "up" })
rex.bind("move/right", "pane.move", { direction = "right" })
rex.bind("move/h", "pane.move", { direction = "left" })
rex.bind("move/j", "pane.move", { direction = "down" })
rex.bind("move/k", "pane.move", { direction = "up" })
rex.bind("move/l", "pane.move", { direction = "right" })

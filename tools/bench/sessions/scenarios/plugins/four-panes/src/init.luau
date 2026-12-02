--!strict
-- The four panes' scenario of Lokyr's benchmarks. As Lokyr starts, as soon
-- as its first window shows: a pane at the right of the first, which takes
-- three fifths of the window's width, so that the window's middle, where
-- the measures point and scroll, and the left of its middle rows, which
-- they capture, stay on the first pane; the right part split twice down,
-- three panes of a third each; and the keyboard back on the first pane,
-- whose program the measure runs. Of the config's `[plugins.splits] look`,
-- the panes show as cards or plain.

local Plugin: Plugin = {}

-- How often the plugin looks for the first window.
local LOOK_MS = 100

-- The first pane's share of the window's width.
local FIRST = 0.6

local looking: number? = nil

-- The tab shown of the window in front.
local function shown_tab(cx: Cx, window: WindowId): TabId?
    local tabs = cx.tabs(window)
    if tabs == nil then
        return nil
    end
    for _, tab in tabs do
        if tab.active then
            return tab.id
        end
    end
    return nil
end

-- Splits the first pane into four once the first window shows: whether it
-- did.
local function split(cx: Cx): boolean
    local window = cx.focused_window()
    local first = cx.focused_pane()
    if window == nil or first == nil then
        return false
    end
    local tab = shown_tab(cx, window)
    if tab == nil then
        return false
    end
    local right = assert(cx.split(first, "horizontal", "second"))
    local middle = assert(cx.split(right, "vertical", "second"))
    assert(cx.split(middle, "vertical", "second"))
    assert(cx.set_ratio(tab, {}, FIRST))
    assert(cx.set_ratio(tab, { "second" }, 1 / 3))
    assert(cx.set_ratio(tab, { "second", "second" }, 1 / 2))
    assert(cx.focus_pane(first))
    return true
end

function Plugin.activate(cx: Cx)
    looking = assert(cx.start_timer(LOOK_MS, true))
end

function Plugin.on_event(cx: Cx, events: { Event })
    for _, event in events do
        if event.kind == "timer" and event.id == looking and split(cx) then
            cx.cancel_timer(event.id)
            looking = nil
        end
    end
end

return Plugin

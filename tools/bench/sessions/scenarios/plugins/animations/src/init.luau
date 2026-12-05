--!strict
-- The animations' scenario of Lokyr's benchmarks. As Lokyr starts, a second
-- after its first window shows, at a steady pace: a popup opens over the
-- first pane, of a program at rest, `cat`, and closes; then the first pane
-- is split to the right, and the new pane closes; and so on. Each opening
-- and each closing is a step, a step every 300 ms: with the animations on,
-- a fifth of a second of a pane that comes or goes, then a tenth of rest;
-- with them off, the same opens and closes, at once. So what a measure
-- tells of one config more than of the other is the animations' alone.
--
-- Of the config's `[plugins.animations] mode`:
-- - `loop`, the default: a popup and a split in turn, without end, for the
--   measures of the frames, the CPU and the GPU while panes animate;
-- - `once`: the same, twenty times each, then nothing, for the measure of
--   the window at rest after them;
-- - `beside`: the first pane keeps the window's left three fifths, the
--   keyboard and its room, and the pane at its right is split down and the
--   new pane closed, without end, for a key's latency while panes open and
--   close beside the pane that takes the keys. Nothing moves in the first
--   pane, whose typed line the measure watches: a popup would cover it, and
--   take the keyboard as it shows.

local Plugin: Plugin = {}

-- How often the plugin looks for the first window.
local LOOK_MS = 100

-- From the first window to the first step.
local START_MS = 1000

-- From a step to the next.
local STEP_MS = 300

-- How many times `once` opens and closes each.
local TIMES = 20

-- A popup's share of the window, across and down.
local SHARE = 0.6

-- The first pane's share of the window's width, of `beside`.
local FIRST = 0.6

local looking: number? = nil
local starting: number? = nil
local stepping: number? = nil

local mode = "loop"

-- The window and the pane that the scenario is of.
local window: WindowId? = nil
local first: PaneId? = nil

-- The pane at the first one's right, which `beside` splits.
local right: PaneId? = nil

-- The pane that the last step opened, which the next one closes.
local open: PaneId? = nil

-- How many panes were opened and closed.
local done = 0

-- The tab shown of a window.
local function shown_tab(cx: Cx, of: WindowId): TabId?
    local tabs = cx.tabs(of)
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

-- Finds the first window and its pane, once it shows: whether it did. Of
-- `beside`, a pane at the first one's right at once, before a measure
-- watches the first, which keeps the keyboard.
local function look(cx: Cx): boolean
    window = cx.focused_window()
    first = cx.focused_pane()
    if window == nil or first == nil then
        return false
    end
    if mode == "beside" then
        local tab = shown_tab(cx, window)
        if tab == nil then
            return false
        end
        right = assert(cx.split(first, "horizontal", "second"))
        assert(cx.set_ratio(tab, {}, FIRST))
        assert(cx.focus_pane(first))
    end
    return true
end

-- One step: closes the pane that the last one opened, or opens the next.
-- Whether there are steps left.
local function step(cx: Cx): boolean
    if open ~= nil then
        assert(cx.close_pane(open))
        open = nil
        done += 1
        return mode ~= "once" or done < 2 * TIMES
    end
    if mode == "beside" then
        open = assert(cx.split(right :: PaneId, "vertical", "second"))
        assert(cx.focus_pane(first :: PaneId))
    elseif done % 2 == 0 then
        open = assert(cx.open_popup(window, "cat", nil, SHARE, SHARE))
    else
        open = assert(cx.split(first :: PaneId, "horizontal", "second"))
    end
    return true
end

function Plugin.activate(cx: Cx)
    local settings: any = cx.config() or {}
    mode = settings.mode or "loop"
    looking = assert(cx.start_timer(LOOK_MS, true))
end

function Plugin.on_event(cx: Cx, events: { Event })
    for _, event in events do
        if event.kind ~= "timer" then
            continue
        end
        if event.id == looking then
            if look(cx) then
                cx.cancel_timer(event.id)
                looking = nil
                starting = assert(cx.start_timer(START_MS, false))
            end
        elseif event.id == starting then
            starting = nil
            stepping = assert(cx.start_timer(STEP_MS, true))
        elseif event.id == stepping and not step(cx) then
            cx.cancel_timer(event.id)
            stepping = nil
        end
    end
end

return Plugin

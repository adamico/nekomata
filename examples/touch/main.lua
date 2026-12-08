-- Raw touch points. Run the web build on a phone or tablet, or in
-- Chromium with DevTools touch emulation: each finger gets a numbered
-- ring that keeps its number until the finger lifts. Native desktop
-- reports no touch points.

function _config()
  return { name = "Touch" }
end

-- One color per touch index, so a finger keeps its color too.
local TOUCH_COLORS = {
  gfx.COLOR_RED,
  gfx.COLOR_ORANGE,
  gfx.COLOR_YELLOW,
  gfx.COLOR_GREEN,
  gfx.COLOR_BLUE,
  gfx.COLOR_INDIGO,
  gfx.COLOR_PINK,
  gfx.COLOR_PEACH,
}

-- How long a burst ring stays on screen after a press or lift.
local RING_LIFE = 0.4

function _init()
  State = {
    -- Expanding rings marking where fingers landed and lifted.
    rings = {},
    presses = 0,
    mouse_presses = 0,
  }
end

local function add_ring(x, y, color)
  State.rings[#State.rings + 1] = { x = x, y = y, color = color, t = 0 }
end

function _update(dt)
  for i = 1, input.MAX_TOUCHES do
    local x, y = input.touch(i)
    if input.touch_pressed(i) then
      State.presses = State.presses + 1
      add_ring(x, y, TOUCH_COLORS[i])
    end
    -- On the release frame input.touch still reports the lift spot.
    if input.touch_released(i) then
      add_ring(x, y, gfx.COLOR_WHITE)
    end
  end

  -- A tap still counts as a mouse press on the web.
  if input.mouse_pressed(input.MOUSE_LEFT) then
    State.mouse_presses = State.mouse_presses + 1
  end

  for i = #State.rings, 1, -1 do
    local r = State.rings[i]
    r.t = r.t + dt
    if r.t >= RING_LIFE then
      table.remove(State.rings, i)
    end
  end
end

function _draw(_dt)
  gfx.clear(gfx.COLOR_DARK_BLUE)

  for _, r in ipairs(State.rings) do
    gfx.circ(r.x, r.y, 6 + r.t * 40, r.color)
  end

  local down = 0
  for i = 1, input.MAX_TOUCHES do
    if input.touch_held(i) then
      local x, y = input.touch(i)
      down = down + 1
      gfx.circ_fill(x, y, 10, TOUCH_COLORS[i])
      gfx.text(tostring(i), x - 2, y - 4, gfx.COLOR_BLACK)
    end
  end

  gfx.text("Touch the screen with one or more fingers", 4, 4, gfx.COLOR_WHITE)
  gfx.text("Fingers down: " .. down, 4, 14, gfx.COLOR_LIGHT_GRAY)
  gfx.text("Touch presses: " .. State.presses, 4, 24, gfx.COLOR_LIGHT_GRAY)
  gfx.text("Mouse presses: " .. State.mouse_presses, 4, 34, gfx.COLOR_LIGHT_GRAY)
end

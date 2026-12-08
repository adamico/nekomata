-- Debug overlay: press ` (backtick) to show the frame rate plus the
-- values set with neko.debug.set. Rows show only in dev mode
-- (`just example debug`), in the order each key was first set. F5
-- (reset) clears them; saving the file (live reload) keeps them.

local BALL_RADIUS = 4

function _config()
  return { name = "debug overlay" }
end

function _init()
  State = {
    x = 40,
    y = 30,
    vx = 60,
    vy = 40,
    bounces = 0,
  }
end

function _update(dt)
  State.x = State.x + State.vx * dt
  State.y = State.y + State.vy * dt

  local max_x = neko.GAME_W - BALL_RADIUS
  local max_y = neko.GAME_H - BALL_RADIUS
  if State.x < BALL_RADIUS or State.x > max_x then
    State.x = util.clamp(State.x, BALL_RADIUS, max_x)
    State.vx = -State.vx
    State.bounces = State.bounces + 1
  end
  if State.y < BALL_RADIUS or State.y > max_y then
    State.y = util.clamp(State.y, BALL_RADIUS, max_y)
    State.vy = -State.vy
    State.bounces = State.bounces + 1
  end

  neko.debug.set("x", math.floor(State.x))
  neko.debug.set("y", math.floor(State.y))
  neko.debug.set("bounces", State.bounces)
  neko.debug.set("moving right", State.vx > 0)
end

function _draw(_dt)
  gfx.clear(gfx.COLOR_BLACK)
  gfx.text("Press ` for the debug overlay", 4, neko.GAME_H - 12, gfx.COLOR_WHITE)
  gfx.circ_fill(State.x, State.y, BALL_RADIUS, gfx.COLOR_PINK)
end

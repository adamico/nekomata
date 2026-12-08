-- catmark: a bunnymark for sprite throughput. Spawn batches of cats
-- (sprite 1 from sprites.png) that fall and bounce, and watch the frame
-- time climb. Every cat is one plain gfx.spr call, so this is the
-- "before" number for sprite batching to beat.
--
-- Controls:
--   left/right       move the spawner crosshair
--   btn1 (Z / pad-A) spawn a batch  (held)
--   btn2 (X / pad-B) remove a batch (held)
--   ` (backtick)     debug overlay: cat count and smoothed frame time
--                    (dev mode only: `just example catmark`)
--
-- Baseline, 2026-12-08, release builds, 60 Hz budget (16.7 ms). "Over
-- budget" is the first count where the once-a-second average frame time
-- (NEKOMATA_VERBOSE=1 natively, ?verbose on the web) stays above
-- 16.7 ms. Cats were added by a script, 500-5000 every two seconds.
--   machine: AMD Ryzen AI 9 HX 370, Radeon 890M, Arch Linux (Wayland)
--   native (`nekomata run`): on budget at 25,000 cats; over at ~30,000
--     (17.0 ms avg); every frame over at 35,000
--   web (Chromium 155 headless, GPU via ANGLE/Vulkan): on budget at
--     11,500 cats; over at ~12,000 (18.8 ms avg); 22 ms at 15,000

local SPAWN_Y = 16
local SPAWNER_SPEED = 240 -- px/s, dpad slide rate
local BATCH_SIZE = 500
local BTN_COOLDOWN = 0.13 -- seconds between spawn ticks while held
local FRAME_SMOOTHING = 0.05 -- weight of the newest frame in the average

-- Physics: per-second units; original Playdate code was per-frame at 60fps.
local GRAVITY = 1800
local DAMPING = 0.85
local MIN_SPEED = 30
local INITIAL_VX_RANGE = 600 -- px/s, +/- this around 0
local INITIAL_VY_RANGE = 600 -- px/s, biased upward (see spawn_batch)
local BOUNCE_KICK_MIN = 180 -- px/s upward impulse on floor bounce
local BOUNCE_KICK_RANGE = 240

local function spawn_batch()
  local x, y = State.spawner_x, SPAWN_Y
  for _ = 1, BATCH_SIZE do
    State.count = State.count + 1
    State.cats[State.count] = {
      x = x,
      y = y,
      vx = (math.random() - 0.5) * INITIAL_VX_RANGE,
      vy = (math.random() - 0.8) * INITIAL_VY_RANGE,
    }
  end
end

local function despawn_batch()
  local n = math.max(State.count - BATCH_SIZE, 0)
  for i = State.count, n + 1, -1 do
    State.cats[i] = nil
  end
  State.count = n
end

function _config()
  return {
    name = "catmark",
    game_id = "com.neko.catmark",
  }
end

function _init()
  State = {
    cats = {},
    count = 0,
    spawner_x = neko.GAME_W / 2,
    cooldown = 0,
    frame_ms = 1000 / 60,
    bound_r = neko.GAME_W - neko.SPRITE_SIZE,
    bound_b = neko.GAME_H - neko.SPRITE_SIZE,
  }
  spawn_batch()
end

function _update(dt)
  State.frame_ms = State.frame_ms + (dt * 1000 - State.frame_ms) * FRAME_SMOOTHING

  -- Slide spawner with left/right.
  local dx = 0
  if input.held(input.LEFT) then dx = dx - SPAWNER_SPEED * dt end
  if input.held(input.RIGHT) then dx = dx + SPAWNER_SPEED * dt end
  if dx ~= 0 then
    State.spawner_x = util.clamp(State.spawner_x + dx, 0, neko.GAME_W)
  end

  -- Spawn / despawn while held, throttled by cooldown.
  if State.cooldown > 0 then
    State.cooldown = State.cooldown - dt
  elseif input.held(input.BTN1) then
    spawn_batch()
    State.cooldown = BTN_COOLDOWN
  elseif input.held(input.BTN2) then
    despawn_batch()
    State.cooldown = BTN_COOLDOWN
  end

  -- Localize for the hot loop.
  local g = GRAVITY * dt
  local br, bb = State.bound_r, State.bound_b
  local dmp = DAMPING
  local ms = MIN_SPEED
  local abs = math.abs
  local rnd = math.random
  local bs = State.cats

  for i = 1, State.count do
    local b = bs[i]
    local vx = b.vx
    local vy = b.vy + g
    local x = b.x + vx * dt
    local y = b.y + vy * dt

    if x < 0 then
      x = 0
      vx = abs(vx) * dmp
      if vx < ms then vx = ms end
    elseif x > br then
      x = br
      vx = -(abs(vx) * dmp)
      if vx > -ms then vx = -ms end
    end

    if y < 0 then
      y = 0
      vy = abs(vy) * dmp
      if vy < ms then vy = ms end
    elseif y > bb then
      y = bb
      vy = -(abs(vy) * dmp)
      if rnd() < 0.5 then
        vy = vy - (BOUNCE_KICK_MIN + rnd() * BOUNCE_KICK_RANGE)
      end
    end

    b.vx = vx
    b.vy = vy
    b.x = x
    b.y = y
  end

  neko.debug.set("cats", State.count)
  neko.debug.set("frame ms", string.format("%.1f", State.frame_ms))
end

function _draw(_)
  gfx.clear(gfx.COLOR_BLACK)

  local bs = State.cats
  local floor = math.floor
  local spr = gfx.spr
  for i = 1, State.count do
    local b = bs[i]
    spr(1, floor(b.x), floor(b.y))
  end

  -- Spawner crosshair on the horizontal track.
  local sx = math.floor(State.spawner_x)
  gfx.line(sx - 5, SPAWN_Y, sx + 5, SPAWN_Y, gfx.COLOR_WHITE)
  gfx.line(sx, SPAWN_Y - 5, sx, SPAWN_Y + 5, gfx.COLOR_WHITE)

  -- The overlay is dev-only, so the count stays on screen for release runs.
  gfx.rect_fill(0, neko.GAME_H - 14, 100, 14, gfx.COLOR_WHITE)
  gfx.text("Cats: " .. State.count, 4, neko.GAME_H - 12, gfx.COLOR_BLACK)
end

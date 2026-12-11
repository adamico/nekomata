-- The web smoke test's game (see scripts/web_smoke_test.sh). It plays a
-- tone on its very first frame, the moment the web build's audio has to
-- start, and replays it whenever it ends so the test can listen at any
-- time after that.

function _config()
  return { name = "Web smoke test" }
end

function _init()
  State = { frames = 0 }
end

function _update(_dt)
  State.frames = State.frames + 1
  if not sfx.is_playing("tone") then
    sfx.play("tone")
  end
end

function _draw()
  gfx.clear(gfx.COLOR_BLACK)
  gfx.text("web smoke test", 4, 4, gfx.COLOR_WHITE)
  gfx.text("frames " .. State.frames, 4, 20, gfx.COLOR_WHITE)
end

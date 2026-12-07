-- Pixel-perfect scaling check: run at a fractional display scale (e.g.
-- 170%) and the game should still fill the window at an integer scale.
function _config()
  return {
    pixel_perfect = true,
  }
end

function _draw()
  gfx.clear(gfx.COLOR_BLUE)
  gfx.text("Pixel Perfect Test", 10, 10, gfx.COLOR_BLACK)
end

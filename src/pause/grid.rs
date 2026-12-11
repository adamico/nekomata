//! Layout for the input screens' per-action lists. Thirteen rows don't
//! fit one column at the default 320x180, so the list wraps into side
//! by side columns when the screen is wide enough, and otherwise scrolls
//! a one-column window that keeps the focused row in view.

use crate::config::Resolution;
use crate::palette::{self, Pal};
use sola_raylib::prelude::*;

/// Which rows of a `count`-row list are drawn, and where.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ListGrid {
    /// Columns drawn side by side.
    pub cols: usize,
    /// Rows per column.
    pub rows: usize,
    /// First list row drawn (non-zero only when scrolling).
    first: usize,
    count: usize,
}

impl ListGrid {
    /// Lays out `count` rows on a screen with room for `rows_fit` rows
    /// and `cols_fit` columns. When everything fits, the list fills the
    /// fewest columns that hold it, top to bottom then left to right.
    /// Otherwise it is one column scrolled so `focus` stays visible.
    pub fn new(count: usize, rows_fit: usize, cols_fit: usize, focus: usize) -> Self {
        let rows_fit = rows_fit.max(1);
        let cols_fit = cols_fit.max(1);
        if count <= rows_fit.saturating_mul(cols_fit) {
            let cols = count.div_ceil(rows_fit).max(1);
            let rows = count.div_ceil(cols);
            return Self {
                cols,
                rows,
                first: 0,
                count,
            };
        }
        let first = focus
            .saturating_sub(rows_fit / 2)
            .min(count.saturating_sub(rows_fit));
        Self {
            cols: 1,
            rows: rows_fit,
            first,
            count,
        }
    }

    /// `(column, row)` of list row `i`, or `None` when it's scrolled out
    /// of view.
    pub fn cell(&self, i: usize) -> Option<(usize, usize)> {
        if i < self.first || i >= self.count {
            return None;
        }
        let k = i - self.first;
        let (col, row) = (k / self.rows, k % self.rows);
        (col < self.cols).then_some((col, row))
    }

    /// Whether every row is on screen.
    #[cfg(test)]
    pub fn shows_all(&self) -> bool {
        (0..self.count).all(|i| self.cell(i).is_some())
    }
}

/// Gap between side by side list columns.
pub(super) const COL_GAP: f32 = 12.0;

/// Horizontal room for list columns: inside the menu border with a
/// little air on each side.
pub(super) fn list_width(res: Resolution) -> f32 {
    res.w - 16.0
}

/// One Key Config / Pad Config screen: the prompt, one "NAME: binding"
/// row per action with the action awaiting input highlighted, and the
/// hotkey footer (`footer` on one line when it fits, else `stacked`).
pub(super) struct CaptureScreen<'a> {
    pub prompt: &'a str,
    pub rows: &'a [String],
    pub focus: usize,
    pub footer: &'a str,
    pub stacked: &'a [&'a str],
}

pub(super) fn draw_capture_screen<D: RaylibDraw>(
    d: &mut D,
    font: &Font,
    screen: CaptureScreen<'_>,
    y: f32,
    res: Resolution,
) {
    let size = crate::font::MONOGRAM_SIZE as f32;
    let line_h = size + 2.0;
    let color = palette::engine_color(Pal::White);

    let prompt_m = font.measure_text(screen.prompt, size, 0.0);
    let prompt_x = ((res.w - prompt_m.x) * 0.5).round();
    d.draw_text_ex(
        font,
        screen.prompt,
        Vector2::new(prompt_x, y),
        size,
        0.0,
        color,
    );

    // Footer first: the list fills whatever height it leaves. At the
    // default 320-wide game it fits on one line; at narrower configs
    // (vertical or sub-default widths) it stacks vertically so the
    // hotkeys stay readable instead of clipping off-screen.
    let footer_w = font.measure_text(screen.footer, size, 0.0).x;
    let footer_top = if footer_w + 16.0 <= res.w {
        let footer_y = res.h - size - 8.0;
        let footer_x = ((res.w - footer_w) * 0.5).round();
        d.draw_text_ex(
            font,
            screen.footer,
            Vector2::new(footer_x, footer_y),
            size,
            0.0,
            color,
        );
        footer_y
    } else {
        let n = screen.stacked.len() as f32;
        let stacked_h = size * n + 2.0 * (n - 1.0);
        let top = res.h - stacked_h - 4.0;
        let mut fy = top;
        for line in screen.stacked {
            let m = font.measure_text(line, size, 0.0);
            let fx = ((res.w - m.x) * 0.5).round();
            d.draw_text_ex(font, line, Vector2::new(fx, fy), size, 0.0, color);
            fy += size + 2.0;
        }
        top
    };

    let list_top = y + line_h * 1.5;
    let widest = screen
        .rows
        .iter()
        .map(|row| font.measure_text(row, size, 0.0).x)
        .fold(0.0_f32, f32::max);
    let grid = ListGrid::new(
        screen.rows.len(),
        rows_between(list_top, footer_top - 2.0, line_h),
        cols_across(list_width(res), widest, COL_GAP),
        screen.focus,
    );
    let total_w = widest * grid.cols as f32 + COL_GAP * (grid.cols as f32 - 1.0);
    let left = ((res.w - total_w) * 0.5).round();
    for (i, row) in screen.rows.iter().enumerate() {
        let Some((col, r)) = grid.cell(i) else {
            continue;
        };
        let x = left + col as f32 * (widest + COL_GAP);
        let ry = list_top + r as f32 * line_h;
        // Highlight the row awaiting input so the eye snaps to it
        // without parsing the prompt.
        if i == screen.focus {
            d.draw_rectangle(
                x as i32 - 4,
                ry as i32 - 1,
                widest as i32 + 8,
                line_h as i32,
                color.alpha(0.25),
            );
        }
        d.draw_text_ex(font, row, Vector2::new(x, ry), size, 0.0, color);
    }
}

/// How many `line_h` rows fit between `top` and `bottom`.
pub(super) fn rows_between(top: f32, bottom: f32, line_h: f32) -> usize {
    ((bottom - top) / line_h).floor().max(0.0) as usize
}

/// How many `col_w`-wide columns, `gap` apart, fit across `width`.
pub(super) fn cols_across(width: f32, col_w: f32, gap: f32) -> usize {
    (((width + gap) / (col_w + gap)).floor().max(1.0)) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_that_fits_one_column_stays_in_one() {
        let g = ListGrid::new(7, 7, 2, 0);
        assert_eq!((g.cols, g.rows), (1, 7));
        assert!(g.shows_all());
        assert_eq!(g.cell(6), Some((0, 6)));
    }

    #[test]
    fn thirteen_rows_wrap_into_two_columns_of_seven() {
        let g = ListGrid::new(13, 7, 2, 0);
        assert_eq!((g.cols, g.rows), (2, 7));
        assert!(g.shows_all());
        assert_eq!(g.cell(0), Some((0, 0)));
        assert_eq!(g.cell(6), Some((0, 6)));
        assert_eq!(g.cell(7), Some((1, 0)));
        assert_eq!(g.cell(12), Some((1, 5)));
    }

    #[test]
    fn a_list_too_big_for_the_screen_scrolls_to_keep_the_focus_visible() {
        // A narrow, short game: one column of five rows.
        let top = ListGrid::new(13, 5, 1, 0);
        assert_eq!(top.cell(0), Some((0, 0)));
        assert_eq!(top.cell(5), None);

        let mid = ListGrid::new(13, 5, 1, 6);
        assert_eq!(mid.cell(6), Some((0, 2)), "focus sits mid-window");
        assert_eq!(mid.cell(3), None);

        let end = ListGrid::new(13, 5, 1, 12);
        assert_eq!(end.cell(12), Some((0, 4)), "window stops at the end");
        assert_eq!(end.cell(8), Some((0, 0)));
        assert!(!end.shows_all());
    }

    #[test]
    fn rows_and_columns_count_whole_cells_only() {
        assert_eq!(rows_between(57.0, 158.0, 14.0), 7);
        assert_eq!(rows_between(50.0, 40.0, 14.0), 0);
        assert_eq!(cols_across(304.0, 100.0, 16.0), 2);
        assert_eq!(cols_across(120.0, 100.0, 16.0), 1);
        assert_eq!(cols_across(50.0, 100.0, 16.0), 1, "never zero");
    }
}

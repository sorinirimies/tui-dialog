use ratatui::layout::Rect;

/// A `width` × `height` rectangle centred in `area`, clamped to it.
///
/// ```
/// use ratatui::layout::Rect;
/// let r = tui_dialogs::fit(Rect::new(0, 0, 100, 30), 40, 10);
/// assert_eq!(r, Rect::new(30, 10, 40, 10));
/// ```
#[must_use]
pub fn fit(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    )
}

/// A centred rectangle of `w_pct` / `h_pct` percent of `area`, at least 30×10 (or the
/// whole area when smaller) and at most `max_width` columns wide. For big popups such
/// as a picker or a log; a [`Dialog`](crate::Dialog) sizes itself.
///
/// ```
/// use ratatui::layout::Rect;
/// let r = tui_dialogs::centered(Rect::new(0, 0, 300, 60), 80, 80, 100);
/// assert_eq!(r.width, 100);
/// ```
#[must_use]
pub fn centered(area: Rect, w_pct: u16, h_pct: u16, max_width: u16) -> Rect {
    let (min_w, min_h) = (30.min(area.width), 10.min(area.height));
    let w = (u32::from(area.width) * u32::from(w_pct) / 100) as u16;
    let h = (u32::from(area.height) * u32::from(h_pct) / 100) as u16;
    let w = w
        .clamp(min_w, area.width.saturating_sub(2).max(min_w))
        .min(max_width);
    let h = h.clamp(min_h, area.height.saturating_sub(2).max(min_h));
    fit(area, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_clamps_to_the_area() {
        let r = fit(Rect::new(5, 5, 20, 4), 60, 40);
        assert_eq!(r, Rect::new(5, 5, 20, 4));
    }

    #[test]
    fn centered_is_capped_in_width_and_stays_inside() {
        assert_eq!(centered(Rect::new(0, 0, 300, 60), 82, 88, 100).width, 100);
        let a = Rect::new(0, 0, 60, 20);
        let r = centered(a, 82, 88, 100);
        assert!(r.x + r.width <= a.width && r.y + r.height <= a.height);
    }
}

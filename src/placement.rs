use ratatui::layout::Rect;

/// Where a dialog sits inside the area it is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Anchor {
    /// Centred both ways (the default).
    #[default]
    Center,
    /// Top edge, centred.
    Top,
    /// Bottom edge, centred.
    Bottom,
    /// Left edge, centred vertically.
    Left,
    /// Right edge, centred vertically.
    Right,
    /// Top-left corner.
    TopLeft,
    /// Top-right corner.
    TopRight,
    /// Bottom-left corner.
    BottomLeft,
    /// Bottom-right corner.
    BottomRight,
}

impl Anchor {
    /// Horizontal and vertical position as 0 (start), 1 (middle), 2 (end).
    const fn parts(self) -> (u16, u16) {
        match self {
            Self::Center => (1, 1),
            Self::Top => (1, 0),
            Self::Bottom => (1, 2),
            Self::Left => (0, 1),
            Self::Right => (2, 1),
            Self::TopLeft => (0, 0),
            Self::TopRight => (2, 0),
            Self::BottomLeft => (0, 2),
            Self::BottomRight => (2, 2),
        }
    }

    /// A `w` × `h` rectangle placed in `area` (shrunk by `margin`), moved by `offset`
    /// (columns, rows), and kept inside `area`.
    #[must_use]
    pub fn place(self, area: Rect, w: u16, h: u16, margin: u16, offset: (i16, i16)) -> Rect {
        let w = w.min(area.width);
        let h = h.min(area.height);
        let inner = shrink(area, margin, w, h);
        let (px, py) = self.parts();
        let x = inner.x + (inner.width - w) * px / 2;
        let y = inner.y + (inner.height - h) * py / 2;
        Rect::new(
            shift(x, offset.0, area.x, area.right().saturating_sub(w)),
            shift(y, offset.1, area.y, area.bottom().saturating_sub(h)),
            w,
            h,
        )
    }
}

/// `area` minus `margin` on every side, but never smaller than `w` × `h`.
fn shrink(area: Rect, margin: u16, w: u16, h: u16) -> Rect {
    let mx = margin.min(area.width.saturating_sub(w) / 2);
    let my = margin.min(area.height.saturating_sub(h) / 2);
    Rect::new(
        area.x + mx,
        area.y + my,
        area.width - 2 * mx,
        area.height - 2 * my,
    )
}

fn shift(v: u16, by: i16, lo: u16, hi: u16) -> u16 {
    let moved = i32::from(v) + i32::from(by);
    let clamped = moved.clamp(i32::from(lo), i32::from(hi.max(lo)));
    u16::try_from(clamped).unwrap_or(lo)
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Rect = Rect::new(0, 0, 100, 30);

    #[test]
    fn center_matches_fit() {
        assert_eq!(
            Anchor::Center.place(A, 40, 10, 0, (0, 0)),
            crate::fit(A, 40, 10)
        );
    }

    #[test]
    fn corners_respect_the_margin() {
        assert_eq!(
            Anchor::TopLeft.place(A, 10, 5, 2, (0, 0)),
            Rect::new(2, 2, 10, 5)
        );
        assert_eq!(
            Anchor::BottomRight.place(A, 10, 5, 2, (0, 0)),
            Rect::new(88, 23, 10, 5)
        );
    }

    #[test]
    fn offset_is_clamped_to_the_area() {
        let r = Anchor::Center.place(A, 40, 10, 0, (500, -500));
        assert_eq!(r, Rect::new(60, 0, 40, 10));
    }

    #[test]
    fn bigger_than_area_shrinks() {
        let r = Anchor::Top.place(Rect::new(3, 3, 20, 4), 60, 40, 5, (0, 0));
        assert_eq!(r, Rect::new(3, 3, 20, 4));
    }
}

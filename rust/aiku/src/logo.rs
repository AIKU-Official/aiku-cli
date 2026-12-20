//! The AIKU logo (aiku-page `public/assets/aiku-logo-green.png`) drawn in the terminal.
//!
//! The logo is four strokes with round ends: a `<`, an `I`, a `K` and a backwards `C`. Here
//! it is kept as that geometry, on the PNG's 640×200 canvas, and rasterised to quadrant
//! blocks (2×2 pixels a cell) at whatever size fits, so it stays crisp at every width.
//! Each column takes its colour from the brand gradient, green to teal.

use crate::colors::{gradient, Rgb};

const CANVAS_W: f32 = 640.0;
const CANVAS_H: f32 = 200.0;
/// Half the stroke width.
const RADIUS: f32 = 23.0;

type Point = (f32, f32);

const SEGMENTS: [(Point, Point); 8] = [
    // <
    ((122.0, 23.0), (24.0, 100.0)),
    ((24.0, 100.0), (122.0, 177.0)),
    // I
    ((220.0, 23.0), (220.0, 177.0)),
    // K
    ((318.0, 23.0), (318.0, 177.0)),
    ((336.0, 100.0), (420.0, 23.0)),
    ((336.0, 100.0), (420.0, 177.0)),
    // the straight ends of the backwards C
    ((516.0, 23.0), (540.0, 23.0)),
    ((516.0, 177.0), (540.0, 177.0)),
];

/// The backwards C's curve: the right half of a circle.
const ARC_CENTER: Point = (540.0, 100.0);
const ARC_RADIUS: f32 = 77.0;

fn segment_distance(p: Point, a: Point, b: Point) -> f32 {
    let (px, py) = (p.0 - a.0, p.1 - a.1);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 {
        0.0
    } else {
        ((px * dx + py * dy) / len2).clamp(0.0, 1.0)
    };
    let (cx, cy) = (px - t * dx, py - t * dy);
    (cx * cx + cy * cy).sqrt()
}

fn inside(p: Point) -> bool {
    if SEGMENTS
        .iter()
        .any(|(a, b)| segment_distance(p, *a, *b) <= RADIUS)
    {
        return true;
    }
    if p.0 >= ARC_CENTER.0 {
        let (dx, dy) = (p.0 - ARC_CENTER.0, p.1 - ARC_CENTER.1);
        return ((dx * dx + dy * dy).sqrt() - ARC_RADIUS).abs() <= RADIUS;
    }
    false
}

const QUADRANTS: [char; 16] = [
    ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
];

/// One cell of the logo: a block character, coloured unless it is a space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub color: Option<Rgb>,
}

/// How many rows the logo takes at `cols` columns, with cells twice as tall as wide.
pub fn rows_for(cols: u16) -> u16 {
    ((f32::from(cols) * CANVAS_H / CANVAS_W) / 2.0)
        .round()
        .max(1.0) as u16
}

/// The columns for a logo `rows` tall.
pub fn cols_for(rows: u16) -> u16 {
    (f32::from(rows) * 2.0 * CANVAS_W / CANVAS_H).round() as u16
}

/// The logo at `cols` columns: `rows_for(cols)` rows of cells.
pub fn render(cols: u16) -> Vec<Vec<Cell>> {
    let cols = cols.max(8);
    let rows = rows_for(cols);
    // A little margin so the round ends are not clipped.
    let margin = 2.0;
    let unit_x = (CANVAS_W + 2.0 * margin) / f32::from(cols * 2);
    let unit_y = (CANVAS_H + 2.0 * margin) / f32::from(rows * 2);
    const SAMPLES: usize = 4;
    let mut grid = Vec::with_capacity(rows as usize);
    for row in 0..rows {
        let mut line = Vec::with_capacity(cols as usize);
        for col in 0..cols {
            let mut bits = 0usize;
            for (bit, (sx, sy)) in [(0u16, 0u16), (1, 0), (0, 1), (1, 1)].iter().enumerate() {
                let x0 = f32::from(col * 2 + sx) * unit_x - margin;
                let y0 = f32::from(row * 2 + sy) * unit_y - margin;
                let mut hits = 0;
                for i in 0..SAMPLES {
                    for j in 0..SAMPLES {
                        let x = x0 + (i as f32 + 0.5) / SAMPLES as f32 * unit_x;
                        let y = y0 + (j as f32 + 0.5) / SAMPLES as f32 * unit_y;
                        if inside((x, y)) {
                            hits += 1;
                        }
                    }
                }
                if hits * 2 >= SAMPLES * SAMPLES {
                    bits |= 1 << bit;
                }
            }
            let t = f32::from(col) / f32::from(cols.saturating_sub(1).max(1));
            line.push(Cell {
                ch: QUADRANTS[bits],
                color: (bits != 0).then(|| gradient(t)),
            });
        }
        grid.push(line);
    }
    grid
}

/// The logo as plain text, for tests.
pub fn text(cols: u16) -> Vec<String> {
    render(cols)
        .into_iter()
        .map(|line| line.into_iter().map(|c| c.ch).collect::<String>())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_logo_proportions() {
        assert_eq!(rows_for(32), 5);
        assert_eq!(cols_for(5), 32);
        let lines = text(32);
        assert_eq!(lines.len(), 5);
        assert!(lines.iter().all(|l| l.chars().count() == 32));
    }

    #[test]
    fn draws_four_separate_letters() {
        // Every letter has ink, and the gaps between them are empty columns.
        let grid = render(38);
        let inked: Vec<bool> = (0..38)
            .map(|c| grid.iter().any(|row| row[c].ch != ' '))
            .collect();
        let runs = inked.windows(2).filter(|w| !w[0] && w[1]).count() + usize::from(inked[0]);
        assert_eq!(runs, 4, "{:?}", text(38));
    }
}

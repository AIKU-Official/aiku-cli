//! The brand colours (aiku-page `src/app/globals.css` and the brand colour map) and how
//! much colour the terminal can show: true colour, else the nearest of 256.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// Main #2, PANTONE 7479 C: `--color-green-500`.
pub const GREEN: Rgb = Rgb(0x21, 0xd0, 0x81);
/// Main #1, PANTONE 333 C: the other end of the brand gradient.
pub const TEAL: Rgb = Rgb(0x40, 0xda, 0xc5);
/// `--color-green-300`, for text that should read as green but lighter.
pub const GREEN_LIGHT: Rgb = Rgb(0x85, 0xe5, 0xba);
/// The brand black, `--color-ink`.
pub const INK: Rgb = Rgb(0x1d, 0x1d, 0x1d);
/// Neutral grey for secondary text that reads on dark and light backgrounds alike.
pub const MUTED: Rgb = Rgb(0x8c, 0x8c, 0x8c);
/// Borders that are not focused.
pub const LINE: Rgb = Rgb(0x55, 0x55, 0x55);
/// `--color-amber-400`.
pub const AMBER: Rgb = Rgb(0xf2, 0xc3, 0x35);
pub const RED: Rgb = Rgb(0xe5, 0x48, 0x4d);
pub const WHITE: Rgb = Rgb(0xff, 0xff, 0xff);
/// The site's tag hues as its dark theme draws them (`globals.css`, `-800` under `.dark`):
/// grades 주니어 sprout, 시니어 sky, OB sand; titles 회장 amber, 부회장 silver.
pub const SPROUT: Rgb = Rgb(0xb7, 0xdc, 0x62);
pub const SKY: Rgb = Rgb(0x8c, 0xcb, 0xf3);
pub const SAND: Rgb = Rgb(0xd7, 0xc5, 0x9e);
pub const AMBER_TAG: Rgb = Rgb(0xf2, 0xc9, 0x4c);
pub const SILVER: Rgb = Rgb(0xc3, 0xcb, 0xd7);

/// The hue of a grade key or a title, as on the site; None for others.
pub fn tag_color(tag: &str) -> Option<Rgb> {
    // A position says whose it is first: 9기 회장.
    match tag.rsplit(' ').next().unwrap_or(tag) {
        "junior" => Some(SPROUT),
        "senior" => Some(SKY),
        "ob" => Some(SAND),
        "회장" => Some(AMBER_TAG),
        "부회장" => Some(SILVER),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Depth {
    TrueColor,
    Ansi256,
    /// `NO_COLOR`, or output that is not a terminal.
    None,
}

impl Depth {
    /// What the terminal says it can show. Windows Terminal, iTerm, WezTerm, VS Code and
    /// most Linux terminals set `COLORTERM`; macOS Terminal gets 256 colours.
    pub fn detect() -> Depth {
        Depth::from_env(|key| std::env::var(key).ok())
    }

    pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Depth {
        if get("NO_COLOR").is_some_and(|v| !v.is_empty()) {
            return Depth::None;
        }
        let colorterm = get("COLORTERM").unwrap_or_default().to_ascii_lowercase();
        if colorterm == "truecolor" || colorterm == "24bit" {
            return Depth::TrueColor;
        }
        if get("WT_SESSION").is_some() {
            return Depth::TrueColor;
        }
        let program = get("TERM_PROGRAM").unwrap_or_default();
        if matches!(
            program.as_str(),
            "iTerm.app" | "WezTerm" | "vscode" | "ghostty" | "Hyper" | "Tabby"
        ) {
            return Depth::TrueColor;
        }
        if get("TERM").is_some_and(|t| t.contains("truecolor") || t.contains("direct")) {
            return Depth::TrueColor;
        }
        Depth::Ansi256
    }
}

/// The xterm-256 index nearest to a colour: the 6×6×6 cube or the grey ramp.
pub fn ansi256(Rgb(r, g, b): Rgb) -> u8 {
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let nearest = |v: u8| -> usize {
        LEVELS
            .iter()
            .enumerate()
            .min_by_key(|(_, l)| (i32::from(**l) - i32::from(v)).abs())
            .map(|(i, _)| i)
            .unwrap_or(0)
    };
    let (ri, gi, bi) = (nearest(r), nearest(g), nearest(b));
    let cube = Rgb(LEVELS[ri], LEVELS[gi], LEVELS[bi]);
    let cube_index = 16 + 36 * ri + 6 * gi + bi;
    let avg = (u16::from(r) + u16::from(g) + u16::from(b)) / 3;
    let grey_step = ((avg.saturating_sub(3)) / 10).min(23) as u8;
    let grey_value = 8 + 10 * grey_step;
    let grey = Rgb(grey_value, grey_value, grey_value);
    let distance = |Rgb(a, b2, c): Rgb| -> i32 {
        let d = |x: u8, y: u8| (i32::from(x) - i32::from(y)).pow(2);
        d(a, r) + d(b2, g) + d(c, b)
    };
    if distance(grey) < distance(cube) {
        232 + grey_step
    } else {
        cube_index as u8
    }
}

/// A point between two colours, `t` from 0 to 1.
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Rgb(channel(a.0, b.0), channel(a.1, b.1), channel(a.2, b.2))
}

/// The brand gradient, green on the left to teal on the right.
pub fn gradient(t: f32) -> Rgb {
    mix(GREEN, TEAL, t)
}

/// The colour as anstyle needs it for printed output.
pub fn anstyle_color(color: Rgb, depth: Depth) -> Option<anstyle::Color> {
    match depth {
        Depth::TrueColor => Some(anstyle::Color::Rgb(anstyle::RgbColor(
            color.0, color.1, color.2,
        ))),
        Depth::Ansi256 => Some(anstyle::Color::Ansi256(anstyle::Ansi256Color(ansi256(
            color,
        )))),
        Depth::None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_256_colours_near_the_brand() {
        // #21D081 is nearest to cube (0, 215, 135): index 16 + 0 + 6*4 + 2 = 42.
        assert_eq!(ansi256(GREEN), 42);
        assert_eq!(ansi256(Rgb(0, 0, 0)), 16);
        assert_eq!(ansi256(Rgb(128, 128, 128)), 244);
    }

    #[test]
    fn colours_a_position_of_any_generation() {
        assert_eq!(tag_color("9기 회장"), Some(AMBER_TAG));
        assert_eq!(tag_color("8기 부회장"), Some(SILVER));
        assert_eq!(tag_color("회장"), Some(AMBER_TAG));
        assert_eq!(tag_color("8기 기술학술부장"), None);
    }

    #[test]
    fn reads_the_terminal_from_the_environment() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |key: &str| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| v.to_string())
            }
        };
        assert_eq!(
            Depth::from_env(env(&[("COLORTERM", "truecolor")])),
            Depth::TrueColor
        );
        assert_eq!(
            Depth::from_env(env(&[("WT_SESSION", "x")])),
            Depth::TrueColor
        );
        assert_eq!(
            Depth::from_env(env(&[("TERM_PROGRAM", "Apple_Terminal")])),
            Depth::Ansi256
        );
        assert_eq!(
            Depth::from_env(env(&[("NO_COLOR", "1"), ("COLORTERM", "truecolor")])),
            Depth::None
        );
    }
}

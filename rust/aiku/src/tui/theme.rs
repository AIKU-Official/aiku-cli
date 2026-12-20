//! The TUI's colours, from `colors`, at the depth the terminal supports.

use ratatui::style::{Color, Modifier, Style};

use crate::colors::{self, ansi256, Depth, Rgb};
use crate::render::Tone;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub depth: Depth,
}

impl Theme {
    pub fn new(depth: Depth) -> Self {
        Theme { depth }
    }

    pub fn color(&self, rgb: Rgb) -> Color {
        match self.depth {
            Depth::TrueColor => Color::Rgb(rgb.0, rgb.1, rgb.2),
            Depth::Ansi256 => Color::Indexed(ansi256(rgb)),
            Depth::None => Color::Reset,
        }
    }

    fn fg(&self, rgb: Rgb) -> Style {
        Style::new().fg(self.color(rgb))
    }

    pub fn accent(&self) -> Style {
        self.fg(colors::GREEN)
    }

    pub fn teal(&self) -> Style {
        self.fg(colors::TEAL)
    }

    pub fn muted(&self) -> Style {
        self.fg(colors::MUTED)
    }

    pub fn bold(&self) -> Style {
        Style::new().add_modifier(Modifier::BOLD)
    }

    pub fn error(&self) -> Style {
        self.fg(colors::RED)
    }

    pub fn border(&self, focused: bool) -> Style {
        if focused {
            self.accent()
        } else {
            self.fg(colors::LINE)
        }
    }

    /// A filled label: dark text on a colour.
    pub fn pill(&self, background: Rgb) -> Style {
        if self.depth == Depth::None {
            return Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD);
        }
        Style::new()
            .fg(self.color(colors::INK))
            .bg(self.color(background))
            .add_modifier(Modifier::BOLD)
    }

    /// The selected row of a focused list.
    pub fn selected(&self, focused: bool) -> Style {
        if self.depth == Depth::None {
            return Style::new().add_modifier(Modifier::REVERSED);
        }
        if focused {
            self.pill(colors::GREEN)
        } else {
            Style::new()
                .fg(self.color(colors::WHITE))
                .bg(self.color(colors::LINE))
        }
    }

    pub fn risk(&self, risk: &str) -> Style {
        match risk {
            "read" => self.pill(colors::GREEN_LIGHT),
            "high" => self.pill(colors::RED),
            _ => self.pill(colors::AMBER),
        }
    }

    pub fn tone(&self, tone: Tone) -> Style {
        match tone {
            Tone::Plain => Style::new(),
            Tone::Key => self.accent(),
            Tone::Muted => self.muted(),
            Tone::Header => self.bold(),
            Tone::Title => self.teal().add_modifier(Modifier::BOLD),
        }
    }
}

//! Palette « Verre noir » de hdg-hyprland et jeux de glyphes.

use ratatui::style::{Color, Modifier, Style};

/// Glyphes employés par le rendu.
#[derive(Clone, Copy, Debug)]
pub struct Glyphs {
    pub brand: &'static str,
    /// Signal de 0 à 4 barres.
    pub signal: [&'static str; 5],
    pub ethernet: &'static str,
    pub vpn: &'static str,
    pub other: &'static str,
    pub locked: &'static str,
    pub saved: &'static str,
    pub active: &'static str,
    pub online: &'static str,
    pub offline: &'static str,
    pub warning: &'static str,
    pub down: &'static str,
    pub up: &'static str,
    pub spinner: &'static [&'static str],
}

/// Icônes JetBrainsMono Nerd Font, les mêmes que celles de la barre Quickshell.
const NERD: Glyphs = Glyphs {
    brand: "󰛳",
    signal: ["󰤯", "󰤟", "󰤢", "󰤥", "󰤨"],
    ethernet: "󰈀",
    vpn: "󰦝",
    other: "󰛳",
    locked: "󰌾",
    saved: "󰓎",
    active: "󰄬",
    online: "󰖟",
    offline: "󰪎",
    warning: "󰀦",
    down: "󰁅",
    up: "󰁝",
    spinner: &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"],
};

/// Caractères présents dans toute police, console Linux comprise.
const PLAIN: Glyphs = Glyphs {
    brand: "≡",
    signal: ["░", "▒", "▒", "▓", "█"],
    ethernet: "=",
    vpn: "#",
    other: "-",
    locked: "*",
    saved: "+",
    active: "•",
    online: "•",
    offline: "×",
    warning: "!",
    down: "↓",
    up: "↑",
    spinner: &["|", "/", "-", "\\"],
};

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub glyphs: Glyphs,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub accent: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    /// Fond de la ligne sélectionnée.
    pub lens: Color,
    pub rim: Color,
}

impl Theme {
    /// Couleurs exactes de `Theme.qml`, variante Noir mat pour les surfaces : un terminal
    /// ne sait pas mélanger des couches translucides.
    pub const TRUECOLOR: Self = Self {
        glyphs: NERD,
        text: Color::Rgb(0xee, 0xf1, 0xf4),
        muted: Color::Rgb(0x9a, 0xa6, 0xb0),
        faint: Color::Rgb(0x5d, 0x69, 0x73),
        accent: Color::Rgb(0x9f, 0xb6, 0xc6),
        success: Color::Rgb(0x9f, 0xcb, 0xb0),
        warning: Color::Rgb(0xe2, 0xbd, 0x8f),
        danger: Color::Rgb(0xe8, 0x92, 0x8c),
        lens: Color::Rgb(0x16, 0x1d, 0x23),
        rim: Color::Rgb(0x2b, 0x33, 0x3a),
    };

    /// Repli sur les seize couleurs du terminal.
    pub const ANSI: Self = Self {
        glyphs: NERD,
        text: Color::Reset,
        muted: Color::Gray,
        faint: Color::DarkGray,
        accent: Color::Cyan,
        success: Color::Green,
        warning: Color::Yellow,
        danger: Color::Red,
        lens: Color::Reset,
        rim: Color::DarkGray,
    };

    #[must_use]
    pub fn plain(mut self) -> Self {
        self.glyphs = PLAIN;
        self
    }

    pub(super) fn text(&self) -> Style {
        Style::new().fg(self.text)
    }

    pub(super) fn muted(&self) -> Style {
        Style::new().fg(self.muted)
    }

    pub(super) fn faint(&self) -> Style {
        Style::new().fg(self.faint)
    }

    pub(super) fn accent(&self) -> Style {
        Style::new().fg(self.accent)
    }

    pub(super) fn strong(&self) -> Style {
        self.text().add_modifier(Modifier::BOLD)
    }

    pub(super) fn lens(&self) -> Style {
        Style::new().bg(self.lens)
    }
}

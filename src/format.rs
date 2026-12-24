//! Mise en forme des valeurs affichées.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Tronque à une largeur de colonne, avec une ellipse.
pub(crate) fn fit(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut used = 0;
    for grapheme in text.graphemes(true) {
        let next = grapheme.width();
        if used + next + 1 > width {
            break;
        }
        out.push_str(grapheme);
        used += next;
    }
    if width > 0 {
        out.push('…');
    }
    out
}

/// Débit en octets par seconde, dans les unités de la barre hdg-hyprland.
#[allow(clippy::cast_precision_loss)]
pub(crate) fn rate(bytes: u64) -> String {
    let value = bytes as f64;
    let text = match bytes {
        0..1_024 => return format!("{bytes} o/s"),
        1_024..1_048_576 => format!("{:.1} Ko/s", value / 1_024.0),
        1_048_576..1_073_741_824 => format!("{:.1} Mo/s", value / 1_048_576.0),
        _ => format!("{:.2} Go/s", value / 1_073_741_824.0),
    };
    text.replace('.', ",")
}

/// Débit de lien, à partir de kbit/s.
pub(crate) fn link(kilobits: u32) -> String {
    if kilobits >= 1_000_000 {
        let gigabits = f64::from(kilobits) / 1_000_000.0;
        format!("{gigabits:.1} Gbit/s")
            .replace(".0 ", " ")
            .replace('.', ",")
    } else {
        format!("{} Mbit/s", kilobits / 1_000)
    }
}

/// Ancienneté d'un instant Unix.
pub(crate) fn ago(now_ms: u64, timestamp: u64) -> String {
    if timestamp == 0 {
        return "Jamais".into();
    }
    let seconds = (now_ms / 1000).saturating_sub(timestamp);
    match seconds {
        0..60 => "À l'instant".into(),
        60..3_600 => format!("Il y a {} min", seconds / 60),
        3_600..86_400 => format!("Il y a {} h", seconds / 3_600),
        86_400..172_800 => "Hier".into(),
        172_800..5_184_000 => format!("Il y a {} jours", seconds / 86_400),
        5_184_000..63_072_000 => format!("Il y a {} mois", seconds / 2_592_000),
        _ => format!("Il y a {} ans", seconds / 31_536_000),
    }
}

/// Nombre suivi d'un nom accordé.
pub(crate) fn count(number: usize, singular: &str) -> String {
    if number > 1 {
        format!("{number} {singular}s")
    } else {
        format!("{number} {singular}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn troncature_par_largeur() {
        assert_eq!(fit("Livebox", 7), "Livebox");
        assert_eq!(fit("Livebox", 5), "Live…");
        assert_eq!(fit("日本語", 5), "日本…");
        assert_eq!(fit("日本語", 4), "日…");
        assert_eq!(fit("abc", 0), "");
    }

    #[test]
    fn debits() {
        assert_eq!(rate(512), "512 o/s");
        assert_eq!(rate(1_572_864), "1,5 Mo/s");
        assert_eq!(link(866_700), "866 Mbit/s");
        assert_eq!(link(1_000_000), "1 Gbit/s");
        assert_eq!(link(2_401_900), "2,4 Gbit/s");
    }

    #[test]
    fn anciennete() {
        let now = 1_000_000_000;
        assert_eq!(ago(now * 1000, 0), "Jamais");
        assert_eq!(ago(now * 1000, now - 7_200), "Il y a 2 h");
        assert_eq!(ago(now * 1000, now - 90_000), "Hier");
        assert_eq!(ago(now * 1000, now + 5), "À l'instant");
    }
}

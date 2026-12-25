//! Partage d'un réseau Wi-Fi par code QR.

use qrcode::{Color, EcLevel, QrCode};

use crate::model::{Secret, Ssid};

/// Matrice d'un code QR, marge comprise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matrix {
    pub width: usize,
    modules: Vec<bool>,
}

impl Matrix {
    /// Vrai pour un module sombre ; faux hors de la matrice.
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        x < self.width
            && self
                .modules
                .get(y * self.width + x)
                .copied()
                .unwrap_or(false)
    }
}

/// Marge claire exigée par la norme pour une lecture fiable (4 modules) ; 2 suffisent aux
/// appareils photo et font tenir le code dans un terminal de 24 lignes.
const QUIET: usize = 2;

/// Contenu du code, au format reconnu par Android et iOS ; `None` si le nom du réseau n'est
/// pas du texte, que ce format ne sait pas transporter.
pub fn payload(ssid: &Ssid, password: &Secret, hidden: bool) -> Option<String> {
    let ssid = std::str::from_utf8(&ssid.0).ok()?;
    let mut text = if password.is_empty() {
        format!("WIFI:T:nopass;S:{};", escape(ssid))
    } else {
        format!(
            "WIFI:T:WPA;S:{};P:{};",
            escape(ssid),
            escape(password.expose())
        )
    };
    if hidden {
        text.push_str("H:true;");
    }
    text.push(';');
    Some(text)
}

pub fn encode(text: &str) -> Option<Matrix> {
    let code = QrCode::with_error_correction_level(text, EcLevel::L).ok()?;
    let inner = code.width();
    let width = inner + 2 * QUIET;
    let colors = code.to_colors();
    let mut modules = vec![false; width * width];
    for (index, color) in colors.iter().enumerate() {
        let (x, y) = (index % inner + QUIET, index / inner + QUIET);
        modules[y * width + x] = *color == Color::Dark;
    }
    Some(Matrix { width, modules })
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | ';' | ',' | ':' | '"') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contenu_echappe() {
        let ssid = Ssid(b"Caf\xc3\xa9;1".to_vec());
        assert_eq!(
            payload(&ssid, &Secret::new(r"a\b:c"), true).as_deref(),
            Some(r"WIFI:T:WPA;S:Café\;1;P:a\\b\:c;H:true;;")
        );
        assert_eq!(
            payload(&ssid, &Secret::default(), false).as_deref(),
            Some(r"WIFI:T:nopass;S:Café\;1;;")
        );
        assert_eq!(payload(&Ssid(vec![0xff]), &Secret::default(), false), None);
    }

    #[test]
    fn matrice_bordee() {
        let matrix = encode("WIFI:T:nopass;S:x;;").expect("contenu court");
        assert!((0..matrix.width).all(|x| !matrix.is_dark(x, 0)));
        assert!(matrix.is_dark(QUIET, QUIET));
        assert!(!matrix.is_dark(matrix.width, 0));
    }
}

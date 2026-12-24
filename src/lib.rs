//! hdg-nm : interface `NetworkManager` en mode texte.
//!
//! Le cœur suit un flux unidirectionnel : les entrées et les événements modifient
//! [`app::App`], qui renvoie des [`message::Command`] à exécuter ; [`ui::render`] dessine
//! l'état sans jamais le modifier. Le système (`nm`, `terminal`) reste aux bords, ce qui
//! permet de tester et de faire tourner la même interface dans un navigateur.

pub mod app;
#[cfg(feature = "system")]
pub mod cli;
pub mod demo;
pub mod draft;
pub mod input;
pub mod message;
pub mod model;
#[cfg(feature = "system")]
pub mod nm;
pub mod share;
#[cfg(feature = "system")]
pub mod terminal;
pub mod ui;
pub mod wireguard;

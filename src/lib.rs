//! hdg-nm : interfaces `NetworkManager`, en fenêtre et en mode texte.
//!
//! Le cœur suit un flux unidirectionnel : les entrées et les événements modifient
//! [`app::App`], qui renvoie des [`message::Command`] à exécuter. L'état est ensuite dessiné
//! dans le terminal par [`ui::render`], ou décrit à la fenêtre par [`gui::Session`]. Le
//! système (`nm`, `terminal`) reste aux bords, ce qui permet de tester et de faire tourner la
//! même interface dans un navigateur.

pub mod app;
#[cfg(feature = "system")]
mod backend;
#[cfg(feature = "system")]
pub mod cli;
pub mod demo;
pub mod draft;
mod format;
#[cfg(feature = "system")]
pub mod gui;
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

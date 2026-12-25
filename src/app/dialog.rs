//! Fenêtres modales : invite, éditeur de profil, confirmation, menu, partage et aide.

use crate::{
    draft::{Draft, Field, Input},
    input::{Key, TextInput},
    message::{Command, SecretRequest},
    model::{Kind, Network, Secret, Ssid},
    share::{self, Matrix},
};

#[derive(Clone, Debug)]
pub enum Dialog {
    Help { scroll: u16 },
    Confirm(Confirm),
    Menu(Menu),
    Prompt(Prompt),
    Editor(Box<Editor>),
    Share(Box<Share>),
}

/// Suite à donner à une touche reçue par un dialogue.
#[derive(Debug)]
pub enum Outcome {
    /// Le dialogue reste ouvert.
    Stay,
    Close,
    /// Ferme puis exécute.
    Run(Command),
    /// Remplace par un autre dialogue.
    Open(Dialog),
}

#[derive(Clone, Debug)]
pub struct Confirm {
    pub title: String,
    pub text: String,
    pub accept: &'static str,
    /// Action destructive : signalée par la couleur d'alerte.
    pub danger: bool,
    pub command: Command,
}

impl Confirm {
    pub fn handle(&self, key: Key) -> Outcome {
        match key {
            Key::Enter | Key::Char('o' | 'O') => Outcome::Run(self.command.clone()),
            Key::Esc | Key::Char('n' | 'N' | 'q') => Outcome::Close,
            _ => Outcome::Stay,
        }
    }
}

/// Choix de la famille d'un nouveau profil.
#[derive(Clone, Debug, Default)]
pub struct Menu {
    pub cursor: usize,
}

impl Menu {
    pub const ITEMS: [(&'static str, &'static str); 4] = [
        ("Ethernet", "Profil filaire, adresse fixe ou automatique"),
        ("Wi-Fi", "Réseau masqué ou hors de portée"),
        ("VLAN", "Réseau étiqueté sur une interface existante"),
        ("WireGuard", "Importer un fichier wg-quick (.conf)"),
    ];

    pub fn handle(&mut self, key: Key) -> Outcome {
        let len = Self::ITEMS.len();
        match key {
            Key::Down | Key::Tab | Key::Char('j') => self.cursor = (self.cursor + 1) % len,
            Key::Up | Key::BackTab | Key::Char('k') => self.cursor = (self.cursor + len - 1) % len,
            Key::Enter => {
                return Outcome::Open(match self.cursor {
                    0 => Editor::create(Kind::Ethernet),
                    1 => Editor::create(Kind::Wifi),
                    2 => Editor::create(Kind::Vlan),
                    _ => Dialog::Prompt(Prompt::import()),
                });
            }
            Key::Esc | Key::Char('q') => return Outcome::Close,
            _ => {}
        }
        Outcome::Stay
    }
}

#[derive(Clone, Debug)]
pub struct Share {
    pub ssid: Ssid,
    pub password: Secret,
    pub reveal: bool,
    pub matrix: Matrix,
}

impl Share {
    pub fn new(ssid: Ssid, password: Secret, hidden: bool) -> Option<Self> {
        let matrix = share::encode(&share::payload(&ssid, &password, hidden)?)?;
        Some(Self {
            ssid,
            password,
            reveal: false,
            matrix,
        })
    }
}

/// Question posée par une [`Prompt`].
#[derive(Clone, Debug)]
pub enum Purpose {
    Join(Box<Network>),
    Hostname,
    ImportWireGuard,
    Secrets(u64),
}

#[derive(Clone, Debug)]
pub struct PromptField {
    pub key: String,
    pub label: String,
    pub masked: bool,
    pub input: TextInput,
}

#[derive(Clone, Debug)]
pub struct Prompt {
    pub purpose: Purpose,
    pub title: String,
    pub text: String,
    pub accept: &'static str,
    pub fields: Vec<PromptField>,
    pub focus: usize,
    pub reveal: bool,
    pub error: Option<String>,
}

impl Prompt {
    fn single(purpose: Purpose, title: String, accept: &'static str, field: PromptField) -> Self {
        Self {
            purpose,
            title,
            text: String::new(),
            accept,
            fields: vec![field],
            focus: 0,
            reveal: false,
            error: None,
        }
    }

    pub fn join(network: Network) -> Self {
        let field = PromptField {
            key: String::new(),
            label: "Mot de passe".into(),
            masked: true,
            input: TextInput::default(),
        };
        let title = network.ssid.to_string();
        let mut prompt = Self::single(Purpose::Join(Box::new(network)), title, "Connecter", field);
        if let Purpose::Join(network) = &prompt.purpose {
            prompt.text = format!("Réseau protégé par {}.", network.security.label());
        }
        prompt
    }

    pub fn hostname(current: &str) -> Self {
        let field = PromptField {
            key: String::new(),
            label: "Nom".into(),
            masked: false,
            input: TextInput::new(current),
        };
        Self::single(
            Purpose::Hostname,
            "Nom de la machine".into(),
            "Appliquer",
            field,
        )
    }

    pub fn import() -> Self {
        let field = PromptField {
            key: String::new(),
            label: "Fichier".into(),
            masked: false,
            input: TextInput::new("~/"),
        };
        let mut prompt = Self::single(
            Purpose::ImportWireGuard,
            "Importer un tunnel WireGuard".into(),
            "Importer",
            field,
        );
        prompt.text = "Le nom du fichier devient celui de l'interface.".into();
        prompt
    }

    pub fn secrets(request: SecretRequest) -> Self {
        let text = match (&request.message, request.retry) {
            (Some(message), _) => message.clone(),
            (None, true) => "Identifiants refusés. Vérifier la saisie.".into(),
            (None, false) => "Cette connexion réclame des identifiants.".into(),
        };
        Self {
            purpose: Purpose::Secrets(request.id),
            title: request.connection,
            text,
            accept: "Connecter",
            fields: request
                .fields
                .into_iter()
                .map(|field| PromptField {
                    key: field.key,
                    label: field.label,
                    masked: field.masked,
                    input: TextInput::default(),
                })
                .collect(),
            focus: 0,
            reveal: false,
            error: None,
        }
    }

    pub fn has_masked(&self) -> bool {
        self.fields.iter().any(|field| field.masked)
    }

    pub fn handle(&mut self, key: Key) -> Outcome {
        let last = self.fields.len().saturating_sub(1);
        match key {
            Key::Esc => {
                return match self.purpose {
                    Purpose::Secrets(request) => Outcome::Run(Command::AnswerSecrets {
                        request,
                        values: None,
                    }),
                    _ => Outcome::Close,
                };
            }
            Key::Ctrl('r') => self.reveal ^= true,
            Key::Enter if self.focus >= last => return self.submit(),
            Key::Enter | Key::Tab | Key::Down => self.focus = (self.focus + 1) % (last + 1),
            Key::BackTab | Key::Up => self.focus = (self.focus + last) % (last + 1),
            _ => {
                if let Some(field) = self.fields.get_mut(self.focus)
                    && field.input.handle(key)
                {
                    self.error = None;
                }
            }
        }
        Outcome::Stay
    }

    pub fn submit(&mut self) -> Outcome {
        let value = self.fields.first().map_or("", |f| f.input.text());
        let command = match &self.purpose {
            Purpose::Join(network) => {
                // Une phrase SAE pure n'a pas de longueur minimale, contrairement à WPA2.
                let check = if network.security == crate::model::Security::Sae {
                    if value.is_empty() {
                        Err("Le mot de passe est requis.".into())
                    } else {
                        Ok(())
                    }
                } else {
                    crate::draft::check_psk(value)
                };
                check.map(|()| Command::ConnectNetwork {
                    network: network.clone(),
                    password: Secret::new(value),
                })
            }
            Purpose::Hostname => {
                check_hostname(value.trim()).map(|()| Command::SetHostname(value.trim().to_owned()))
            }
            Purpose::ImportWireGuard if value.trim().is_empty() || value.trim() == "~/" => {
                Err("Indiquer un fichier .conf.".into())
            }
            Purpose::ImportWireGuard => Ok(Command::ImportWireGuard(value.trim().to_owned())),
            Purpose::Secrets(request) => {
                match self.fields.iter().position(|f| f.input.is_empty()) {
                    Some(empty) => {
                        self.focus = empty;
                        Err("Ce champ est requis.".into())
                    }
                    None => Ok(Command::AnswerSecrets {
                        request: *request,
                        values: Some(
                            self.fields
                                .iter()
                                .map(|f| (f.key.clone(), Secret::new(f.input.text())))
                                .collect(),
                        ),
                    }),
                }
            }
        };
        match command {
            Ok(command) => Outcome::Run(command),
            Err(reason) => {
                self.error = Some(reason);
                Outcome::Stay
            }
        }
    }
}

fn check_hostname(name: &str) -> Result<(), String> {
    let label = |part: &str| {
        (1..=63).contains(&part.len())
            && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            && !part.starts_with('-')
            && !part.ends_with('-')
    };
    if name.len() <= 64 && name.split('.').all(label) {
        Ok(())
    } else {
        Err("Lettres, chiffres et tirets uniquement, 64 caractères au plus.".into())
    }
}

/// Éditeur de profil. Le dernier rang est le bouton d'enregistrement.
#[derive(Clone, Debug)]
pub struct Editor {
    pub draft: Draft,
    original: Draft,
    pub focus: usize,
    pub input: TextInput,
    pub reveal: bool,
    pub error: Option<(Field, String)>,
    /// Échap a été pressé alors que des changements sont en attente.
    pub leaving: bool,
}

impl Editor {
    pub fn new(draft: Draft) -> Self {
        let mut editor = Self {
            original: draft.clone(),
            draft,
            focus: 0,
            input: TextInput::default(),
            reveal: false,
            error: None,
            leaving: false,
        };
        editor.load();
        editor
    }

    pub(crate) fn create(kind: Kind) -> Dialog {
        let mut draft = Draft::new(kind);
        draft.hidden = kind == Kind::Wifi;
        Dialog::Editor(Box::new(Self::new(draft)))
    }

    pub fn field(&self) -> Option<Field> {
        self.draft.fields().get(self.focus).copied()
    }

    fn load(&mut self) {
        self.input = match self.field() {
            Some(field) => TextInput::new(self.draft.value(field)),
            None => TextInput::default(),
        };
    }

    /// Place le curseur sur un champ ; au-delà du dernier, sur le bouton.
    pub fn focus_on(&mut self, index: usize) {
        self.focus = index.min(self.draft.fields().len());
        self.load();
    }

    /// Action directe d'un clic : bascule un choix, sinon place le curseur.
    pub fn click(&mut self, index: usize) {
        self.focus_on(index);
        if let Some(field) = self.field()
            && matches!(field.input(), Input::Choice | Input::Toggle)
        {
            self.change(field, true);
        }
    }

    fn change(&mut self, field: Field, forward: bool) {
        self.draft.cycle(field, forward);
        self.error = None;
    }

    pub fn handle(&mut self, key: Key) -> Outcome {
        let count = self.draft.fields().len() + 1;
        if key != Key::Esc {
            self.leaving = false;
        }
        let input = self.field().map(|field| (field, field.input()));
        match (key, input) {
            (Key::Esc, _) if self.leaving || self.draft == self.original => return Outcome::Close,
            (Key::Esc, _) => self.leaving = true,
            (Key::Ctrl('s'), _) | (Key::Enter, None) => return self.submit(),
            (Key::Ctrl('r'), _) => self.reveal ^= true,
            (Key::Tab | Key::Down | Key::Enter, _) => self.focus_on((self.focus + 1) % count),
            (Key::BackTab | Key::Up, _) => self.focus_on((self.focus + count - 1) % count),
            (Key::PageDown, _) => self.focus_on(self.focus + 8),
            (Key::PageUp, _) => self.focus_on(self.focus.saturating_sub(8)),
            (Key::Left, Some((field, Input::Choice | Input::Toggle))) => self.change(field, false),
            (Key::Right | Key::Char(' '), Some((field, Input::Choice | Input::Toggle))) => {
                self.change(field, true);
            }
            (key, Some((field, Input::Text | Input::Secret))) if self.input.handle(key) => {
                self.draft.set_text(field, self.input.text());
                self.error = None;
            }
            _ => {}
        }
        Outcome::Stay
    }

    pub fn paste(&mut self, text: &str) {
        if let Some(field) = self.field()
            && matches!(field.input(), Input::Text | Input::Secret)
        {
            self.input.insert(text);
            self.draft.set_text(field, self.input.text());
            self.error = None;
        }
    }

    pub fn submit(&mut self) -> Outcome {
        if self.draft.name.trim().is_empty() {
            self.draft.name = match self.draft.kind {
                Kind::Wifi => self.draft.ssid.clone(),
                Kind::Vlan => format!("VLAN {}", self.draft.vlan_id.trim()),
                kind => kind.label().into(),
            };
        }
        match self.draft.validate() {
            Ok(()) if self.draft.id.is_some() && self.draft == self.original => Outcome::Close,
            Ok(()) => Outcome::Run(Command::SaveProfile(Box::new(self.draft.clone()))),
            Err((field, reason)) => {
                let index = self.draft.fields().iter().position(|f| *f == field);
                self.focus_on(index.unwrap_or(0));
                self.error = Some((field, reason));
                Outcome::Stay
            }
        }
    }
}

/// Modification par la fenêtre, champ par champ.
#[cfg(feature = "system")]
impl Editor {
    pub(crate) fn is_modified(&self) -> bool {
        self.draft != self.original
    }

    /// Applique une modification faite hors de la saisie au clavier.
    pub(crate) fn edit(&mut self, change: impl FnOnce(&mut Draft)) {
        change(&mut self.draft);
        self.leaving = false;
        self.error = None;
        self.load();
    }
}

//! Tests de la fenêtre sans affichage : demandes JSON en entrée, état JSON en sortie. La
//! démonstration tient lieu de `NetworkManager`, avec une horloge simulée.

use hdg_nm::{
    demo::{Demo, WRONG_PASSWORD},
    gui::Session,
    message::{Command, Event},
};
use serde_json::{Value, json};

const START: u64 = 1_767_225_600_000;

struct Window {
    session: Session,
    demo: Demo,
    now: u64,
    sent: Vec<Command>,
}

impl Window {
    fn new() -> Self {
        let mut window = Self {
            session: Session::new(START),
            demo: Demo::new(START),
            now: START,
            sent: Vec::new(),
        };
        window.wait(5_000);
        window
    }

    fn wait(&mut self, duration: u64) {
        let end = self.now + duration;
        while self.now < end {
            self.now += 100;
            self.session.on_tick(self.now);
            for event in self.demo.poll(self.now) {
                self.session.on_event(event);
            }
        }
    }

    fn ask(&mut self, request: &Value) {
        let request = serde_json::from_value(request.clone()).expect("demande valide");
        for command in self.session.on_request(request) {
            self.sent.push(command.clone());
            self.demo.send(command, self.now);
        }
        self.wait(100);
    }

    fn state(&self) -> Value {
        serde_json::to_value(self.session.state()).expect("état représentable en JSON")
    }

    fn group(&self, title: &str) -> Vec<String> {
        let state = self.state();
        let groups = state["groups"].as_array().expect("groupes");
        groups
            .iter()
            .filter(|group| group["title"] == title)
            .flat_map(|group| group["items"].as_array().expect("éléments").clone())
            .map(|item| item["name"].as_str().expect("nom").to_owned())
            .collect()
    }

    fn item(&self, name: &str) -> Value {
        let state = self.state();
        let groups = state["groups"].as_array().expect("groupes");
        groups
            .iter()
            .flat_map(|group| group["items"].as_array().expect("éléments").clone())
            .find(|item| item["name"] == name)
            .unwrap_or_else(|| panic!("« {name} » absent"))
    }

    fn on(&mut self, method: &str, name: &str) {
        let id = self.item(name)["id"].clone();
        self.ask(&json!({ "method": method, "id": id }));
    }

    fn accept(&mut self, values: &[&str]) {
        let id = self.state()["dialog"]["id"].clone();
        self.ask(&json!({ "method": "accept", "id": id, "values": values }));
    }

    fn field(&self, key: &str) -> Value {
        self.state()["dialog"]["sections"]
            .as_array()
            .expect("éditeur ouvert")
            .iter()
            .flat_map(|section| section["fields"].as_array().expect("champs").clone())
            .find(|field| field["key"] == key)
            .unwrap_or_else(|| panic!("champ {key} absent"))
    }
}

#[test]
fn etat_de_reference() {
    let mut window = Window::new();
    let id = window.item("Atelier")["id"].clone();
    window.ask(&json!({ "method": "open", "id": id }));
    let mut state = window.state();
    assert_eq!(state["program"], env!("CARGO_PKG_VERSION"));
    state["program"] = "[version]".into();
    let state = serde_json::to_string_pretty(&state).expect("JSON");
    insta::assert_snapshot!("fenetre", state);
}

#[test]
fn attente_puis_etat() {
    let session = Session::new(START);
    let state = serde_json::to_value(session.state()).expect("JSON");
    assert_eq!(state["ready"], false);
    assert_eq!(Window::new().state()["ready"], true);
}

#[test]
fn chaque_ligne_est_rangee_une_fois() {
    let window = Window::new();
    assert_eq!(window.group("Connecté"), ["Atelier"]);
    assert_eq!(window.group("Réseaux connus"), ["Café du Port"]);
    assert_eq!(window.group("Profils"), ["Bureau filaire"]);
    assert_eq!(window.group("Tunnels"), ["wg-bureau"]);
    assert_eq!(window.group("Hors de portée"), ["Partage mobile"]);
    assert_eq!(window.group("À proximité").len(), 5);
}

#[test]
fn rejoindre_avec_un_mot_de_passe() {
    let mut window = Window::new();
    window.on("activate", "Voisin du dessus");
    assert_eq!(window.state()["dialog"]["kind"], "prompt");
    window.accept(&["court"]);
    let dialog = window.state()["dialog"].clone();
    assert!(dialog["error"].is_string());
    assert_eq!(
        dialog["fields"][0]["value"], "court",
        "la saisie est gardée"
    );
    window.accept(&["assez long"]);
    assert!(window.state()["dialog"].is_null());
    assert_eq!(window.item("Voisin du dessus")["status"], "busy");
    window.wait(4_000);
    assert_eq!(window.group("Connecté"), ["Voisin du dessus"]);
}

#[test]
fn mot_de_passe_refuse_puis_abandon() {
    let mut window = Window::new();
    window.on("activate", "Voisin du dessus");
    let first = window.state()["dialog"]["id"].clone();
    window.accept(&[WRONG_PASSWORD]);
    window.wait(2_000);
    let second = window.state()["dialog"].clone();
    assert_ne!(second["id"], first, "la seconde question vide la saisie");
    assert_eq!(second["fields"][0]["value"], "");
    window.ask(&json!({ "method": "cancel" }));
    assert!(
        window
            .group("À proximité")
            .contains(&"Voisin du dessus".into())
    );
}

/// NetworkManager peut retirer une question et en poser une autre pendant la saisie.
#[test]
fn reponse_a_une_question_remplacee() {
    let mut window = Window::new();
    window.on("activate", "Voisin du dessus");
    let stale = window.state()["dialog"]["id"].clone();
    window.ask(&json!({ "method": "cancel" }));
    window.on("activate", "Atelier");
    window.on("activate", "Maison des associations");
    let sent = window.sent.len();
    for id in [stale, Value::Null] {
        window.ask(&json!({ "method": "accept", "id": id, "values": ["mot de passe"] }));
        let dialog = window.state()["dialog"].clone();
        assert_eq!(dialog["title"], "Maison des associations");
        assert_eq!(dialog["fields"][0]["value"], "");
    }
    assert_eq!(window.sent.len(), sent, "aucun mot de passe transmis");
}

#[test]
fn reseau_d_entreprise_ouvre_l_editeur() {
    let mut window = Window::new();
    assert_eq!(window.item("eduroam")["action"], "Configurer");
    window.on("activate", "eduroam");
    assert_eq!(window.field("Ssid")["value"], "eduroam");
    assert_eq!(window.field("Identity")["input"], "text");
}

#[test]
fn modifier_un_profil() {
    let mut window = Window::new();
    window.on("edit", "Bureau filaire");
    let method = "Ip(V4, Method)";
    let index = window.field(method)["options"]
        .as_array()
        .and_then(|options| options.iter().position(|option| option == "Manuelle"));
    window.ask(&json!({ "method": "choose", "field": method, "index": index }));
    assert_eq!(window.field(method)["value"], "Manuelle");
    window.accept(&[]);
    assert!(window.field("Ip(V4, Addresses)")["error"].is_string());
    window.ask(&json!({
        "method": "set-text", "field": "Ip(V4, Addresses)", "value": "192.0.2.9/24\n"
    }));
    assert!(window.field("Ip(V4, Addresses)")["error"].is_null());
    window.ask(&json!({ "method": "toggle", "field": "Autoconnect" }));
    window.accept(&[]);
    let Some(Command::SaveProfile(draft)) = window.sent.last() else {
        panic!("enregistrement attendu : {:?}", window.sent);
    };
    assert_eq!(draft.ip4.addresses, "192.0.2.9/24");
    assert!(!draft.autoconnect);
    assert_eq!(window.state()["notice"]["level"], "success");
}

#[test]
fn abandon_confirme_si_modifie() {
    let mut window = Window::new();
    let cancel = json!({ "method": "cancel" });
    window.on("edit", "Bureau filaire");
    window.ask(&json!({ "method": "set-text", "field": "Mtu", "value": "9000" }));
    window.ask(&cancel);
    assert_eq!(window.state()["dialog"]["leaving"], true);
    // Reprendre la saisie annule l'abandon.
    window.ask(&json!({ "method": "set-text", "field": "Mtu", "value": "9001" }));
    assert_eq!(window.state()["dialog"]["leaving"], false);
    window.ask(&cancel);
    window.ask(&cancel);
    assert!(window.state()["dialog"].is_null());
    window.on("edit", "Bureau filaire");
    window.ask(&cancel);
    assert!(window.state()["dialog"].is_null(), "rien à confirmer");
}

#[test]
fn page_ouverte_suit_le_reseau() {
    let mut window = Window::new();
    let id = window.item("Atelier")["id"].clone();
    window.ask(&json!({ "method": "open", "id": id }));
    assert!(window.state()["opened"]["traffic"]["received"]["label"].is_string());
    // Wi-Fi éteint : le réseau disparaît, son profil reste.
    window.ask(&json!({ "method": "toggle-wifi" }));
    let opened = window.state()["opened"].clone();
    assert_eq!(
        (&opened["name"], &opened["status"]),
        (&json!("Atelier"), &json!("idle"))
    );
    assert!(opened["traffic"].is_null());
    window.ask(&json!({ "method": "toggle-wifi" }));
    window.wait(4_000);
    window.on("forget", "Atelier");
    window.ask(&json!({ "method": "open", "id": null }));
    assert!(window.state()["opened"].is_null());
    assert!(window.group("À proximité").contains(&"Atelier".into()));
}

#[test]
fn partage_et_nom_de_la_machine() {
    let mut window = Window::new();
    window.on("share", "Atelier");
    let dialog = window.state()["dialog"].clone();
    let rows = dialog["rows"].as_array().expect("code QR").clone();
    assert!(
        rows.iter()
            .all(|row| row.as_str().map(str::len) == Some(rows.len()))
    );
    window.ask(&json!({ "method": "cancel" }));
    window.ask(&json!({ "method": "hostname" }));
    assert_eq!(window.state()["dialog"]["fields"][0]["value"], "archlinux");
    window.accept(&["atelier-1"]);
    assert_eq!(window.state()["hostname"], "atelier-1");
}

#[test]
fn panne_puis_reprise() {
    let mut window = Window::new();
    window.on("edit", "Atelier");
    window.session.on_event(Event::Unavailable("arrêté".into()));
    let state = window.state();
    assert_eq!(state["unavailable"], "arrêté");
    assert!(state["dialog"].is_null() && state["groups"] == json!([]));
    // Une demande partie juste avant la panne ne doit rien casser.
    window.ask(&json!({ "method": "scan" }));
    window.ask(&json!({ "method": "create", "kind": "wifi" }));
    assert!(window.state()["dialog"].is_null());
    for event in Demo::new(window.now).poll(window.now) {
        window.session.on_event(event);
    }
    assert!(window.state()["unavailable"].is_null());
}

/// Au repos, l'état ne change pas : rien n'est envoyé à la fenêtre et aucun réveil n'est prévu.
#[test]
fn silence_au_repos() {
    let mut window = Window::new();
    let before = window.state();
    window.wait(30_000);
    assert_eq!(window.state(), before);
    assert_eq!(window.session.deadline(), None);
}

/// Demandes tirées au hasard, y compris périmées ou hors contexte.
#[test]
fn demandes_aleatoires() {
    let mut seed = 11_u64;
    let mut random = |max: usize| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(seed >> 33).unwrap_or(0) % max
    };
    let mut window = Window::new();
    let ids: Vec<Value> = [
        "Atelier",
        "eduroam",
        "wg-bureau",
        "Bureau filaire",
        "Imprimante-2F",
    ]
    .iter()
    .map(|name| window.item(name)["id"].clone())
    .chain([json!("profile:/absent"), json!("n'importe quoi")])
    .collect();
    let fields = [
        "Name",
        "Ssid",
        "Security",
        "Password",
        "Ip(V4, Method)",
        "Hidden",
        "Absent",
    ];
    for _ in 0..4_000 {
        let id = &ids[random(ids.len())];
        let field = fields[random(fields.len())];
        let request = match random(18) {
            0 | 1 => json!({ "method": "open", "id": id }),
            2 | 3 => json!({ "method": "activate", "id": id }),
            4 => json!({ "method": "toggle-autoconnect", "id": id }),
            5 => json!({ "method": "share", "id": id }),
            6 | 7 => json!({ "method": "edit", "id": id }),
            8 => json!({ "method": "forget", "id": id }),
            9 => json!({ "method": "set-text", "field": field, "value": "é/".repeat(random(40)) }),
            10 => json!({ "method": "choose", "field": field, "index": random(9) }),
            11 => json!({ "method": "toggle", "field": field }),
            12 => {
                let id = window.state()["dialog"]["id"].clone();
                json!({ "method": "accept", "id": id, "values": vec!["valeur"; random(3)] })
            }
            13 => json!({ "method": "cancel" }),
            14 => json!({ "method": "create", "kind": "vlan" }),
            15 => json!({ "method": "scan" }),
            16 => json!({ "method": "toggle-wifi" }),
            _ => json!({ "method": "hostname" }),
        };
        window.ask(&request);
        window.state();
    }
}

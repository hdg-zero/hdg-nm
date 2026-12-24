//! Tests du Wi-Fi contre un véritable `NetworkManager` et un vrai `wpa_supplicant`.
//!
//! Les radios sont simulées par le noyau (`mac80211_hwsim`) dans une machine virtuelle
//! jetable, que `tests/wifi.sh` prépare. Le parcours est unique et ordonné : une seule carte
//! cliente existe.

mod common;

use common::Client;
use hdg_nm::{
    message::{Command, Event},
    model::{Phase, Secret, Security},
};

/// Le nom mêle un accent et un séparateur du format des codes QR.
const WPA2: &str = "Café;1";
const WPA3: &str = "hdg-wpa3";
const PASSWORD: &str = "correct horse";

fn join(client: &Client, name: &str, password: &str) {
    client.send(Command::ConnectNetwork {
        network: Box::new(client.network(name).cloned().expect("réseau visible")),
        password: Secret::new(password),
    });
}

async fn wait_visible(client: &mut Client, name: &str) {
    client.send(Command::Scan);
    client
        .until("réseau visible", |c| c.network(name).is_some())
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "exige des radios simulées"]
async fn parcours_wifi() {
    let mut client = Client::connect().await;
    client
        .until("carte prête", |c| {
            c.snapshot.has_wifi() && c.snapshot.wifi_enabled
        })
        .await;
    wait_visible(&mut client, WPA2).await;
    wait_visible(&mut client, WPA3).await;
    let security = |c: &Client, name| c.network(name).map(|n| n.security);
    assert_eq!(security(&client, WPA2), Some(Security::Psk));
    assert_eq!(security(&client, WPA3), Some(Security::Sae));
    client.log.clear();

    // Mauvais mot de passe, puis abandon : aucun profil ne reste.
    join(&client, WPA2, "mauvais-mot-de-passe");
    client
        .until("mot de passe refusé", |c| c.request().is_some())
        .await;
    let request = client.request().cloned().expect("demande reçue");
    assert!(request.retry);
    assert_eq!(request.connection, WPA2);
    client.send(Command::AnswerSecrets {
        request: request.id,
        values: None,
    });
    client
        .until("profil provisoire supprimé", |c| c.profile(WPA2).is_none())
        .await;
    assert_eq!(client.errors(), Vec::<&str>::new());

    // Mauvais mot de passe, puis correction : la connexion aboutit et le profil reste.
    wait_visible(&mut client, WPA2).await;
    client.log.clear();
    join(&client, WPA2, "mauvais-mot-de-passe");
    client
        .until("mot de passe refusé", |c| c.request().is_some())
        .await;
    let request = client.request().cloned().expect("demande reçue");
    client.send(Command::AnswerSecrets {
        request: request.id,
        values: Some(vec![("psk".into(), Secret::new(PASSWORD))]),
    });
    client
        .until("connexion WPA2", |c| {
            c.network(WPA2).is_some_and(|n| n.phase == Phase::Active)
        })
        .await;
    let device = client.snapshot.primary().expect("route par défaut");
    assert!(device.ip4.addresses[0].starts_with("192.0.2."));
    assert!(client.network(WPA2).is_some_and(|n| n.profile.is_some()));

    // Le mot de passe enregistré est le bon.
    client.send(Command::ShareProfile(client.id(WPA2)));
    let shared = |c: &Client| {
        c.log.iter().find_map(|event| match event {
            Event::Share { ssid, password, .. } => Some((ssid.clone(), password.clone())),
            _ => None,
        })
    };
    client.until("partage", |c| shared(c).is_some()).await;
    let (ssid, password) = shared(&client).expect("partage reçu");
    assert_eq!(ssid.0, WPA2.as_bytes());
    assert_eq!(password.expose(), PASSWORD);

    // Changer de réseau remplace la connexion.
    join(&client, WPA3, PASSWORD);
    client
        .until("connexion WPA3", |c| {
            c.network(WPA3).is_some_and(|n| n.phase == Phase::Active)
                && c.phase(WPA2) == Phase::Idle
        })
        .await;

    assert_eq!(client.errors(), Vec::<&str>::new());

    // La coupure éteint aussi les radios des points d'accès simulés : la reconnexion ne peut
    // pas être vérifiée ici.
    client.send(Command::SetWifi(false));
    client
        .until("Wi-Fi coupé", |c| {
            !c.snapshot.wifi_enabled && c.snapshot.networks.is_empty()
        })
        .await;
    client.send(Command::SetWifi(true));
    client
        .until("Wi-Fi rallumé", |c| c.snapshot.wifi_enabled)
        .await;
    for name in [WPA2, WPA3] {
        client.delete(name).await;
    }
}

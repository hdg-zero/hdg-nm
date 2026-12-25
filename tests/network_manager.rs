//! Tests d'intégration contre un véritable `NetworkManager`.
//!
//! Ils modifient la configuration réseau : ils sont ignorés par défaut et se lancent dans un
//! conteneur jetable avec `tests/integration.sh`.
//!
//! Deux fils d'exécution sont nécessaires : `nmcli` bloque le sien, et peut attendre une
//! réponse de l'agent de secrets du client testé.

mod common;

use std::{
    process::Command as Process,
    time::{Duration, Instant},
};

use common::{Client, TIMEOUT, nmcli};
use hdg_nm::{
    draft::{Draft, IpDraft, IpMethod},
    message::{Command, Event},
    model::{Kind, Phase, Secret, Snapshot},
};

/// Interface de test créée par le script.
const INTERFACE: &str = "hdgt0";

fn wired(name: &str) -> Draft {
    Draft {
        name: name.into(),
        interface: INTERFACE.into(),
        autoconnect: false,
        ip4: IpDraft {
            method: IpMethod::Manual,
            addresses: "192.0.2.10/24".into(),
            gateway: "192.0.2.1".into(),
            routes: "198.51.100.0/24 192.0.2.254 77".into(),
            ..IpDraft::default()
        },
        ip6: IpDraft {
            method: IpMethod::Disabled,
            ..IpDraft::default()
        },
        ..Draft::new(Kind::Ethernet)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "modifie la configuration réseau"]
async fn cycle_de_vie_d_un_profil() {
    let mut client = Client::connect().await;
    let device = |c: &Client| {
        c.snapshot
            .devices
            .iter()
            .find(|d| d.interface == INTERFACE)
            .cloned()
            .expect("interface de test présente")
    };
    assert!(device(&client).managed);

    client.save(wired("hdg-cycle")).await;
    client
        .until("profil listé", |c| c.profile("hdg-cycle").is_some())
        .await;
    client.activate("hdg-cycle");
    client
        .until("activation", |c| c.phase("hdg-cycle") == Phase::Active)
        .await;
    client
        .until("adresse", |c| {
            device(c).ip4.addresses == ["192.0.2.10/24"] && device(c).ip4.gateway == "192.0.2.1"
        })
        .await;
    assert_eq!(device(&client).connection, "hdg-cycle");

    // Un réglage inconnu de l'éditeur survit à une modification.
    nmcli(&[
        "connection",
        "modify",
        "hdg-cycle",
        "ipv4.dad-timeout",
        "42",
    ]);
    let mut draft = client.load("hdg-cycle").await;
    assert_eq!(draft.ip4.routes, "198.51.100.0/24 192.0.2.254 77");
    draft.ip4.dns = "192.0.2.53".into();
    draft.ip4.addresses = "192.0.2.11/24".into();
    client.save(draft).await;
    assert!(
        matches!(
            client.log.last(),
            Some(Event::ProfileSaved { active: true, .. })
        ),
        "{:?}",
        client.log
    );
    let show = |field| nmcli(&["-g", field, "connection", "show", "hdg-cycle"]);
    assert_eq!(show("ipv4.dad-timeout"), "42");
    assert_eq!(show("ipv4.addresses"), "192.0.2.11/24");
    assert_eq!(show("ipv4.dns"), "192.0.2.53");
    assert_eq!(show("ipv6.method"), "disabled");

    client.send(Command::SetAutoconnect(client.id("hdg-cycle"), true));
    client
        .until("connexion automatique", |c| {
            c.profile("hdg-cycle").is_some_and(|p| p.autoconnect)
        })
        .await;

    let active = client
        .profile("hdg-cycle")
        .and_then(|p| p.active.clone())
        .expect("profil actif");
    client.send(Command::Deactivate(active));
    client
        .until("désactivation", |c| c.phase("hdg-cycle") == Phase::Idle)
        .await;
    client.delete("hdg-cycle").await;
    assert_eq!(client.errors(), Vec::<&str>::new());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "modifie la configuration réseau"]
async fn agent_de_secrets() {
    let mut client = Client::connect().await;
    nmcli(&[
        "connection",
        "add",
        "type",
        "ethernet",
        "con-name",
        "hdg-8021x",
        "ifname",
        INTERFACE,
        "autoconnect",
        "no",
        "802-1x.eap",
        "peap",
        "802-1x.phase2-auth",
        "mschapv2",
        "802-1x.identity",
        "alice",
        "802-1x.password-flags",
        "0",
    ]);
    client
        .until("profil listé", |c| c.profile("hdg-8021x").is_some())
        .await;

    client.activate("hdg-8021x");
    client
        .until("demande de mot de passe", |c| c.request().is_some())
        .await;
    let request = client.request().cloned().expect("demande reçue");
    assert_eq!(request.connection, "hdg-8021x");
    assert_eq!(request.fields.len(), 1);
    assert_eq!(request.fields[0].key, "password");

    // Annuler interrompt la connexion, sans message d'erreur.
    client.send(Command::AnswerSecrets {
        request: request.id,
        values: None,
    });
    client
        .until("abandon", |c| c.phase("hdg-8021x") == Phase::Idle)
        .await;
    assert_eq!(client.errors(), Vec::<&str>::new());

    client.log.clear();
    client.activate("hdg-8021x");
    client
        .until("nouvelle demande", |c| c.request().is_some())
        .await;
    let request = client.request().cloned().expect("demande reçue");
    client.send(Command::AnswerSecrets {
        request: request.id,
        values: Some(vec![("password".into(), Secret::new("s3cret"))]),
    });
    // NetworkManager enregistre le secret transmis par l'agent.
    let stored = || {
        nmcli(&[
            "-s",
            "-g",
            "802-1x.password",
            "connection",
            "show",
            "hdg-8021x",
        ])
    };
    let deadline = Instant::now() + TIMEOUT;
    while stored() != "s3cret" {
        assert!(Instant::now() < deadline, "secret non enregistré");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // Modifier le profil ne perd pas le secret.
    client.send(Command::SetAutoconnect(client.id("hdg-8021x"), true));
    client
        .until("modification", |c| {
            c.profile("hdg-8021x").is_some_and(|p| p.autoconnect)
        })
        .await;
    assert_eq!(stored(), "s3cret");
    client.delete("hdg-8021x").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "modifie la configuration réseau"]
async fn import_wireguard() {
    let mut client = Client::connect().await;
    let key = "yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=";
    let path = std::env::temp_dir().join("hdg-wg0.conf");
    std::fs::write(
        &path,
        format!(
            "[Interface]\nPrivateKey = {key}\nAddress = 10.8.0.2/24\nDNS = 10.8.0.1\nPostUp = true\n\
             [Peer]\nPublicKey = {key}\nPresharedKey = {key}\nAllowedIPs = 10.8.0.0/24\n\
             Endpoint = vpn.example:51820\nPersistentKeepalive = 25\n"
        ),
    )
    .expect("fichier temporaire");
    client.send(Command::ImportWireGuard(path.display().to_string()));
    client
        .until("import", |c| {
            assert_eq!(c.errors(), Vec::<&str>::new());
            c.profile("hdg-wg0").is_some()
        })
        .await;
    let show = |field| nmcli(&["-s", "-g", field, "connection", "show", "hdg-wg0"]);
    assert_eq!(show("wireguard.private-key"), key);
    assert_eq!(show("connection.autoconnect"), "no");
    assert_eq!(show("ipv4.dns"), "10.8.0.1");
    let profile = client.profile("hdg-wg0").expect("profil importé");
    assert_eq!(profile.kind, Kind::WireGuard);

    // Renommer relit et renvoie la clé privée comme la clé partagée du pair.
    let mut draft = client.load("hdg-wg0").await;
    draft.name = "hdg-tunnel".into();
    client.save(draft).await;
    let file = nmcli(&["-g", "connection.uuid", "connection", "show", "hdg-tunnel"]);
    let stored = std::fs::read_dir("/etc/NetworkManager/system-connections")
        .expect("dossier des profils")
        .filter_map(|entry| std::fs::read_to_string(entry.ok()?.path()).ok())
        .find(|text| text.contains(&file))
        .expect("profil enregistré");
    // `GetSecrets` ne renvoie que des pairs partiels : les fusionner est délicat.
    assert!(stored.contains("endpoint=vpn.example:51820"), "{stored}");
    assert!(stored.contains("allowed-ips=10.8.0.0/24;"), "{stored}");
    assert!(stored.contains(&format!("private-key={key}")), "clé privée");
    assert!(
        stored.contains(&format!("preshared-key={key}")),
        "clé partagée"
    );
    client
        .until("renommage", |c| c.profile("hdg-tunnel").is_some())
        .await;
    client.delete("hdg-tunnel").await;
}

/// Tout processus peut adresser un signal au client : seul celui de `NetworkManager` compte.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "demande un bus système"]
async fn signal_usurpe_ignore() {
    let mut client = Client::connect().await;
    let bus = |arguments: &[&str]| {
        let output = Process::new("dbus-send")
            .arg("--system")
            .args(arguments)
            .output()
            .expect("dbus-send installé");
        assert!(output.status.success(), "{arguments:?}");
        String::from_utf8(output.stdout).expect("UTF-8")
    };
    let names = bus(&[
        "--print-reply=literal",
        "--dest=org.freedesktop.DBus",
        "/",
        "org.freedesktop.DBus.ListNames",
    ]);
    for name in names
        .split_whitespace()
        .filter(|name| name.starts_with(':'))
    {
        bus(&[
            "--type=signal",
            &format!("--dest={name}"),
            "/org/freedesktop/NetworkManager/Devices/1",
            "org.freedesktop.NetworkManager.Device.StateChanged",
            "uint32:120",
            "uint32:100",
            "uint32:7",
        ]);
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    // Une vraie erreur sert de repère : la fausse serait arrivée avant.
    client.send(Command::ImportWireGuard("/absent.conf".into()));
    client
        .until("fichier absent", |c| !c.errors().is_empty())
        .await;
    assert!(
        client.errors()[0].contains("introuvable"),
        "{:?}",
        client.errors()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "redémarre NetworkManager"]
async fn reprise_apres_redemarrage() {
    let mut client = Client::connect().await;
    let run = |program: &str, arguments: &[&str]| {
        let status = Process::new(program)
            .args(arguments)
            .status()
            .expect("commande installée");
        assert!(status.success(), "{program} {arguments:?}");
    };
    run("pkill", &["-x", "NetworkManager"]);
    client
        .until("arrêt signalé", |c| {
            c.log
                .iter()
                .any(|event| matches!(event, Event::Unavailable(_)))
        })
        .await;
    client.snapshot = Snapshot::default();
    run("NetworkManager", &[]);
    client
        .until("reprise", |c| {
            c.snapshot
                .devices
                .iter()
                .any(|d| d.interface == INTERFACE && d.managed)
        })
        .await;
}

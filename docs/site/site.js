import init, { Player, shortcuts } from "./demo/hdg_nm_web.js";

const $ = (id) => document.getElementById(id);
const screen = $("ecran");
const input = $("saisie");
const status = $("etat");
const HINT = status.textContent;

// --- Terminal de démonstration ---------------------------------------------------------

let player;
let timer = 0;
let visible = true;
let size = [0, 0];

/** Adapte la grille à la largeur, sans descendre sous les 40 colonnes de l'interface. */
function measure() {
  const width = $("terminal").clientWidth - 24;
  const columns = Math.max(40, Math.min(110, Math.floor(width / 9)));
  const font = width / columns / 0.6;
  screen.style.fontSize = `${font}px`;
  // Une hauteur entière évite les interstices entre les lignes.
  screen.style.setProperty("--ligne", `${Math.round(font * 1.32)}px`);
  return [columns, columns >= 96 ? 28 : 24];
}

function start() {
  size = measure();
  player?.free();
  player = new Player(Date.now(), ...size);
  screen.replaceChildren(...Array.from({ length: size[1] }, () => document.createElement("div")));
  draw();
}

function draw() {
  clearTimeout(timer);
  if (!player) return;
  if (player.quit) {
    start();
    return;
  }
  const changed = player.frame(Date.now());
  for (let i = 0; i < changed.length; i += 2) {
    // Le module échappe tout texte avant de produire ces lignes.
    screen.children[changed[i]].innerHTML = changed[i + 1];
  }
  // Le clavier virtuel ne s'ouvre que lorsqu'une saisie est possible.
  input.inputMode = player.at_rest ? "none" : "text";
  const delay = player.next(Date.now());
  if (visible && !document.hidden && delay >= 0) timer = setTimeout(draw, Math.max(delay, 16));
}

function press(name, control = false, shift = false) {
  const used = player.key(name, control, shift, Date.now());
  if (used) draw();
  return used;
}

function listen() {
  input.value = " ";
  input.addEventListener("keydown", (event) => {
    if (event.isComposing || event.metaKey) return;
    stopScenario();
    if (event.key === "Escape" && player.at_rest) {
      input.blur();
      return;
    }
    // AltGr s'annonce comme Ctrl+Alt sous Windows : le caractère prime.
    if (press(event.key, event.ctrlKey && !event.altKey, event.shiftKey)) event.preventDefault();
  });
  // Claviers virtuels et touches mortes n'émettent qu'un événement de saisie.
  input.addEventListener("input", (event) => {
    if (event.isComposing) return;
    if (event.inputType === "deleteContentBackward") press("Backspace");
    else for (const character of event.data ?? "") press(character);
    input.value = " ";
  });
  input.addEventListener("compositionend", (event) => {
    for (const character of event.data) press(character);
    input.value = " ";
  });
  input.addEventListener("paste", (event) => {
    event.preventDefault();
    player.paste(event.clipboardData.getData("text"));
    draw();
  });
  input.addEventListener("click", (event) => {
    stopScenario();
    const box = screen.getBoundingClientRect();
    const column = Math.floor(((event.clientX - box.left) / box.width) * size[0]);
    const row = Math.floor(((event.clientY - box.top) / box.height) * size[1]);
    if (column < 0 || row < 0 || column >= size[0] || row >= size[1]) return;
    player.click(column, row, Date.now());
    draw();
  });
  new ResizeObserver(() => {
    const next = measure();
    if (next[0] === size[0] && next[1] === size[1]) return;
    size = next;
    player.resize(...size);
    screen.replaceChildren(...Array.from({ length: size[1] }, () => document.createElement("div")));
    draw();
  }).observe($("terminal"));
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
    draw();
  }).observe($("terminal"));
  document.addEventListener("visibilitychange", draw);
}

// --- Scénarios -------------------------------------------------------------------------

const text = (value) => ({ text: value });
const pause = (ms) => ({ pause: ms });
const say = (value) => ({ say: value });
const times = (count, key) => Array(count).fill(key);

const SCENARIOS = {
  rejoindre: [
    say("Filtrer la liste avec « / »."), "/", text("voisin"), "Enter",
    say("Entrée ouvre la saisie du mot de passe."), "Enter", text("correct horse"),
    say("Ctrl+R révèle la saisie."), "^r", pause(900),
    say("Chaque étape de la connexion s'affiche."), "Enter", pause(3200), "Escape",
  ],
  refus: [
    "/", text("voisin"), "Enter", "Enter",
    say("Un mot de passe erroné…"), text("mauvais-mot-de-passe"), "Enter", pause(1600),
    say("…est redemandé aussitôt. Aucun profil n'est gardé en cas d'abandon."), pause(1400),
    text("correct horse"), "Enter", pause(3200), "Escape",
  ],
  adresse: [
    say("Vue Connexions, puis « e » pour modifier un profil."), "2", ...times(3, "ArrowDown"), "e",
    ...times(5, "ArrowDown"),
    say("La flèche droite change la configuration IPv4."), "ArrowRight", pause(700), "ArrowDown",
    text("192.0.2.24/24"), "ArrowDown", text("192.0.2.1"),
    say("Ctrl+S vérifie les champs et enregistre."), pause(600), "^s", pause(1200),
  ],
  partage: [
    say("« p » affiche le code QR du réseau enregistré."), "p", pause(2200),
    say("« r » révèle le mot de passe."), "r", pause(1800),
  ],
  radio: [
    say("« w » éteint la radio…"), "w", pause(1800),
    say("…et la rallume. Le réseau connu est rejoint."), "w", pause(3200),
  ],
};

let running = 0;

function stopScenario() {
  if (!running) return;
  running = 0;
  status.textContent = HINT;
}

async function play(steps) {
  const token = (running = Date.now() + Math.random());
  const wait = (ms) => new Promise((done) => setTimeout(done, ms));
  start();
  $("terminal").scrollIntoView({ block: "nearest" });
  for (const step of steps) {
    if (running !== token) return;
    if (step.say) {
      status.textContent = step.say;
      await wait(500);
    } else if (step.pause) {
      await wait(step.pause);
    } else if (step.text) {
      for (const character of step.text) {
        if (running !== token) return;
        press(character);
        await wait(45);
      }
    } else {
      if (step.length === 2 && step[0] === "^") press(step[1], true);
      else press(step);
      await wait(320);
    }
  }
  if (running === token) {
    running = 0;
    status.textContent = `Fin du scénario. ${HINT}`;
  }
}

// --- Raccourcis ------------------------------------------------------------------------

function listShortcuts() {
  const flat = shortcuts();
  const list = $("touches");
  const items = [];
  for (let i = 0; i < flat.length; i += 4) {
    const [keys, help, views, key] = flat.slice(i, i + 4);
    const item = document.createElement("li");
    const cap = document.createElement(key ? "button" : "kbd");
    cap.textContent = keys;
    if (key) {
      cap.type = "button";
      cap.setAttribute("aria-label", `${keys} : ${help}`);
      cap.addEventListener("click", () => {
        stopScenario();
        // Une touche réservée à une vue y conduit d'abord.
        const view = views.split(",");
        if (view.length < 3) {
          press("Escape");
          press({ "Wi-Fi": "1", Connexions: "2", Appareils: "3" }[view[0]]);
        }
        if (key.startsWith("Shift+")) press(key.slice(6), false, true);
        else press(key);
        $("terminal").scrollIntoView({ block: "center" });
        input.focus({ preventScroll: true });
      });
    }
    const label = document.createElement("span");
    label.textContent = help;
    item.append(cap, label);
    list.append(item);
    items.push({ item, search: `${keys} ${help}`.toLowerCase(), views: views ? views.split(",") : ["fenetre"] });
  }
  let view = "";
  const filter = () => {
    const needle = $("recherche").value.trim().toLowerCase();
    let shown = 0;
    for (const entry of items) {
      const keep = (!view || entry.views.includes(view)) && entry.search.includes(needle);
      entry.item.hidden = !keep;
      shown += keep;
    }
    $("aucun").hidden = shown > 0;
  };
  $("recherche").addEventListener("input", filter);
  const buttons = document.querySelectorAll("[data-vue]");
  for (const button of buttons) {
    button.addEventListener("click", () => {
      view = button.dataset.vue;
      for (const other of buttons) other.setAttribute("aria-pressed", other === button);
      filter();
    });
  }
}

// --- Schéma ----------------------------------------------------------------------------

const NODES = {
  terminal: [90, 165, "Terminal", "clavier, souris", "src/terminal.rs", "Traduit les touches et les clics, puis affiche l'image calculée. Remet le terminal en état, même en cas d'arrêt brutal."],
  etat: [310, 80, "État", "App", "src/app/mod.rs", "Contient tout ce que l'écran montre. Chaque entrée ou événement le modifie, et il répond par la liste des commandes à exécuter. Il ne fait aucune entrée-sortie, ce qui permet de l'exécuter dans cette page."],
  rendu: [310, 250, "Rendu", "ui::render", "src/ui/mod.rs", "Fonction pure : le même état donne toujours la même image. Elle signale aussi les zones cliquables."],
  client: [540, 80, "Client D-Bus", "nm", "src/nm/mod.rs", "Exécute les commandes et relit l'état complet après chaque rafale de signaux, avec un délai de regroupement de 60 ms."],
  agent: [540, 250, "Agent de secrets", "nm::agent", "src/nm/agent.rs", "Répond quand NetworkManager réclame un mot de passe. Il n'accepte que les appels de ce service et ne conserve rien."],
  nm: [800, 165, "NetworkManager", "service système", "src/nm/proxies.rs", "Seul à modifier le réseau et à enregistrer les profils. polkit y vérifie les droits de l'utilisateur."],
};
const LINKS = {
  touche: "M150 142 L238 100",
  image: "M238 230 L150 188",
  dessin: "M310 112 L310 216",
  commande: "M382 66 L466 66",
  evenement: "M466 94 L384 94",
  appel: "M614 72 C680 72 720 90 762 130",
  signal: "M726 158 C680 150 650 130 604 114",
  demande: "M740 200 C690 212 660 226 616 240",
  question: "M476 218 L372 114",
};
const STEPS = [
  ["terminal", ["touche"], "Entrée est pressée sur un réseau inconnu. Le terminal transmet la touche à l'état."],
  ["etat", ["dessin", "image"], "L'état ouvre une demande de mot de passe et vérifie sa longueur. Rien n'est encore envoyé."],
  ["client", ["commande", "appel"], "La saisie validée devient la commande ConnectNetwork. Le client appelle AddAndActivateConnection, qui crée le profil et lance la connexion en un seul échange."],
  ["nm", ["signal", "evenement"], "NetworkManager s'associe au point d'accès et publie sa progression. Chaque rafale de signaux donne une nouvelle photographie de l'état."],
  ["agent", ["demande", "question"], "Si le mot de passe est refusé, NetworkManager interroge l'agent, qui fait rouvrir la saisie. Un abandon supprime le profil créé."],
  ["rendu", ["dessin", "image"], "Une fois la connexion établie, le profil est gardé et l'écran affiche l'adresse et le débit. Au repos, plus aucun calcul n'a lieu."],
];

function diagram() {
  const svg = $("schema");
  const box = (id, [x, y, title, detail]) => `
    <g class="noeud" data-id="${id}" tabindex="0" role="button" aria-label="${title}">
      <rect x="${x - 76}" y="${y - 32}" width="152" height="64" rx="12"/>
      <text x="${x}" y="${y - 3}">${title}</text><text class="petit" x="${x}" y="${y + 17}">${detail}</text>
    </g>`;
  const tip = (id, color) => `<marker id="${id}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="${id === "pointe" ? 9 : 5}" markerHeight="${id === "pointe" ? 9 : 5}" orient="auto"><path d="M0 0L10 5L0 10z" style="fill:${color};stroke:none;marker:none"/></marker>`;
  svg.innerHTML = `<defs>${tip("pointe", "#4b5761")}${tip("pointe-active", "#9fcbb0")}</defs>
    <rect class="zone" x="222" y="20" width="176" height="290" rx="16"/><text class="petit" x="310" y="304">sans entrée-sortie</text>
    ${Object.entries(LINKS).map(([id, d]) => `<path id="lien-${id}" d="${d}"/>`).join("")}
    ${Object.entries(NODES).map(([id, node]) => box(id, node)).join("")}`;

  let step = 0;
  const highlight = (id, links, description) => {
    for (const node of svg.querySelectorAll(".noeud")) node.classList.toggle("actif", node.dataset.id === id);
    for (const link of Object.keys(LINKS)) $(`lien-${link}`).classList.toggle("actif", links.includes(link));
    const [, , title, , file, role] = NODES[id];
    $("bloc").textContent = title;
    $("role").textContent = description ?? role;
    $("fichier").textContent = file;
    $("fichier").href = `https://github.com/hdg-zero/hdg-nm/blob/main/${file}`;
  };
  const show = (index) => {
    step = index;
    highlight(...STEPS[step]);
    $("rang").textContent = `Étape ${step + 1} sur ${STEPS.length}`;
    $("precedent").disabled = step === 0;
    $("suivant").disabled = step === STEPS.length - 1;
  };
  $("precedent").addEventListener("click", () => show(step - 1));
  $("suivant").addEventListener("click", () => show(step + 1));
  const choose = (event) => {
    const node = event.target.closest?.(".noeud");
    if (!node || (event.type === "keydown" && event.key !== "Enter" && event.key !== " ")) return;
    event.preventDefault();
    highlight(node.dataset.id, []);
  };
  svg.addEventListener("click", choose);
  svg.addEventListener("keydown", choose);
  show(0);
}

// --- Démarrage -------------------------------------------------------------------------

diagram();
try {
  await Promise.all([init(), document.fonts.load("15px hdg-mono"), document.fonts.load("700 15px hdg-mono")]);
  $("capture").hidden = true;
  screen.hidden = false;
  input.hidden = false;
  start();
  listen();
  listShortcuts();
  for (const button of document.querySelectorAll("[data-scenario]")) {
    button.addEventListener("click", () => play(SCENARIOS[button.dataset.scenario]));
  }
} catch (error) {
  console.error(error);
  status.textContent = "La démonstration interactive n'a pas pu démarrer dans ce navigateur. L'image ci-dessus montre l'interface.";
  for (const button of document.querySelectorAll("[data-scenario]")) button.disabled = true;
}

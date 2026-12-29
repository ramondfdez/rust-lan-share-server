"use strict";

const ICONS = {
  logo: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="12" r="2.4"/><circle cx="18" cy="6" r="2.4"/><circle cx="18" cy="18" r="2.4"/><path d="M8.2 11l7.6-4M8.2 13l7.6 4"/></svg>',
  share: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4 14v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4"/><path d="M12 15V4"/><path d="m8 8 4-4 4 4"/></svg>',
  activity: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12h4l3-8 4 16 3-8h4"/></svg>',
  folder: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>',
  file: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"/><path d="M14 3v5h5"/></svg>',
  copy: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V6a2 2 0 0 1 2-2h9"/></svg>',
  open: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 4h6v6"/><path d="M20 4 10 14"/><path d="M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/></svg>',
  lock: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/></svg>',
  alert: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M12 8v4M12 16h.01"/></svg>',
  play: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M8 5.5v13a1 1 0 0 0 1.5.86l10.5-6.5a1 1 0 0 0 0-1.72L9.5 4.64A1 1 0 0 0 8 5.5z"/></svg>',
  stop: '<svg viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="6" width="12" height="12" rx="2"/></svg>',
  requests: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12"/><path d="m7 11 5 5 5-5"/><path d="M5 20h14"/></svg>',
  devices: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="13" height="10" rx="1.5"/><path d="M1.5 18h16"/><rect x="18" y="9" width="4" height="9" rx="1"/></svg>',
  data: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><ellipse cx="12" cy="6" rx="8" ry="3"/><path d="M4 6v6c0 1.7 3.6 3 8 3s8-1.3 8-3V6"/><path d="M4 12v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6"/></svg>',
};

// Outside Tauri (plain browser) the UI runs against a demo backend so it can be previewed.
const tauri = window.__TAURI__;
const api = tauri ? tauri.core.invoke : demoInvoke;
const listen = tauri ? tauri.event.listen : demoListen;

const state = {
  view: "share",
  info: { running: false, directory: null, port: null, lan: true, url: null, local_ip: "" },
  directory: null,
  port: 8080,
  lan: true,
  error: null,
  busy: false,
  qr: "",
  events: [],
  clients: new Set(),
  bytes: 0,
  requests: 0,
  blocked: false,
};

const $ = (selector) => document.querySelector(selector);
const esc = (text) =>
  String(text).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

function formatBytes(bytes) {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit++;
  }
  return `${value.toFixed(value >= 100 ? 0 : 1)} ${units[unit]}`;
}

const folderName = (path) => (path ? path.split(/[\\/]/).filter(Boolean).pop() || path : "");
const clock = (ms) => new Date(ms).toLocaleTimeString("es-ES", { hour: "2-digit", minute: "2-digit", second: "2-digit" });

function toast(message) {
  const el = $("#toast");
  el.textContent = message;
  el.classList.add("show");
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => el.classList.remove("show"), 1800);
}

/* ---------- Views ---------- */

function renderSetup() {
  const chosen = Boolean(state.directory);
  return `
    <div class="page-head">
      <h2>Comparte una carpeta</h2>
      <p>Cualquier dispositivo de tu red podrá explorarla y descargar su contenido desde el navegador.</p>
    </div>
    <div class="stack">
      <div class="folder ${chosen ? "chosen" : ""}">
        <div class="folder-icon">${ICONS.folder}</div>
        <div class="folder-body">
          ${
            chosen
              ? `<div class="folder-title">${esc(folderName(state.directory))}</div>
                 <div class="folder-path" title="${esc(state.directory)}"><bdo dir="ltr">${esc(state.directory)}</bdo></div>`
              : `<div class="folder-title">Ninguna carpeta seleccionada</div>
                 <div class="folder-empty">Elige la carpeta que quieres compartir.</div>`
          }
        </div>
        <button class="btn ${chosen ? "" : "primary"}" data-action="pick">${chosen ? "Cambiar…" : "Elegir carpeta…"}</button>
      </div>

      <div class="grid-2">
        <div class="card field">
          <label class="field-label" for="port">Puerto</label>
          <div class="stepper">
            <input id="port" type="number" min="1024" max="65535" value="${state.port}" inputmode="numeric" />
            <button data-action="port-down" aria-label="Reducir puerto">−</button>
            <button data-action="port-up" aria-label="Aumentar puerto">+</button>
          </div>
          <p class="field-hint">8080 funciona bien en la mayoría de redes.</p>
        </div>
        <div class="card field">
          <span class="field-label">Quién puede acceder</span>
          <div class="segmented">
            <button class="${state.lan ? "on" : ""}" data-action="scope-lan">Red local</button>
            <button class="${state.lan ? "" : "on"}" data-action="scope-local">Solo este equipo</button>
          </div>
          <p class="field-hint">${state.lan ? "Visible para dispositivos de tu Wi-Fi o cable." : "Nadie más en la red podrá conectarse."}</p>
        </div>
      </div>

      ${
        state.error
          ? `<div class="notice error">${ICONS.alert}<div><strong>No se pudo iniciar</strong><p>${esc(state.error)}</p></div></div>`
          : `<div class="notice">${ICONS.lock}<div><strong>Acceso de solo lectura</strong><p>Quien se conecte podrá ver y descargar archivos, pero nunca modificarlos. Los archivos ocultos no se comparten.</p></div></div>`
      }

      <button class="btn primary large" data-action="start" ${state.busy || !chosen ? "disabled" : ""}>
        ${ICONS.play}<span>${state.busy ? "Iniciando…" : "Iniciar uso compartido"}</span>
      </button>
    </div>`;
}

function renderRunning() {
  const { info } = state;
  const recent = state.events.slice(0, 5);
  return `
    <div class="stack">
      <div class="card hero">
        <div>
          <span class="live-pill"><i class="dot live"></i>Compartiendo en vivo</span>
          <h2>${esc(folderName(info.directory))}</h2>
          <div class="folder-path" title="${esc(info.directory)}"><bdo dir="ltr">${esc(info.directory)}</bdo></div>

          <div class="url-box">
            <span class="url-text">${esc(info.url)}</span>
            <button class="btn small" data-action="copy">${ICONS.copy}Copiar</button>
            <button class="btn small" data-action="open">${ICONS.open}Abrir</button>
          </div>
          <p class="hero-hint">${
            info.lan
              ? "Escribe esta dirección en cualquier dispositivo conectado a la misma red."
              : "Solo accesible desde este equipo."
          }</p>
          <div class="hero-actions">
            <button class="btn danger" data-action="stop">${ICONS.stop}Detener</button>
          </div>
        </div>
        ${
          info.lan && state.qr
            ? `<div class="qr"><div class="qr-frame">${state.qr}</div><span>Escanea con tu móvil</span></div>`
            : ""
        }
      </div>

      ${
        state.blocked
          ? `<div class="notice error"><p><strong>La red local no responde.</strong> El cortafuegos de macOS probablemente bloquea las conexiones entrantes. Ve a Ajustes del Sistema › Red › Cortafuegos › Opciones y permite «LAN Share» (o desactiva el bloqueo).</p></div>`
          : ""
      }

      <div class="stats">
        ${stat("a", ICONS.requests, state.requests, "Peticiones")}
        ${stat("b", ICONS.devices, state.clients.size, "Dispositivos")}
        ${stat("c", ICONS.data, formatBytes(state.bytes), "Datos servidos")}
      </div>

      <div class="card">
        <div class="section-head">
          <h3>Actividad reciente</h3>
          ${recent.length ? `<button class="link" data-action="goto-activity">Ver todo</button>` : ""}
        </div>
        ${recent.length ? `<div class="rows">${recent.map(eventRow).join("")}</div>` : emptyActivity()}
      </div>
    </div>`;
}

const stat = (tone, icon, value, label) => `
  <div class="card stat">
    <div class="stat-icon ${tone}">${icon}</div>
    <div><div class="stat-value">${value}</div><div class="stat-label">${label}</div></div>
  </div>`;

function eventRow(event) {
  const tone = event.kind === "error" ? "error" : event.kind === "file" ? "file" : "";
  const icon = event.kind === "file" ? ICONS.file : event.kind === "error" ? ICONS.alert : ICONS.folder;
  const badge = event.status < 400 ? "ok" : "err";
  return `
    <div class="row">
      <div class="row-icon ${tone}">${icon}</div>
      <div class="row-main">
        <div class="row-path">${esc(event.path)}</div>
        <div class="row-sub">${esc(event.client)} · ${clock(event.timestamp_ms)}</div>
      </div>
      <span class="row-size">${event.kind === "file" ? formatBytes(event.bytes) : ""}</span>
      <span class="badge ${badge}">${event.status}</span>
    </div>`;
}

const emptyActivity = () => `
  <div class="empty">
    <div class="empty-icon">${ICONS.activity}</div>
    <h3>Esperando conexiones</h3>
    <p>Las visitas y descargas aparecerán aquí en tiempo real.</p>
  </div>`;

function renderActivity() {
  const body = state.events.length
    ? `<div class="rows">${state.events.map(eventRow).join("")}</div>`
    : emptyActivity();
  return `
    <div class="page-head">
      <h2>Actividad</h2>
      <p>Visitas y descargas de los dispositivos conectados, en tiempo real.</p>
    </div>
    <div class="card">${body}</div>`;
}

/* ---------- Rendering ---------- */

function render() {
  const running = state.info.running;

  const dot = $("#status-dot");
  dot.className = `dot ${running ? "live" : ""}`;
  $("#status-text").textContent = running ? "Compartiendo" : "Detenido";
  $("#status-sub").textContent = running ? state.info.url.replace("http://", "") : "Sin compartir ninguna carpeta";

  const badge = $("#activity-badge");
  badge.hidden = !state.requests;
  badge.textContent = state.requests > 99 ? "99+" : state.requests;

  document.querySelectorAll(".nav-item").forEach((item) => {
    item.classList.toggle("active", item.dataset.view === state.view);
  });
  $("#view-title").textContent = state.view === "share" ? "Compartir" : "Actividad";
  $("#view-share").hidden = state.view !== "share";
  $("#view-activity").hidden = state.view !== "activity";

  if (state.view === "share") {
    // Avoid re-rendering the setup form while the user is typing in the port field.
    const typing = document.activeElement && document.activeElement.id === "port";
    if (!typing) $("#view-share").innerHTML = running ? renderRunning() : renderSetup();
  } else {
    $("#view-activity").innerHTML = renderActivity();
  }
}

/* ---------- Actions ---------- */

async function start() {
  state.error = null;
  state.busy = true;
  render();
  try {
    state.info = await api("start_server", { directory: state.directory, port: state.port, lan: state.lan });
    state.events = [];
    state.clients = new Set();
    state.bytes = 0;
    state.requests = 0;
    state.qr = state.info.lan ? await api("qr_svg", { text: state.info.url }) : "";
    state.blocked = false;
    api("check_reachable").then((ok) => {
      state.blocked = !ok;
      render();
    });
  } catch (error) {
    state.error = String(error);
  }
  state.busy = false;
  render();
}

async function stop() {
  state.info = await api("stop_server");
  state.qr = "";
  render();
}

const actions = {
  async pick() {
    const path = await api("pick_folder");
    if (path) {
      state.directory = path;
      state.error = null;
      render();
    }
  },
  start,
  stop,
  async copy() {
    await navigator.clipboard.writeText(state.info.url).catch(() => {});
    toast("Dirección copiada");
  },
  open: () => api("open_url", { url: state.info.url }),
  "goto-activity": () => setView("activity"),
  "port-up": () => setPort(state.port + 1),
  "port-down": () => setPort(state.port - 1),
  "scope-lan": () => { state.lan = true; render(); },
  "scope-local": () => { state.lan = false; render(); },
};

function setPort(value) {
  state.port = Math.min(65535, Math.max(1024, Number(value) || 8080));
  render();
}

function setView(view) {
  state.view = view;
  render();
}

function onEvent(event) {
  state.requests++;
  state.clients.add(event.client);
  if (event.kind === "file") state.bytes += event.bytes;
  state.events.unshift(event);
  if (state.events.length > 200) state.events.pop();
  render();
}

function init() {
  $("#brand-mark").innerHTML = ICONS.logo;
  document.querySelectorAll("[data-icon]").forEach((el) => (el.innerHTML = ICONS[el.dataset.icon]));

  document.addEventListener("click", (event) => {
    const target = event.target.closest("[data-action], [data-view]");
    if (!target) return;
    if (target.dataset.view) return setView(target.dataset.view);
    actions[target.dataset.action]?.();
  });
  document.addEventListener("change", (event) => {
    if (event.target.id === "port") setPort(event.target.value);
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && event.target.id === "port") event.target.blur();
  });

  listen("share://request", (event) => onEvent(event.payload));

  api("server_info").then(async (info) => {
    state.info = info;
    if (info.running) {
      state.directory = info.directory;
      state.qr = info.lan ? await api("qr_svg", { text: info.url }) : "";
    }
    render();
  });
  render();
}

/* ---------- Demo backend (browser preview only) ---------- */

let demoHandler = () => {};
function demoListen(_name, handler) {
  demoHandler = handler;
  return Promise.resolve();
}

async function demoInvoke(command, args = {}) {
  const base = { running: false, directory: null, port: null, lan: true, url: null, local_ip: "192.168.1.42" };
  switch (command) {
    case "server_info":
      return base;
    case "pick_folder":
      return "/Users/ramon/Documents/Proyectos/Diseño";
    case "start_server": {
      const url = `http://${args.lan ? "192.168.1.42" : "127.0.0.1"}:${args.port}/`;
      setTimeout(demoTraffic, 600);
      return { ...base, running: true, directory: args.directory, port: args.port, lan: args.lan, url };
    }
    case "check_reachable":
      return true;
    case "stop_server":
      return base;
    case "qr_svg":
      return demoQr();
    default:
      return null;
  }
}

function demoTraffic() {
  const samples = [
    ["192.168.1.23", "/", "directory", 200, 0],
    ["192.168.1.23", "/Presentación final.pdf", "file", 200, 8_420_000],
    ["192.168.1.57", "/", "directory", 200, 0],
    ["192.168.1.57", "/fotos/vacaciones-2026.zip", "file", 200, 184_000_000],
    ["192.168.1.23", "/notas.txt", "file", 404, 0],
  ];
  samples.forEach(([client, path, kind, status, bytes], index) =>
    setTimeout(
      () => demoHandler({ payload: { timestamp_ms: Date.now(), client, path, kind: status >= 400 ? "error" : kind, status, bytes } }),
      index * 450,
    ),
  );
}

function demoQr() {
  const n = 29;
  let cells = "";
  let seed = 7;
  const finder = (x, y) => [[0, 0], [n - 7, 0], [0, n - 7]].some(([fx, fy]) => x >= fx && x < fx + 7 && y >= fy && y < fy + 7);
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      seed = (seed * 9301 + 49297) % 233280;
      const on = finder(x, y)
        ? [[0, 0], [n - 7, 0], [0, n - 7]].some(([fx, fy]) => {
            const dx = x - fx, dy = y - fy;
            return dx >= 0 && dx < 7 && dy >= 0 && dy < 7 && (dx === 0 || dx === 6 || dy === 0 || dy === 6 || (dx > 1 && dx < 5 && dy > 1 && dy < 5));
          })
        : seed / 233280 > 0.5;
      if (on) cells += `<rect x="${x}" y="${y}" width="1" height="1"/>`;
    }
  }
  return `<svg viewBox="0 0 ${n} ${n}" shape-rendering="crispEdges" fill="#111827">${cells}</svg>`;
}

init();

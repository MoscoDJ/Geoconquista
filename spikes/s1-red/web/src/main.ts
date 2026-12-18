// Spike S1: las tres pantallas en un solo cliente, elegidas por la ruta.
//   /tablero  → QR, última tirada y tabla de dispositivos con sus métricas
//   /consola  → los dados caen aquí (la tablet)
//   /jugador  → deslizar el dedo hacia arriba para lanzar (el móvil)

import "./style.css";
import { Connection, loadMetrics, newCommandId, type Status } from "./net";
import type { Role } from "./generated/Role";
import type { Roll } from "./generated/Roll";
import type { ServerMsg } from "./generated/ServerMsg";
import type { ClientInfo } from "./generated/ClientInfo";

const app = document.getElementById("app")!;
const path = location.pathname.replace(/^\/+|\/+$/g, "");
const role: Role = path === "consola" || path === "jugador" ? path : "tablero";
document.body.dataset.role = role;

// --- Elementos comunes -------------------------------------------------------

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text !== undefined) node.textContent = text;
  return node;
}

const statusPill = el("div", "estado conectando", "conectando");
function showStatus(s: Status): void {
  statusPill.className = `estado ${s}`;
  statusPill.textContent = s;
}

/** Un dado con sus puntos, dibujado con una cuadrícula de 3×3. */
function dieFace(value: number): HTMLElement {
  const pips: Record<number, number[]> = { 1: [4], 2: [0, 8], 3: [0, 4, 8], 4: [0, 2, 6, 8], 5: [0, 2, 4, 6, 8], 6: [0, 2, 3, 5, 6, 8] };
  const die = el("div", "dado");
  for (let i = 0; i < 9; i++) die.append(el("span", pips[value]?.includes(i) ? "punto" : "vacio"));
  return die;
}

function setDice(box: HTMLElement, d1: number, d2: number): void {
  box.replaceChildren(dieFace(d1), dieFace(d2));
}

/** Animación: caras al azar que se van frenando y terminan en el valor que decidió el host. */
function tumble(box: HTMLElement, roll: Roll, done?: () => void): void {
  box.classList.add("rodando");
  let step = 0;
  const steps = 12;
  const tick = () => {
    if (step < steps) {
      setDice(box, 1 + Math.floor(Math.random() * 6), 1 + Math.floor(Math.random() * 6));
      step++;
      window.setTimeout(tick, 40 + step * 12);
    } else {
      setDice(box, roll.d1, roll.d2);
      box.classList.remove("rodando");
      done?.();
    }
  };
  tick();
}

// --- Pantallas ---------------------------------------------------------------

let onServer: (msg: ServerMsg) => void = () => {};
const conn = new Connection(role, (m) => onServer(m), showStatus);

if (role === "jugador") {
  const area = el("main", "zona-lanzar");
  const hint = el("p", "pista", "Desliza hacia arriba para lanzar los dados");
  const arrow = el("div", "flecha", "↑");
  const dice = el("div", "dados pequenos");
  const info = el("p", "info", "");
  area.append(statusPill, arrow, hint, dice, info);
  app.append(area);

  // Gesto de deslizar: se mide el desplazamiento vertical entre tocar y soltar.
  let startY = 0;
  let startT = 0;
  area.addEventListener("pointerdown", (e) => {
    startY = e.clientY;
    startT = performance.now();
  });
  area.addEventListener("pointerup", (e) => {
    const dy = startY - e.clientY;
    const dt = performance.now() - startT;
    if (dy > 60 && dt < 800) {
      conn.command({ tipo: "roll", command_id: newCommandId() });
      navigator.vibrate?.(25);
      info.textContent = "Lanzando…";
      area.classList.add("lanzado");
      window.setTimeout(() => area.classList.remove("lanzado"), 300);
    }
  });

  onServer = (m) => {
    if (m.tipo === "rolled") {
      setDice(dice, m.roll.d1, m.roll.d2);
      info.textContent = `Tirada de ${m.roll.by}: ${m.roll.d1} + ${m.roll.d2} = ${m.roll.d1 + m.roll.d2}${m.duplicate ? " (reintento)" : ""}`;
    } else if (m.tipo === "welcome" && m.last_roll) {
      setDice(dice, m.last_roll.d1, m.last_roll.d2);
    } else if (m.tipo === "error") {
      info.textContent = m.message;
    }
  };
} else if (role === "consola") {
  const main = el("main", "mesa");
  const title = el("h1", "titulo", "Consola de mesa");
  const dice = el("div", "dados grandes");
  const who = el("p", "info", "Esperando una tirada…");
  const fs = el("button", "boton", "Pantalla completa");
  fs.addEventListener("click", () => document.documentElement.requestFullscreen?.().catch(() => {}));
  main.append(statusPill, title, dice, who, fs);
  app.append(main);
  setDice(dice, 1, 1);

  onServer = (m) => {
    if (m.tipo === "rolled" && !m.duplicate) {
      who.textContent = "…";
      tumble(dice, m.roll, () => (who.textContent = `${m.roll.by} sacó ${m.roll.d1 + m.roll.d2}`));
    } else if (m.tipo === "welcome" && m.last_roll) {
      setDice(dice, m.last_roll.d1, m.last_roll.d2);
      who.textContent = `Última tirada: ${m.last_roll.by}`;
    }
  };
} else {
  const main = el("main", "tablero");
  const left = el("section", "columna");
  const qr = el("img", "qr");
  qr.src = "/qr.svg";
  qr.alt = "QR para unirse";
  const url = el("p", "url", "");
  const dice = el("div", "dados");
  const last = el("p", "info", "Sin tiradas todavía");
  const wake = el("p", "nota", "");
  left.append(statusPill, el("h1", "titulo", "Escanea para unirte"), qr, url, dice, last, wake);

  const right = el("section", "columna ancha");
  const table = el("table", "dispositivos");
  right.append(el("h2", "", "Dispositivos"), table);
  main.append(left, right);
  app.append(main);
  setDice(dice, 1, 1);

  // La pantalla del tablero no debe apagarse. Wake Lock solo funciona en contexto seguro (127.0.0.1 en el host).
  const nav = navigator as Navigator & { wakeLock?: { request(type: "screen"): Promise<unknown> } };
  if (window.isSecureContext && nav.wakeLock) {
    nav.wakeLock.request("screen").then(
      () => (wake.textContent = "Pantalla siempre encendida: activada"),
      () => (wake.textContent = "Pantalla siempre encendida: rechazada"),
    );
  } else {
    wake.textContent = "Pantalla siempre encendida: no disponible aquí (requiere abrir el tablero en el host)";
  }

  const renderClients = (clients: ClientInfo[]) => {
    const head = "<tr><th>Pantalla</th><th>Dispositivo</th><th>Estado</th><th>Conexiones</th><th>Carga</th><th>Transferido</th><th>Latencia</th></tr>";
    const rows = clients.map((c) => {
      const device = c.user_agent.match(/\(([^)]*)\)/)?.[1] ?? c.user_agent;
      const kb = c.transfer_bytes != null ? `${(c.transfer_bytes / 1024).toFixed(1)} KB` : "—";
      const load = c.load_ms != null ? `${Math.round(c.load_ms)} ms` : "—";
      const rtt = c.rtt_ms != null ? `${c.rtt_ms.toFixed(0)} ms` : "—";
      const state = c.connected ? "conectado" : "desconectado";
      return `<tr class="${state}"><td>${c.role}</td><td>${escapeHtml(device.slice(0, 48))}</td><td>${state}</td><td>${c.connections}</td><td>${load}</td><td>${kb}</td><td>${rtt}</td></tr>`;
    });
    table.innerHTML = head + rows.join("");
  };

  onServer = (m) => {
    if (m.tipo === "welcome") {
      url.textContent = m.player_url;
      if (m.last_roll) {
        setDice(dice, m.last_roll.d1, m.last_roll.d2);
        last.textContent = `${m.last_roll.by}: ${m.last_roll.d1} + ${m.last_roll.d2}`;
      }
    } else if (m.tipo === "rolled" && !m.duplicate) {
      tumble(dice, m.roll, () => (last.textContent = `${m.roll.by}: ${m.roll.d1} + ${m.roll.d2}`));
    } else if (m.tipo === "presence") {
      renderClients(m.clients);
    }
  };
}

function escapeHtml(s: string): string {
  return s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
}

// --- Arranque y métricas -----------------------------------------------------

conn.start();
window.addEventListener("load", () => {
  // Esperar a que termine el evento load para que loadEventEnd tenga valor.
  window.setTimeout(() => conn.send({ tipo: "metrics", ...loadMetrics(), rtt_ms: null }), 500);
});
// Cada 10 s se informa la latencia medida con el latido.
window.setInterval(() => {
  if (conn.rttMs != null) conn.send({ tipo: "metrics", load_ms: 0, transfer_bytes: 0, rtt_ms: Math.round(conn.rttMs * 10) / 10 });
}, 10_000);

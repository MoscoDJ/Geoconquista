// Conexión con el host: WebSocket con reconexión automática, latido para medir
// la latencia y reintento de comandos con el mismo ID (idempotencia).

import type { ClientMsg } from "./generated/ClientMsg";
import type { ServerMsg } from "./generated/ServerMsg";
import type { Role } from "./generated/Role";

export type Status = "conectando" | "sincronizada" | "desconectada";

// `crypto.randomUUID` solo existe en contextos seguros (HTTPS). Por HTTP en la
// red local usamos `crypto.getRandomValues`, que sí está disponible.
function randomId(): string {
  const bytes = new Uint8Array(12);
  crypto.getRandomValues(bytes);
  return Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
}

export function newCommandId(): string {
  return randomId();
}

// El ID del dispositivo se guarda para que al reconectar el host lo reconozca.
export function clientId(role: Role): string {
  const key = `gc-s1-client-${role}`;
  try {
    let id = localStorage.getItem(key);
    if (!id) {
      id = randomId();
      localStorage.setItem(key, id);
    }
    return id;
  } catch {
    return randomId(); // sin almacenamiento (modo privado): un ID por sesión
  }
}

type RollCommand = Extract<ClientMsg, { tipo: "roll" }>;

export class Connection {
  private ws: WebSocket | null = null;
  private retry = 0;
  private reconnectTimer: number | undefined;
  private pingTimer: number | undefined;
  private lastPong = 0;
  /** Comandos enviados y aún sin confirmar: se reenvían al reconectar. */
  private pending = new Map<string, RollCommand>();
  rttMs: number | null = null;

  constructor(
    private readonly role: Role,
    private readonly onMessage: (msg: ServerMsg) => void,
    private readonly onStatus: (status: Status) => void,
  ) {}

  start(): void {
    this.connect();
    // Al volver de la pantalla bloqueada o de otra app, reconectar en seguida.
    document.addEventListener("visibilitychange", () => {
      if (document.visibilityState === "visible") this.reconnectNow();
    });
    window.addEventListener("online", () => this.reconnectNow());
  }

  private reconnectNow(): void {
    if (this.ws && this.ws.readyState <= WebSocket.OPEN) return; // ya conectando o conectado
    this.retry = 0;
    this.connect();
  }

  private connect(): void {
    window.clearTimeout(this.reconnectTimer);
    if (this.ws && this.ws.readyState <= WebSocket.OPEN) return;
    this.onStatus("conectando");
    const scheme = location.protocol === "https:" ? "wss" : "ws";
    const ws = new WebSocket(`${scheme}://${location.host}/ws`);
    this.ws = ws;

    ws.onopen = () => {
      this.retry = 0;
      this.lastPong = performance.now();
      this.send({ tipo: "hello", client_id: clientId(this.role), role: this.role, user_agent: navigator.userAgent });
      for (const cmd of this.pending.values()) this.send(cmd); // reintento con el mismo ID
      this.startPing();
    };
    ws.onmessage = (event) => {
      const msg = JSON.parse(String(event.data)) as ServerMsg;
      switch (msg.tipo) {
        case "welcome":
          this.onStatus("sincronizada");
          break;
        case "rolled":
          this.pending.delete(msg.roll.command_id);
          break;
        case "pong":
          this.lastPong = performance.now();
          this.rttMs = performance.now() - msg.t;
          return; // el latido no interesa a la pantalla
        default:
          break;
      }
      this.onMessage(msg);
    };
    ws.onclose = () => {
      if (this.ws !== ws) return;
      this.stopPing();
      this.onStatus("desconectada");
      const delay = Math.min(5000, 300 * 2 ** this.retry++);
      this.reconnectTimer = window.setTimeout(() => this.connect(), delay);
    };
    ws.onerror = () => ws.close();
  }

  private startPing(): void {
    this.stopPing();
    this.pingTimer = window.setInterval(() => {
      // Sin respuesta en 10 s: la conexión está muerta aunque el navegador no lo sepa.
      if (performance.now() - this.lastPong > 10_000) {
        this.ws?.close();
        return;
      }
      this.send({ tipo: "ping", t: performance.now() });
    }, 3000);
  }

  private stopPing(): void {
    window.clearInterval(this.pingTimer);
  }

  send(msg: ClientMsg): void {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) this.ws.send(JSON.stringify(msg));
  }

  /** Envía un comando y lo guarda hasta que el host lo confirme. */
  command(cmd: RollCommand): void {
    this.pending.set(cmd.command_id, cmd);
    this.send(cmd);
  }

  get pendingCount(): number {
    return this.pending.size;
  }
}

/** Tiempo de carga y bytes transferidos, medidos por el navegador. */
export function loadMetrics(): { load_ms: number; transfer_bytes: number } {
  const nav = performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined;
  const resources = performance.getEntriesByType("resource") as PerformanceResourceTiming[];
  const bytes = (nav?.transferSize ?? 0) + resources.reduce((sum, r) => sum + (r.transferSize || 0), 0);
  const load = nav && nav.loadEventEnd > 0 ? nav.loadEventEnd - nav.startTime : performance.now();
  return { load_ms: Math.round(load), transfer_bytes: bytes };
}

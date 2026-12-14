import { getToken } from './client';
import { wsUrl } from './server';
import type { WsMessage } from './wire';

const BACKOFF_MS = [1000, 2000, 5000, 10000];
const PING_MS = 30000;

export type WsHandlers = {
  onMessage: (msg: WsMessage) => void;
  onStatus: (status: 'online' | 'reconnecting' | 'offline') => void;
  onReconnected: () => void;
};

/** Conexão WS única com backoff. Retorna função para encerrar. */
export function connectWs(handlers: WsHandlers): () => void {
  let socket: WebSocket | null = null;
  let attempt = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let ping: ReturnType<typeof setInterval> | undefined;
  let closed = false;
  let hasConnectedBefore = false;

  const open = () => {
    const token = getToken();
    if (!token || closed) return;
    socket = new WebSocket(wsUrl(token));

    socket.onopen = () => {
      attempt = 0;
      handlers.onStatus('online');
      if (hasConnectedBefore) handlers.onReconnected();
      hasConnectedBefore = true;
      ping = setInterval(() => socket?.send(JSON.stringify({ type: 'ping' })), PING_MS);
    };

    socket.onmessage = (ev: MessageEvent<string>) => {
      const msg = JSON.parse(ev.data) as WsMessage;
      if (msg.type === 'resync') handlers.onReconnected();
      else handlers.onMessage(msg);
    };

    socket.onclose = () => {
      clearInterval(ping);
      ping = undefined;
      if (closed) return;
      handlers.onStatus(attempt === 0 ? 'reconnecting' : 'offline');
      const delay = BACKOFF_MS[Math.min(attempt, BACKOFF_MS.length - 1)];
      attempt += 1;
      timer = setTimeout(open, delay);
    };
  };

  open();

  return () => {
    closed = true;
    clearTimeout(timer);
    clearInterval(ping);
    socket?.close();
  };
}

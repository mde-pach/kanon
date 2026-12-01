/**
 * Block network: every connection is blocked except to local hosts, and unit scenarios open
 * no connection at all. Like pytest-socket, it guards the socket's `connect`.
 * @packageDocumentation
 */
import net from 'node:net';

/** A test tried to open a connection that Kanon blocks. */
export class ConnectionBlockedError extends Error {
  override name = 'ConnectionBlockedError';
}

interface State {
  localHosts: string[];
  level: 'unit' | 'integration' | null;
}

const state: State = { localHosts: ['localhost', '127.0.0.1', '::1'], level: null };
let installed = false;

/**
 * Starts guarding connections.
 * @param localHosts - The hosts that count as local.
 */
export function install(localHosts: string[]): void {
  state.localHosts = localHosts;
  if (installed) return;
  installed = true;
  const connect = net.Socket.prototype.connect;
  net.Socket.prototype.connect = function guarded(this: net.Socket, ...args: unknown[]) {
    // net.connect() passes its already normalised arguments as one array.
    const [first, second] = Array.isArray(args[0]) ? (args[0] as unknown[]) : args;
    const options = (typeof first === 'object' && first !== null ? first : {}) as { host?: string; port?: number; path?: string };
    const isPath = typeof first === 'string' || (typeof first === 'object' && first !== null && 'path' in options && options.path);
    if (!isPath) {
      const host = typeof first === 'number' ? (typeof second === 'string' ? second : 'localhost') : (options.host ?? 'localhost');
      const port = typeof first === 'number' ? first : options.port;
      const allowed = state.level !== 'unit' && state.localHosts.includes(host);
      if (!allowed) {
        const rule = state.level === 'unit' ? 'unit scenarios open no connection' : `allowed: ${state.localHosts.join(', ')}`;
        throw new ConnectionBlockedError(`A test tried to connect to ${host}:${port} (${rule}).`);
      }
    }
    return (connect as (...a: unknown[]) => net.Socket).apply(this, args);
  } as typeof connect;
}

/**
 * Sets the level of the scenario about to run.
 * @param level - Its level, or `null` for a test that is not a scenario.
 */
export function setLevel(level: State['level']): void {
  state.level = level;
}

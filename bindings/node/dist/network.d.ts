/** A test tried to open a connection that Kanon blocks. */
export declare class ConnectionBlockedError extends Error {
    name: string;
}
interface State {
    localHosts: string[];
    level: 'unit' | 'integration' | null;
}
/**
 * Starts guarding connections.
 * @param localHosts - The hosts that count as local.
 */
export declare function install(localHosts: string[]): void;
/**
 * Sets the level of the scenario about to run.
 * @param level - Its level, or `null` for a test that is not a scenario.
 */
export declare function setLevel(level: State['level']): void;
export {};

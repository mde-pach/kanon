/** Where a file inside a tests folder sits. */
export interface TestPlace {
    owner: string;
    level: 'unit' | 'integration' | null;
}
/** A project with a `kanon.toml`. */
export interface Project {
    root: string;
    source: string;
    tests: string;
    localHosts: string[];
    files: Map<string, TestPlace | null>;
}
/**
 * Reads the project that contains `cwd`.
 * @param cwd - A folder inside the project.
 * @returns The project, or `null` when no `kanon.toml` is found.
 */
export declare function load(cwd: string): Project | null;
/**
 * A path relative to the project root, with `/` separators.
 * @param project - The project.
 * @param path - An absolute path.
 * @returns The relative path, or `null` outside the project.
 */
export declare function relativePath(project: Project, path: string): string | null;
/**
 * The folder a file belongs to as a unit.
 * @param project - The project.
 * @param path - A path relative to the root.
 * @returns The owner folder for a file in a tests folder, or the file's own folder.
 */
export declare function folderOf(project: Project, path: string): string;

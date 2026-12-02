import type { Project } from './project.js';
/** A diagnostic in the form the core reads. */
export interface Diagnostic {
    path: string;
    line: number | null;
    rule: string;
    message: string;
}
/**
 * Checks the doc comments of every TypeScript and JavaScript file in the project.
 * @param project - The project.
 * @returns The diagnostics.
 */
export declare function check(project: Project): Promise<Diagnostic[]>;

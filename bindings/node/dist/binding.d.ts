/**
 * The native binding, typed.
 * @packageDocumentation
 */
export interface Outcome {
    code: number;
    stdout: string;
    stderr: string;
}
export interface Binding {
    featureFiles(cwd: string): {
        root: string;
        files: string[];
    } | null;
    run(argv: string[], cwd: string, messages: string, extra?: string): Outcome;
    project(cwd: string): string | null;
    writePages(cwd: string, report: string): string;
}
export declare const binding: Binding;

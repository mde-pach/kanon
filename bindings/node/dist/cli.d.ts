#!/usr/bin/env node
/**
 * Runs `kanon` with the given arguments.
 * @param argv - The arguments, without the program name.
 * @param cwd - The folder to run in.
 * @returns The exit code, standard output and standard error.
 */
export declare function main(argv: string[], cwd?: string): Promise<import("./binding.js").Outcome>;

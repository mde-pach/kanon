import { type Project } from './project.js';
/** Starts recording one scenario: the counts so far are discarded. */
export declare function start(): Promise<void>;
/**
 * Stops recording one scenario and lists the other folders' files it ran.
 * @param project - The project.
 * @param owner - The scenario's folder.
 * @returns Files from other folders, relative to the root, sorted.
 */
export declare function stop(project: Project, owner: string): Promise<string[]>;
/**
 * Words the failure.
 * @param files - The other folders' files the scenario ran.
 * @returns The message.
 */
export declare function message(files: string[]): string;

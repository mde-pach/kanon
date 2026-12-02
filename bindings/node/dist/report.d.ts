import type { Pickle } from '@cucumber/messages';
import { type Match } from './port.js';
import { type Project } from './project.js';
/** What one worker recorded. */
export interface Fragment {
    stepDefinitions: Record<string, unknown>;
    steps: Record<string, unknown>;
    envelopes: unknown[];
}
/**
 * Records one scenario's steps and their outcomes.
 * @param project - The project.
 * @param pickle - The pickle that ran.
 * @param matches - Its steps matched to definitions.
 * @param statuses - Each step's Cucumber status, in order.
 */
export declare function record(project: Project, pickle: Pickle, matches: Match[], statuses: string[]): void;
/**
 * Writes this worker's fragment to `folder`.
 * @param folder - Where fragments are gathered.
 * @param name - A name unique to this worker's file.
 */
export declare function flush(folder: string, name: string): void;
/**
 * Joins the fragments and writes the pages, when the run passed.
 * @param project - The project.
 * @param folder - Where fragments were gathered.
 * @param success - Whether every test passed.
 * @returns What happened, for the terminal.
 */
export declare function writePages(project: Project, folder: string, success: boolean): string;

import type { Pickle } from '@cucumber/messages';
import { type Match } from './port.js';
import type { Project } from './project.js';
/** The data a generated test module hands to the runtime. */
export interface FeatureData {
    root: string;
    uri: string;
    level: 'unit' | 'integration' | null;
    owner: string | null;
    stepFiles: string[];
    skip: string[];
    envelopes: unknown[];
}
/** How a runner package finds step definition files. */
export interface FeatureOptions {
    /** Step definition files, as globs from `root`, instead of the tests folder's. */
    steps?: string[];
    /** Tags of scenarios to skip. */
    skip?: string[];
}
/**
 * Parses a feature file and lists the step files its scenarios use: the code files in its
 * level subfolder, at any depth, and the ones directly in the tests folder.
 * @param file - The feature file's absolute path.
 * @param project - The project, or `null` outside one.
 * @param root - The runner's root folder.
 * @param options - See {@link FeatureOptions}.
 * @returns The data for the runtime.
 */
export declare function featureData(file: string, project: Project | null, root: string, options?: FeatureOptions): FeatureData;
/**
 * The test module generated for a feature file: it imports the step files, then hands the
 * feature to the runner package's runtime.
 * @param file - The feature file.
 * @param data - Its data.
 * @param runtime - The runtime module to import, such as `@kanon/vitest/runtime`.
 * @returns The module's code.
 */
export declare function featureModule(file: string, data: FeatureData, runtime: string): string;
/** A unit scenario ran code from another folder. */
export declare class UnitIsolationError extends Error {
    name: string;
}
/** One scenario, ready to register with a runner. */
export interface Scenario {
    pickle: Pickle;
    matches: Match[];
    /** The extended test the steps were defined for, if any. */
    owner: unknown;
    /** Fixtures the steps use. */
    fixtures: string[];
    skipped: boolean;
    run(context: Record<string, unknown>): Promise<void>;
}
/**
 * The parse errors, the feature name and the scenarios of a feature file.
 * @param data - The feature file's data.
 * @param project - The project, or `null` outside one.
 * @returns What the runner registers.
 */
export declare function scenarios(data: FeatureData, project: Project | null): {
    name: string;
    errors: string[];
    scenarios: Scenario[];
};

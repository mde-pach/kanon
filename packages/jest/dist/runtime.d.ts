import { type FeatureData } from '@kanon/core/scenario';
/**
 * Registers one Jest test per scenario (pickle) of a feature file.
 * @param data - The feature file, parsed, with where it sits and its step files.
 */
export declare function runFeature(data: FeatureData): void;

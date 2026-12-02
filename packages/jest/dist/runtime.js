/**
 * Turns the scenarios of one feature file into Jest tests.
 * @packageDocumentation
 */
import { createHash } from 'node:crypto';
import { afterAll, describe, test } from '@jest/globals';
import { load } from '@kanon/core/project';
import { flush } from '@kanon/core/report';
import { scenarios } from '@kanon/core/scenario';
/**
 * Registers one Jest test per scenario (pickle) of a feature file.
 * @param data - The feature file, parsed, with where it sits and its step files.
 */
export function runFeature(data) {
    const feature = scenarios(data, load(data.root));
    describe(feature.name, () => {
        for (const message of feature.errors) {
            test(`parse error in ${data.uri}`, () => {
                throw new Error(message);
            });
        }
        for (const scenario of feature.scenarios) {
            if (scenario.skipped)
                test.skip(scenario.pickle.name, () => { });
            // No parameter: Jest would read one as a `done` callback.
            else
                test(scenario.pickle.name, () => scenario.run({}));
        }
    });
    const folder = process.env.KANON_REPORT_DIR;
    if (folder)
        afterAll(() => flush(folder, createHash('sha1').update(data.uri).digest('hex').slice(0, 16)));
}

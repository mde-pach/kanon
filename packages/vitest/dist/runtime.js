/**
 * Turns the scenarios of one feature file into vitest tests, and passes each test's fixtures
 * to its steps.
 * @packageDocumentation
 */
import { createHash } from 'node:crypto';
import { load } from '@kanon/core/project';
import { flush } from '@kanon/core/report';
import { scenarios } from '@kanon/core/scenario';
import { afterAll, describe, test as baseTest } from 'vitest';
/**
 * Registers one vitest test per scenario (pickle) of a feature file.
 * @param data - The feature file, parsed, with where it sits and its step files.
 */
export function runFeature(data) {
    const feature = scenarios(data, load(data.root));
    describe(feature.name, () => {
        for (const message of feature.errors) {
            baseTest(`parse error in ${data.uri}`, () => {
                throw new Error(message);
            });
        }
        for (const scenario of feature.scenarios) {
            if (scenario.skipped) {
                baseTest.skip(scenario.pickle.name, () => { });
                continue;
            }
            const run = (context) => scenario.run(context);
            // vitest reads the fixtures a test uses from its first parameter's destructuring.
            run.toString = () => `async ({ ${scenario.fixtures.join(', ')} }) => {}`;
            (scenario.owner ?? baseTest)(scenario.pickle.name, run);
        }
    });
    const folder = process.env.KANON_REPORT_DIR;
    if (folder)
        afterAll(() => flush(folder, createHash('sha1').update(data.uri).digest('hex').slice(0, 16)));
}

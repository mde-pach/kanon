/**
 * Runs Gherkin scenarios as vitest tests, with `test.extend` fixtures passed to steps.
 *
 * ```ts
 * // vitest.config.ts
 * import { defineConfig } from 'vitest/config';
 * import { kanon } from '@kanon/vitest';
 * export default defineConfig({ plugins: [kanon()] });
 * ```
 * @packageDocumentation
 */
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createBdd } from '@kanon/core/port';
import { load } from '@kanon/core/project';
import { featureData, featureModule } from '@kanon/core/scenario';
import { KanonReporter } from './reporter.js';
export { createBdd };
export const { Given, When, Then } = createBdd(null);
/**
 * The vitest plugin: collects every `.feature` file in a tests folder's `unit/` or
 * `integration/` subfolder, with no registration file, and blocks network.
 * @param options - See {@link Options}.
 * @returns The plugin.
 */
export function kanon(options = {}) {
    let root = process.cwd();
    let project = null;
    let reporter = null;
    return {
        name: 'kanon',
        config(config) {
            root = resolve(config.root ?? process.cwd());
            project = load(root);
            const tests = project?.tests ?? '__tests__';
            const pages = options.pages ?? process.env.KANON_PAGES === '1';
            const reportFolder = join(tmpdir(), `kanon-${createHash('sha1').update(root).digest('hex').slice(0, 12)}`);
            reporter = pages && project ? new KanonReporter(project.root, reportFolder) : null;
            return {
                test: {
                    include: options.include ?? [`**/${tests}/unit/**/*.feature`, `**/${tests}/integration/**/*.feature`],
                    setupFiles: [fileURLToPath(new URL('./setup.js', import.meta.url))],
                    ...(reporter ? { env: { KANON_REPORT_DIR: reportFolder } } : {}),
                },
            };
        },
        // Added here rather than in `config`, so that `--reporter` on the command line keeps it.
        configureVitest({ vitest }) {
            if (reporter)
                vitest.config.reporters.push(reporter);
        },
        transform(_code, id) {
            const file = id.split('?')[0];
            if (!file.endsWith('.feature'))
                return null;
            const data = featureData(file, project, root, options);
            return { code: featureModule(file, data, '@kanon/vitest/runtime'), map: null };
        },
    };
}

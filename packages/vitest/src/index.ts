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
import { load, type Project } from '@kanon/core/project';
import { featureData, featureModule } from '@kanon/core/scenario';
import { KanonReporter } from './reporter.js';

export { createBdd };
export const { Given, When, Then } = createBdd(null);

export interface Options {
  /** Write the documentation pages after a run in which every scenario passed. Also set by `KANON_PAGES=1`. */
  pages?: boolean;
  /** Feature files to run, instead of every one in a tests folder's level subfolders. */
  include?: string[];
  /** Step definition files for `include`d features. */
  steps?: string[];
  /** Tags of scenarios to skip, such as `@python` for scenarios that only the Python package runs. */
  skip?: string[];
}

/**
 * The vitest plugin: collects every `.feature` file in a tests folder's `unit/` or
 * `integration/` subfolder, with no registration file, and blocks network.
 * @param options - See {@link Options}.
 * @returns The plugin.
 */
export function kanon(options: Options = {}) {
  let root = process.cwd();
  let project: Project | null = null;
  let reporter: KanonReporter | null = null;
  return {
    name: 'kanon',
    config(config: { root?: string }) {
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
    configureVitest({ vitest }: { vitest: { config: { reporters: unknown[] } } }) {
      if (reporter) vitest.config.reporters.push(reporter);
    },
    transform(_code: string, id: string) {
      const file = id.split('?')[0];
      if (!file.endsWith('.feature')) return null;
      const data = featureData(file, project, root, options);
      return { code: featureModule(file, data, '@kanon/vitest/runtime'), map: null };
    },
  };
}

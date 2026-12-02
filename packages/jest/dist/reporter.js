/**
 * A Jest reporter that writes the documentation pages after a run in which every test passed,
 * when `KANON_PAGES=1`.
 * @packageDocumentation
 */
import { createHash } from 'node:crypto';
import { rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { load } from '@kanon/core/project';
import { writePages } from '@kanon/core/report';
export default class KanonReporter {
    folder;
    constructor(globalConfig) {
        this.root = globalConfig.rootDir;
        this.folder = process.env.KANON_PAGES === '1' ? join(tmpdir(), `kanon-${createHash('sha1').update(this.root).digest('hex').slice(0, 12)}`) : null;
        if (this.folder) {
            rmSync(this.folder, { recursive: true, force: true });
            // Workers start after the reporters, so they inherit this.
            process.env.KANON_REPORT_DIR = this.folder;
        }
    }
    root;
    /**
     * Writes the pages when the run passed.
     * @param _contexts - Jest's test contexts.
     * @param results - The run's results.
     */
    onRunComplete(_contexts, results) {
        // `results.success` is set only after the reporters run, so the counts decide.
        const passed = results.numFailedTests === 0 && results.numFailedTestSuites === 0 && results.numRuntimeErrorTestSuites === 0;
        const project = load(this.root);
        if (this.folder && project)
            process.stdout.write(`${writePages(project, this.folder, passed)}\n`);
    }
}

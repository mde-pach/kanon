/**
 * Writes the documentation pages once the run is over, if every test passed.
 * @packageDocumentation
 */
import { rmSync } from 'node:fs';
import { load } from '@kanon/core/project';
import { writePages } from '@kanon/core/report';
/** A vitest reporter that writes the pages after a passing run. */
export class KanonReporter {
    root;
    folder;
    constructor(root, folder) {
        this.root = root;
        this.folder = folder;
    }
    /** Clears what an earlier run left. */
    onInit() {
        rmSync(this.folder, { recursive: true, force: true });
    }
    /**
     * Writes the pages when the run passed.
     * @param _modules - The test modules.
     * @param _errors - Errors outside tests.
     * @param reason - How the run ended.
     */
    onTestRunEnd(_modules, _errors, reason) {
        const project = load(this.root);
        if (project)
            process.stdout.write(`${writePages(project, this.folder, reason === 'passed')}\n`);
    }
}

/**
 * Writes the documentation pages once the run is over, if every test passed.
 * @packageDocumentation
 */
import { rmSync } from 'node:fs';
import { load } from '@kanon/core/project';
import { writePages } from '@kanon/core/report';

/** A vitest reporter that writes the pages after a passing run. */
export class KanonReporter {
  constructor(
    private readonly root: string,
    private readonly folder: string,
  ) {}

  /** Clears what an earlier run left. */
  onInit(): void {
    rmSync(this.folder, { recursive: true, force: true });
  }

  /**
   * Writes the pages when the run passed.
   * @param _modules - The test modules.
   * @param _errors - Errors outside tests.
   * @param reason - How the run ended.
   */
  onTestRunEnd(_modules: unknown, _errors: unknown, reason: string): void {
    const project = load(this.root);
    if (project) process.stdout.write(`${writePages(project, this.folder, reason === 'passed')}\n`);
  }
}

/**
 * The run as Cucumber Messages, for the pages. Each test worker writes what it ran to a
 * fragment file; the main process joins the fragments once the run is over.
 * @packageDocumentation
 */
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import type { Pickle } from '@cucumber/messages';
import { binding } from './binding.js';
import { parseEnvelopes } from './gherkin.js';
import { docComment, type Match } from './port.js';
import { relativePath, type Project } from './project.js';

/** What one worker recorded. */
export interface Fragment {
  stepDefinitions: Record<string, unknown>;
  steps: Record<string, unknown>;
  envelopes: unknown[];
}

const fragment: Fragment = { stepDefinitions: {}, steps: {}, envelopes: [] };

function timestamp() {
  const now = Date.now();
  return { seconds: Math.floor(now / 1000), nanos: (now % 1000) * 1_000_000 };
}

/**
 * Records one scenario's steps and their outcomes.
 * @param project - The project.
 * @param pickle - The pickle that ran.
 * @param matches - Its steps matched to definitions.
 * @param statuses - Each step's Cucumber status, in order.
 */
export function record(project: Project, pickle: Pickle, matches: Match[], statuses: string[]): void {
  const testSteps = matches.map((item) => {
    const step: Record<string, unknown> = { id: `test-step-${item.step.id}`, pickleStepId: item.step.id };
    const definition = item.definition;
    if (definition) {
      step.stepDefinitionIds = [definition.id];
      step.stepMatchArgumentsLists = [
        {
          stepMatchArguments: item.arguments.map((argument) => ({
            group: { start: argument.start, value: argument.value, children: [] },
            parameterTypeName: argument.parameterTypeName,
          })),
        },
      ];
      fragment.stepDefinitions[definition.id] = {
        id: definition.id,
        pattern: { source: definition.expression, type: 'CUCUMBER_EXPRESSION' },
        sourceReference: { uri: relativePath(project, definition.file), location: { line: definition.line } },
      };
      fragment.steps[definition.id] = {
        step_definition_id: definition.id,
        keyword: definition.keyword,
        fixtures: definition.fixtures,
        doc: docComment(definition.file, definition.line),
      };
    }
    return step;
  });
  const testCase = { id: `test-case-${pickle.id}`, pickleId: pickle.id, testSteps };
  const started = { attempt: 0, id: `started-${pickle.id}`, testCaseId: testCase.id, timestamp: timestamp() };
  fragment.envelopes.push({ testCase }, { testCaseStarted: started });
  testSteps.forEach((step, index) => {
    fragment.envelopes.push({
      testStepFinished: {
        testCaseStartedId: started.id,
        testStepId: step.id,
        testStepResult: { status: statuses[index] ?? 'SKIPPED', duration: { seconds: 0, nanos: 0 } },
        timestamp: timestamp(),
      },
    });
  });
}

/**
 * Writes this worker's fragment to `folder`.
 * @param folder - Where fragments are gathered.
 * @param name - A name unique to this worker's file.
 */
export function flush(folder: string, name: string): void {
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, `${name}.json`), JSON.stringify(fragment));
}

/**
 * Joins the fragments and writes the pages, when the run passed.
 * @param project - The project.
 * @param folder - Where fragments were gathered.
 * @param success - Whether every test passed.
 * @returns What happened, for the terminal.
 */
export function writePages(project: Project, folder: string, success: boolean): string {
  const uris = [...project.files.keys()].filter((path) => path.endsWith('.feature')).sort();
  const envelopes: unknown[] = parseEnvelopes(project.root, uris);
  const definitions: Record<string, unknown> = {};
  const steps: Record<string, unknown> = {};
  let names: string[] = [];
  try {
    names = readdirSync(folder).filter((name) => name.endsWith('.json'));
  } catch {
    names = [];
  }
  const runs: unknown[] = [];
  for (const name of names) {
    const part = JSON.parse(readFileSync(join(folder, name), 'utf8')) as Fragment;
    Object.assign(definitions, part.stepDefinitions);
    Object.assign(steps, part.steps);
    runs.push(...part.envelopes);
  }
  envelopes.push(...Object.values(definitions).map((stepDefinition) => ({ stepDefinition })), ...runs);
  envelopes.push({ testRunFinished: { success, timestamp: timestamp() } });
  const report = {
    messages: envelopes.map((envelope) => JSON.stringify(envelope)).join('\n'),
    steps: Object.values(steps),
    fixtures: [],
  };
  try {
    const output = binding.writePages(project.root, JSON.stringify(report));
    return `kanon: pages written to ${relativePath(project, output)}`;
  } catch (error) {
    return `kanon: ${(error as Error).message}`;
  }
}

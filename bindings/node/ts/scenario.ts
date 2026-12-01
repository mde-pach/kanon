/**
 * What every runner package shares: the data a generated test module hands over for one
 * feature file, and running one scenario's steps with block network, unit isolation and
 * the run report.
 * @packageDocumentation
 */
import { existsSync, globSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';
import type { Envelope, Pickle } from '@cucumber/messages';
import { parseFile } from './gherkin.js';
import * as isolation from './isolation.js';
import * as network from './network.js';
import { definitions, match, type Definition, type Match } from './port.js';
import type { Project } from './project.js';
import * as report from './report.js';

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

const CODE = /\.(ts|tsx|mts|cts|js|jsx|mjs|cjs)$/;

function filesUnder(folder: string, recursive: boolean): string[] {
  if (!existsSync(folder)) return [];
  return readdirSync(folder, { recursive, encoding: 'utf8' })
    .map((name) => join(folder, name))
    .filter((path) => CODE.test(path) && statSync(path).isFile());
}

function toPosix(path: string): string {
  return path.split(sep).join('/');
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
export function featureData(file: string, project: Project | null, root: string, options: FeatureOptions = {}): FeatureData {
  const base = project?.root ?? root;
  const uri = toPosix(relative(base, file));
  const place = project?.files.get(uri) ?? null;
  let stepFiles: string[] = [];
  if (options.steps) {
    stepFiles = options.steps.flatMap((pattern) => globSync(pattern, { cwd: root })).map((path) => resolve(root, path));
  } else if (project && place?.level) {
    const tests = join(project.root, place.owner, project.tests);
    stepFiles = [...filesUnder(join(tests, place.level), true), ...filesUnder(tests, false)];
  }
  return {
    root: base,
    uri,
    level: place?.level ?? null,
    owner: place?.owner ?? null,
    stepFiles: [...new Set(stepFiles)].sort(),
    skip: options.skip ?? [],
    envelopes: [...parseFile(base, uri)],
  };
}

/**
 * The test module generated for a feature file: it imports the step files, then hands the
 * feature to the runner package's runtime.
 * @param file - The feature file.
 * @param data - Its data.
 * @param runtime - The runtime module to import, such as `@kanon/vitest/runtime`.
 * @returns The module's code.
 */
export function featureModule(file: string, data: FeatureData, runtime: string): string {
  const imports = data.stepFiles
    .map((path) => {
      const specifier = toPosix(relative(dirname(file), path));
      return `import ${JSON.stringify(specifier.startsWith('.') ? specifier : `./${specifier}`)};`;
    })
    .join('\n');
  return `import { runFeature } from ${JSON.stringify(runtime)};\n${imports}\nrunFeature(${JSON.stringify(data)});\n`;
}

/** A unit scenario ran code from another folder. */
export class UnitIsolationError extends Error {
  override name = 'UnitIsolationError';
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
export function scenarios(data: FeatureData, project: Project | null) {
  const envelopes = data.envelopes as Envelope[];
  const errors = envelopes.flatMap((envelope) => (envelope.parseError ? [envelope.parseError.message] : []));
  const name = envelopes.find((envelope) => envelope.gherkinDocument)?.gherkinDocument?.feature?.name ?? data.uri;
  const visible: Definition[] = definitions.filter((definition) => data.stepFiles.includes(definition.file));
  const list: Scenario[] = envelopes
    .flatMap((envelope) => (envelope.pickle ? [envelope.pickle] : []))
    .map((pickle) => {
      const matches = match(pickle, visible);
      const owners = [...new Set(matches.map((item) => item.definition?.owner).filter((owner) => owner))];
      return {
        pickle,
        matches,
        owner: owners[0] ?? null,
        fixtures: [...new Set(matches.flatMap((item) => item.definition?.fixtures ?? []))],
        skipped: pickle.tags.some((tag) => data.skip.includes(tag.name)),
        run: async (context: Record<string, unknown>) => {
          if (owners.length > 1) throw new Error(`The steps of "${pickle.name}" come from different extended tests.`);
          await runSteps(data, project, pickle, matches, context);
        },
      };
    });
  return { name, errors, scenarios: list };
}

async function runSteps(data: FeatureData, project: Project | null, pickle: Pickle, matches: Match[], context: Record<string, unknown>) {
  const statuses: string[] = [];
  let failure: unknown = null;
  network.setLevel(data.level);
  const isolated = data.level === 'unit' && project !== null && data.owner !== null;
  if (isolated) await isolation.start();
  try {
    for (const item of matches) {
      if (failure !== null) {
        statuses.push('SKIPPED');
      } else if (item.error || !item.definition) {
        statuses.push(item.error?.startsWith('No step') ? 'UNDEFINED' : 'AMBIGUOUS');
        failure = new Error(item.error);
      } else {
        try {
          await item.definition.fn(context, ...item.values);
          statuses.push('PASSED');
        } catch (error) {
          statuses.push('FAILED');
          failure = error;
        }
      }
    }
  } finally {
    network.setLevel(null);
  }
  if (isolated && project && data.owner !== null) {
    const files = await isolation.stop(project, data.owner);
    if (files.length > 0 && failure === null) failure = new UnitIsolationError(isolation.message(files));
  }
  if (project && process.env.KANON_REPORT_DIR) report.record(project, pickle, matches, statuses);
  if (failure !== null) throw failure;
}

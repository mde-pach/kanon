/**
 * The Gherkin port shared by `@kanon/vitest` and `@kanon/jest`: step definitions written with
 * Cucumber Expressions, matching pickle steps to them, and running a scenario's steps with the
 * runner's fixtures. Parsing and matching come from Cucumber's official packages.
 * @packageDocumentation
 */
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { CucumberExpression, ParameterTypeRegistry } from '@cucumber/cucumber-expressions';
import type { Pickle, PickleStep } from '@cucumber/messages';

export type Keyword = 'Given' | 'When' | 'Then';

/** A step function: the runner's fixtures first, then the values the expression matched. */
export type StepFunction = (fixtures: any, ...values: any[]) => unknown;

/** A step definition as Kanon records it. */
export interface Definition {
  id: string;
  keyword: Keyword;
  expression: string;
  compiled: CucumberExpression;
  fn: StepFunction;
  /** The extended test (or other runner object) the step was defined for, if any. */
  owner: unknown;
  file: string;
  line: number;
  fixtures: string[];
}

const registry = new ParameterTypeRegistry();

/** Every step definition loaded in this process. */
export const definitions: Definition[] = [];

/** Splits on commas outside braces and brackets, as vitest does for fixture names. */
function splitByComma(text: string): string[] {
  const result: string[] = [];
  const stack: string[] = [];
  let start = 0;
  for (let index = 0; index < text.length; index++) {
    const char = text[index];
    if (char === '{' || char === '[') stack.push(char === '{' ? '}' : ']');
    else if (char === stack.at(-1)) stack.pop();
    else if (!stack.length && char === ',') {
      const token = text.slice(start, index).trim();
      if (token) result.push(token);
      start = index + 1;
    }
  }
  const last = text.slice(start).trim();
  if (last) result.push(last);
  return result;
}

/**
 * The fixtures a function destructures from its first parameter, the convention vitest uses.
 * @param fn - The function.
 * @returns The fixture names.
 */
export function fixtureNames(fn: Function): string[] {
  const source = fn.toString().replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, '');
  const match = source.match(/[^(]*\(([^)]*)/);
  const first = match ? splitByComma(match[1])[0] : undefined;
  if (!first || !(first.startsWith('{') && first.endsWith('}'))) return [];
  return splitByComma(first.slice(1, -1).replace(/\s/g, ''))
    .map((name) => name.replace(/:.*|=.*/g, ''))
    .filter((name) => name && !name.startsWith('...'));
}

/** Kanon's own built files and installed libraries, skipped when looking for a step's file. */
const OWN_FILES = /\/node_modules\/|\/bindings\/node\/dist\/|\/packages\/(?:vitest|jest)\/dist\//;

/** The file and line of the code that called `define`. */
function caller(): { file: string; line: number } {
  const lines = (new Error().stack ?? '').split('\n').slice(1);
  for (const line of lines) {
    const found = line.match(/\(?((?:file:\/\/)?\/[^()]*?):(\d+):\d+\)?\s*$/);
    if (!found || OWN_FILES.test(found[1])) continue;
    const file = found[1].startsWith('file://') ? fileURLToPath(found[1]) : found[1];
    return { file, line: Number(found[2]) };
  }
  return { file: '', line: 0 };
}

/**
 * Records a step definition.
 * @param keyword - Given, When or Then.
 * @param expression - A Cucumber Expression.
 * @param fn - The step function.
 * @param owner - The extended test it belongs to, if any.
 * @returns The definition.
 */
export function define(keyword: Keyword, expression: string, fn: StepFunction, owner: unknown = null): Definition {
  const { file, line } = caller();
  const definition: Definition = {
    id: `step-definition-${definitions.length}`,
    keyword,
    expression,
    compiled: new CucumberExpression(expression, registry),
    fn,
    owner,
    file,
    line,
    fixtures: fixtureNames(fn),
  };
  definitions.push(definition);
  return definition;
}

/** Step keywords bound to one runner object, as playwright-bdd's `createBdd(test)` does. */
export function createBdd(owner: unknown = null) {
  return {
    Given: (expression: string, fn: StepFunction) => void define('Given', expression, fn, owner),
    When: (expression: string, fn: StepFunction) => void define('When', expression, fn, owner),
    Then: (expression: string, fn: StepFunction) => void define('Then', expression, fn, owner),
  };
}

const TYPES: Record<string, Keyword | undefined> = { Context: 'Given', Action: 'When', Outcome: 'Then' };

/** A pickle step matched to its definition, or the reason it cannot run. */
export interface Match {
  step: PickleStep;
  definition?: Definition;
  values: unknown[];
  arguments: { start: number; value: string; parameterTypeName: string }[];
  error?: string;
}

/**
 * Matches each step of a pickle to exactly one definition among `visible`.
 * @param pickle - The pickle.
 * @param visible - The definitions the scenario may use.
 * @returns One match per step.
 */
export function match(pickle: Pickle, visible: Definition[]): Match[] {
  return pickle.steps.map((step) => {
    const keyword = TYPES[step.type ?? ''];
    const found = visible
      .filter((definition) => keyword === undefined || definition.keyword === keyword)
      .map((definition) => ({ definition, result: definition.compiled.match(step.text) }))
      .filter((candidate) => candidate.result !== null);
    if (found.length === 0) return { step, values: [], arguments: [], error: `No step definition matches "${step.text}".` };
    if (found.length > 1) {
      const places = found.map(({ definition }) => `${definition.file}:${definition.line}`).join(', ');
      return { step, values: [], arguments: [], error: `"${step.text}" matches ${found.length} step definitions: ${places}` };
    }
    const { definition, result } = found[0];
    const values: unknown[] = (result ?? []).map((argument) => argument.getValue(null));
    const argument = step.argument;
    if (argument?.docString) values.push(argument.docString.content);
    if (argument?.dataTable) values.push(argument.dataTable.rows.map((row) => row.cells.map((cell) => cell.value)));
    return {
      step,
      definition,
      values,
      arguments: (result ?? []).map((item) => ({
        start: item.group.start ?? 0,
        value: item.group.value ?? '',
        parameterTypeName: item.parameterType.name ?? '',
      })),
    };
  });
}

/**
 * The TSDoc comment written just above a step definition, without its markers.
 * @param file - The file.
 * @param line - The definition's first line.
 * @returns The comment text, or `null`.
 */
export function docComment(file: string, line: number): string | null {
  let lines: string[];
  try {
    lines = readFileSync(file, 'utf8').split('\n');
  } catch {
    return null;
  }
  let end = line - 2;
  while (end >= 0 && lines[end].trim() === '') end--;
  if (end < 0 || !lines[end].trim().endsWith('*/')) return null;
  let start = end;
  while (start >= 0 && !lines[start].includes('/**')) start--;
  if (start < 0) return null;
  return lines
    .slice(start, end + 1)
    .map((text) => text.replace(/^\s*\/\*\*\s?|\s*\*\/\s*$|^\s*\*\s?/g, ''))
    .join('\n')
    .trim() || null;
}

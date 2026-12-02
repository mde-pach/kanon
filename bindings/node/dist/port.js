/**
 * The Gherkin port shared by `@kanon/vitest` and `@kanon/jest`: step definitions written with
 * Cucumber Expressions, matching pickle steps to them, and running a scenario's steps with the
 * runner's fixtures. Parsing and matching come from Cucumber's official packages.
 * @packageDocumentation
 */
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { CucumberExpression, ParameterTypeRegistry } from '@cucumber/cucumber-expressions';
const registry = new ParameterTypeRegistry();
/** Every step definition loaded in this process. */
export const definitions = [];
/** Splits on commas outside braces and brackets, as vitest does for fixture names. */
function splitByComma(text) {
    const result = [];
    const stack = [];
    let start = 0;
    for (let index = 0; index < text.length; index++) {
        const char = text[index];
        if (char === '{' || char === '[')
            stack.push(char === '{' ? '}' : ']');
        else if (char === stack.at(-1))
            stack.pop();
        else if (!stack.length && char === ',') {
            const token = text.slice(start, index).trim();
            if (token)
                result.push(token);
            start = index + 1;
        }
    }
    const last = text.slice(start).trim();
    if (last)
        result.push(last);
    return result;
}
/**
 * The fixtures a function destructures from its first parameter, the convention vitest uses.
 * @param fn - The function.
 * @returns The fixture names.
 */
export function fixtureNames(fn) {
    const source = fn.toString().replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, '');
    const match = source.match(/[^(]*\(([^)]*)/);
    const first = match ? splitByComma(match[1])[0] : undefined;
    if (!first || !(first.startsWith('{') && first.endsWith('}')))
        return [];
    return splitByComma(first.slice(1, -1).replace(/\s/g, ''))
        .map((name) => name.replace(/:.*|=.*/g, ''))
        .filter((name) => name && !name.startsWith('...'));
}
/** Kanon's own built files and installed libraries, skipped when looking for a step's file. */
const OWN_FILES = /\/node_modules\/|\/bindings\/node\/dist\/|\/packages\/(?:vitest|jest)\/dist\//;
/** The file and line of the code that called `define`. */
function caller() {
    const lines = (new Error().stack ?? '').split('\n').slice(1);
    for (const line of lines) {
        const found = line.match(/\(?((?:file:\/\/)?\/[^()]*?):(\d+):\d+\)?\s*$/);
        if (!found || OWN_FILES.test(found[1]))
            continue;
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
export function define(keyword, expression, fn, owner = null) {
    const { file, line } = caller();
    const definition = {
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
export function createBdd(owner = null) {
    return {
        Given: (expression, fn) => void define('Given', expression, fn, owner),
        When: (expression, fn) => void define('When', expression, fn, owner),
        Then: (expression, fn) => void define('Then', expression, fn, owner),
    };
}
const TYPES = { Context: 'Given', Action: 'When', Outcome: 'Then' };
/**
 * Matches each step of a pickle to exactly one definition among `visible`.
 * @param pickle - The pickle.
 * @param visible - The definitions the scenario may use.
 * @returns One match per step.
 */
export function match(pickle, visible) {
    return pickle.steps.map((step) => {
        const keyword = TYPES[step.type ?? ''];
        const found = visible
            .filter((definition) => keyword === undefined || definition.keyword === keyword)
            .map((definition) => ({ definition, result: definition.compiled.match(step.text) }))
            .filter((candidate) => candidate.result !== null);
        if (found.length === 0)
            return { step, values: [], arguments: [], error: `No step definition matches "${step.text}".` };
        if (found.length > 1) {
            const places = found.map(({ definition }) => `${definition.file}:${definition.line}`).join(', ');
            return { step, values: [], arguments: [], error: `"${step.text}" matches ${found.length} step definitions: ${places}` };
        }
        const { definition, result } = found[0];
        const values = (result ?? []).map((argument) => argument.getValue(null));
        const argument = step.argument;
        if (argument?.docString)
            values.push(argument.docString.content);
        if (argument?.dataTable)
            values.push(argument.dataTable.rows.map((row) => row.cells.map((cell) => cell.value)));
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
export function docComment(file, line) {
    let lines;
    try {
        lines = readFileSync(file, 'utf8').split('\n');
    }
    catch {
        return null;
    }
    let end = line - 2;
    while (end >= 0 && lines[end].trim() === '')
        end--;
    if (end < 0 || !lines[end].trim().endsWith('*/'))
        return null;
    let start = end;
    while (start >= 0 && !lines[start].includes('/**'))
        start--;
    if (start < 0)
        return null;
    return lines
        .slice(start, end + 1)
        .map((text) => text.replace(/^\s*\/\*\*\s?|\s*\*\/\s*$|^\s*\*\s?/g, ''))
        .join('\n')
        .trim() || null;
}

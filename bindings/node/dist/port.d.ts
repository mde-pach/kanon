import { CucumberExpression } from '@cucumber/cucumber-expressions';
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
/** Every step definition loaded in this process. */
export declare const definitions: Definition[];
/**
 * The fixtures a function destructures from its first parameter, the convention vitest uses.
 * @param fn - The function.
 * @returns The fixture names.
 */
export declare function fixtureNames(fn: Function): string[];
/**
 * Records a step definition.
 * @param keyword - Given, When or Then.
 * @param expression - A Cucumber Expression.
 * @param fn - The step function.
 * @param owner - The extended test it belongs to, if any.
 * @returns The definition.
 */
export declare function define(keyword: Keyword, expression: string, fn: StepFunction, owner?: unknown): Definition;
/** Step keywords bound to one runner object, as playwright-bdd's `createBdd(test)` does. */
export declare function createBdd(owner?: unknown): {
    Given: (expression: string, fn: StepFunction) => undefined;
    When: (expression: string, fn: StepFunction) => undefined;
    Then: (expression: string, fn: StepFunction) => undefined;
};
/** A pickle step matched to its definition, or the reason it cannot run. */
export interface Match {
    step: PickleStep;
    definition?: Definition;
    values: unknown[];
    arguments: {
        start: number;
        value: string;
        parameterTypeName: string;
    }[];
    error?: string;
}
/**
 * Matches each step of a pickle to exactly one definition among `visible`.
 * @param pickle - The pickle.
 * @param visible - The definitions the scenario may use.
 * @returns One match per step.
 */
export declare function match(pickle: Pickle, visible: Definition[]): Match[];
/**
 * The TSDoc comment written just above a step definition, without its markers.
 * @param file - The file.
 * @param line - The definition's first line.
 * @returns The comment text, or `null`.
 */
export declare function docComment(file: string, line: number): string | null;

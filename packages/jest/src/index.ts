/**
 * Runs Gherkin scenarios as Jest tests. Jest has no `test.extend` fixtures, so steps receive
 * an empty object as their first argument.
 *
 * ```json
 * { "preset": "@kanon/jest" }
 * ```
 * @packageDocumentation
 */
import { createBdd } from '@kanon/core/port';

export { createBdd };
export const { Given, When, Then } = createBdd(null);

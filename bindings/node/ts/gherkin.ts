/**
 * Parsing `.feature` files with Cucumber's official parser into Cucumber Messages.
 * @packageDocumentation
 */
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { generateMessages } from '@cucumber/gherkin';
import { IdGenerator, SourceMediaType, type Envelope } from '@cucumber/messages';

/**
 * Parses feature files into Cucumber Messages.
 * @param root - The project root.
 * @param uris - The files to parse, relative to the root, with `/` separators.
 * @returns The envelopes: each file's source, GherkinDocument and Pickles, or its parse errors.
 */
export function parseEnvelopes(root: string, uris: string[]): Envelope[] {
  return uris.flatMap((uri) => parseFile(root, uri));
}

/**
 * Parses one feature file. Ids start with the file's path, so the same file gets the same
 * ids whichever process parses it.
 * @param root - The project root.
 * @param uri - The file, relative to the root.
 * @returns Its envelopes.
 */
export function parseFile(root: string, uri: string): readonly Envelope[] {
  const next = IdGenerator.incrementing();
  return generateMessages(readFileSync(join(root, uri), 'utf8'), uri, SourceMediaType.TEXT_X_CUCUMBER_GHERKIN_PLAIN, {
    includeSource: true,
    includeGherkinDocument: true,
    includePickles: true,
    newId: () => `${uri}#${next()}`,
  });
}

/**
 * Parses feature files into newline-delimited Cucumber Messages.
 * @param root - The project root.
 * @param uris - The files to parse, relative to the root.
 * @returns One JSON envelope per line.
 */
export function parse(root: string, uris: string[]): string {
  return parseEnvelopes(root, uris).map((envelope) => JSON.stringify(envelope)).join('\n') + '\n';
}

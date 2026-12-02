import { type Envelope } from '@cucumber/messages';
/**
 * Parses feature files into Cucumber Messages.
 * @param root - The project root.
 * @param uris - The files to parse, relative to the root, with `/` separators.
 * @returns The envelopes: each file's source, GherkinDocument and Pickles, or its parse errors.
 */
export declare function parseEnvelopes(root: string, uris: string[]): Envelope[];
/**
 * Parses one feature file. Ids start with the file's path, so the same file gets the same
 * ids whichever process parses it.
 * @param root - The project root.
 * @param uri - The file, relative to the root.
 * @returns Its envelopes.
 */
export declare function parseFile(root: string, uri: string): readonly Envelope[];
/**
 * Parses feature files into newline-delimited Cucumber Messages.
 * @param root - The project root.
 * @param uris - The files to parse, relative to the root.
 * @returns One JSON envelope per line.
 */
export declare function parse(root: string, uris: string[]): string;

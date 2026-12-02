/**
 * Doc comments, where present, match their signatures: checked by eslint-plugin-jsdoc's
 * `check-param-names`, which matches `@param` names to the parameters.
 * @packageDocumentation
 */
import { ESLint } from 'eslint';
import jsdoc from 'eslint-plugin-jsdoc';
import tseslint from 'typescript-eslint';
const CODE = /\.(ts|tsx|mts|cts|js|jsx|mjs|cjs)$/;
/**
 * Checks the doc comments of every TypeScript and JavaScript file in the project.
 * @param project - The project.
 * @returns The diagnostics.
 */
export async function check(project) {
    const files = [...project.files.keys()].filter((path) => CODE.test(path)).sort();
    if (files.length === 0)
        return [];
    const eslint = new ESLint({
        cwd: project.root,
        overrideConfigFile: true,
        overrideConfig: [
            {
                files: ['**/*.{ts,tsx,mts,cts,js,jsx,mjs,cjs}'],
                languageOptions: { parser: tseslint.parser },
                plugins: { jsdoc: jsdoc },
                rules: { 'jsdoc/check-param-names': 'error' },
            },
        ],
    });
    const results = await eslint.lintFiles(files);
    return results.flatMap((result) => result.messages
        .filter((message) => message.ruleId === 'jsdoc/check-param-names')
        .map((message) => ({
        path: files.find((file) => result.filePath.endsWith(file)) ?? result.filePath,
        line: message.line ?? null,
        rule: 'doc-comment',
        message: message.message,
    })));
}

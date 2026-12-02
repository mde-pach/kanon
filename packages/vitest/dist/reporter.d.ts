/** A vitest reporter that writes the pages after a passing run. */
export declare class KanonReporter {
    private readonly root;
    private readonly folder;
    constructor(root: string, folder: string);
    /** Clears what an earlier run left. */
    onInit(): void;
    /**
     * Writes the pages when the run passed.
     * @param _modules - The test modules.
     * @param _errors - Errors outside tests.
     * @param reason - How the run ended.
     */
    onTestRunEnd(_modules: unknown, _errors: unknown, reason: string): void;
}

/** The counts of a finished run that decide whether it passed. */
interface RunResults {
    numFailedTests: number;
    numFailedTestSuites: number;
    numRuntimeErrorTestSuites: number;
}
export default class KanonReporter {
    private readonly folder;
    constructor(globalConfig: {
        rootDir: string;
    });
    private readonly root;
    /**
     * Writes the pages when the run passed.
     * @param _contexts - Jest's test contexts.
     * @param results - The run's results.
     */
    onRunComplete(_contexts: unknown, results: RunResults): void;
}
export {};

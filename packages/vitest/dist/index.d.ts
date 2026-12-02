import { createBdd } from '@kanon/core/port';
export { createBdd };
export declare const Given: (expression: string, fn: import("@kanon/core/port").StepFunction) => undefined, When: (expression: string, fn: import("@kanon/core/port").StepFunction) => undefined, Then: (expression: string, fn: import("@kanon/core/port").StepFunction) => undefined;
export interface Options {
    /** Write the documentation pages after a run in which every scenario passed. Also set by `KANON_PAGES=1`. */
    pages?: boolean;
    /** Feature files to run, instead of every one in a tests folder's level subfolders. */
    include?: string[];
    /** Step definition files for `include`d features. */
    steps?: string[];
    /** Tags of scenarios to skip, such as `@python` for scenarios that only the Python package runs. */
    skip?: string[];
}
/**
 * The vitest plugin: collects every `.feature` file in a tests folder's `unit/` or
 * `integration/` subfolder, with no registration file, and blocks network.
 * @param options - See {@link Options}.
 * @returns The plugin.
 */
export declare function kanon(options?: Options): {
    name: string;
    config(config: {
        root?: string;
    }): {
        test: {
            env?: {
                KANON_REPORT_DIR: string;
            } | undefined;
            include: string[];
            setupFiles: string[];
        };
    };
    configureVitest({ vitest }: {
        vitest: {
            config: {
                reporters: unknown[];
            };
        };
    }): void;
    transform(_code: string, id: string): {
        code: string;
        map: null;
    } | null;
};

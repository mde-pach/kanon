declare function process(_source: string, path: string, options: {
    config: {
        rootDir: string;
    };
}): {
    code: string;
};
declare const _default: {
    process: typeof process;
    processAsync: (source: string, path: string, options: {
        config: {
            rootDir: string;
        };
    }) => Promise<{
        code: string;
    }>;
};
export default _default;

/**
 * The Jest transformer for `.feature` files: each becomes a test module that imports its step
 * files and registers its scenarios.
 * @packageDocumentation
 */
import { load } from '@kanon/core/project';
import { featureData, featureModule } from '@kanon/core/scenario';
function process(_source, path, options) {
    const root = options.config.rootDir;
    return { code: featureModule(path, featureData(path, load(root), root), '@kanon/jest/runtime') };
}
export default {
    process,
    processAsync: async (source, path, options) => process(source, path, options),
};

// The Jest preset: `{ "preset": "@kanon/jest" }`. Run Jest with NODE_OPTIONS=--experimental-vm-modules.
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);

export default {
  testMatch: ['**/__tests__/{unit,integration}/**/*.feature'],
  moduleFileExtensions: ['js', 'mjs', 'cjs', 'ts', 'tsx', 'json', 'feature'],
  extensionsToTreatAsEsm: ['.feature'],
  transform: { '\\.feature$': require.resolve('./dist/transform.js') },
  setupFiles: [require.resolve('./dist/setup.js')],
  reporters: ['default', require.resolve('./dist/reporter.js')],
};

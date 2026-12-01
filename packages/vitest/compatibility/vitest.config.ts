import { kanon } from '@kanon/vitest';
import { defineConfig } from 'vitest/config';

// Runs the shared features in compatibility/features against the TypeScript packages.
export default defineConfig({
  plugins: [
    kanon({
      include: ['../../compatibility/features/*.feature'],
      steps: ['compatibility/steps.ts'],
      skip: ['@python'],
    }),
  ],
  test: { testTimeout: 60_000, exclude: ['../../compatibility/features/*-python.feature'] },
});

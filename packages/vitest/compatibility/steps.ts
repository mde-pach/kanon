/**
 * Step definitions for the shared features in `compatibility/features`, for TypeScript.
 *
 * Sample projects are written inside this package, so that they resolve `@kanon/vitest`.
 * `kanon` runs in this process; the sample project's own tests run in a separate vitest process.
 * @packageDocumentation
 */
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { main } from '@kanon/core/cli';
import { createBdd } from '@kanon/vitest';
import { test } from 'vitest';

const here = dirname(fileURLToPath(import.meta.url));
const samples = join(here, '..', '.samples');
const modules = join(here, '..', '..', '..', 'node_modules');
// The runner the sample projects use: `KANON_RUNNER=jest` runs them with @kanon/jest.
const jest = process.env.KANON_RUNNER === 'jest';
const extension = jest ? 'mjs' : 'ts';

interface Sample {
  root: string;
  log: string;
  code: number;
  output: string;
  report: { numPassedTests: number; numFailedTests: number } | null;
  stepFiles: number;
  write(path: string, text: string): void;
}

const it = test.extend<{ sample: Sample }>({
  sample: async ({}, use) => {
    mkdirSync(samples, { recursive: true });
    const parent = mkdtempSync(join(samples, 'sample-'));
    const root = join(parent, 'project');
    mkdirSync(root);
    const sample: Sample = {
      root,
      log: join(parent, 'steps.log'),
      code: 0,
      output: '',
      report: null,
      stepFiles: 0,
      write(path, text) {
        mkdirSync(dirname(join(root, path)), { recursive: true });
        writeFileSync(join(root, path), text);
      },
    };
    await use(sample);
    rmSync(parent, { recursive: true, force: true });
  },
});

const { Given, When, Then } = createBdd(it);

Given('a project', ({ sample }) => {
  sample.write('kanon.toml', '');
});

Given('the file {string}:', ({ sample }, path: string, content: string) => {
  sample.write(path, `${content}\n`);
});

Given('an empty file {string}', ({ sample }, path: string) => {
  sample.write(path, '');
});

Given('the file {string} is removed', ({ sample }, path: string) => {
  rmSync(join(sample.root, path));
});

async function run(sample: Sample, command: string) {
  const [program, ...argv] = command.split(' ');
  if (program !== 'kanon') throw new Error(`not a kanon command: ${command}`);
  const outcome = await main(argv, sample.root);
  sample.code = outcome.code;
  sample.output = outcome.stdout + outcome.stderr;
}

Given('I ran {string}', ({ sample }, command: string) => run(sample, command));
When('I run {string}', ({ sample }, command: string) => run(sample, command));

function equal(actual: string, expected: string) {
  if (actual.replace(/\n+$/, '') !== expected.replace(/\n+$/, '')) {
    throw new Error(`Expected:\n${expected}\n\nActual:\n${actual}`);
  }
}

Then('the output is:', ({ sample }, expected: string) => equal(sample.output, expected));
Then('the output is empty', ({ sample }) => equal(sample.output, ''));
Then('it exits with code {int}', ({ sample }, code: number) => equal(String(sample.code), String(code)));
Then('the file {string} is:', ({ sample }, path: string, expected: string) =>
  equal(readFileSync(join(sample.root, path), 'utf8'), expected),
);

// Running the sample project's own tests.

function stepsFile(sample: Sample, folder: string): string {
  sample.stepFiles += 1;
  return `${folder}/steps_${sample.stepFiles}.${extension}`;
}

function from(sample: Sample, folder: string, target: string): string {
  const path = relative(join(sample.root, folder), join(sample.root, target)).split('\\').join('/');
  // Jest runs plain JavaScript modules, imported with their extension.
  const module = jest ? `${path}.mjs` : path;
  return module.startsWith('.') ? module : `./${module}`;
}

/** For Jest, generated code becomes plain JavaScript that imports @kanon/jest. */
function code(text: string): string {
  if (!jest) return text;
  return text
    .replace(/'@kanon\/vitest'/g, "'@kanon/jest'")
    .replace(/: (?:unknown\[\]|unknown|string|number)(?=[,)=\s])/g, '')
    .replace(/ as net\.AddressInfo/g, '')
    .replace(/process\.env\.KANON_STEP_LOG!/g, 'process.env.KANON_STEP_LOG');
}

const LOGGING = `import { appendFileSync } from 'node:fs';
import { Given, When, Then } from '@kanon/vitest';

const log = (keyword: string, expression: string, values: unknown[]) =>
  appendFileSync(process.env.KANON_STEP_LOG!, \`\${keyword} \${expression} \${JSON.stringify(values)}\\n\`);
`;

Given('step definitions in {string}:', ({ sample }, folder: string, table: string[][]) => {
  const lines = [LOGGING];
  for (const [keyword, expression] of table.slice(1)) {
    lines.push(
      `\n${keyword}(${JSON.stringify(expression)}, (_: unknown, ...values: unknown[]) => log(${JSON.stringify(keyword)}, ${JSON.stringify(expression)}, values));\n`,
    );
  }
  sample.write(stepsFile(sample, folder), code(lines.join('')));
});

Given(
  'a step definition {string} in {string} that connects to {string}',
  ({ sample }, expression: string, folder: string, host: string) => {
    sample.write(
      stepsFile(sample, folder),
      code(`import net from 'node:net';
import { When } from '@kanon/vitest';

When(${JSON.stringify(expression)}, () => new Promise((resolve, reject) => {
  const socket = net.connect({ host: ${JSON.stringify(host)}, port: 80 });
  socket.setTimeout(1000, () => { socket.destroy(); reject(new Error('timeout')); });
  socket.on('connect', () => { socket.end(); resolve(undefined); });
  socket.on('error', reject);
}));
`),
    );
  },
);

Given(
  'a step definition {string} in {string} that connects to a local server',
  ({ sample }, expression: string, folder: string) => {
    sample.write(
      stepsFile(sample, folder),
      code(`import net from 'node:net';
import { When } from '@kanon/vitest';

When(${JSON.stringify(expression)}, async () => {
  const server = net.createServer();
  await new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve(undefined)));
  const { port } = server.address() as net.AddressInfo;
  await new Promise((resolve, reject) => {
    const socket = net.connect({ host: '127.0.0.1', port }, () => { socket.end(); resolve(undefined); });
    socket.on('error', reject);
  });
  server.close();
});
`),
    );
  },
);

Given('code in {string} that calls code in {string}', ({ sample }, caller: string, callee: string) => {
  const returns = jest ? '' : ': number';
  sample.write(`${callee}/rates.${extension}`, `export function rate()${returns} {\n  return 2;\n}\n`);
  sample.write(
    `${caller}/cart.${extension}`,
    `import { rate } from ${JSON.stringify(from(sample, caller, `${callee}/rates`))};\n\nexport function price(count${returns})${returns} {\n  return count * rate();\n}\n`,
  );
});

Given(
  'a step definition {string} in {string} that calls the code in {string}',
  ({ sample }, expression: string, folder: string, target: string) => {
    sample.write(
      stepsFile(sample, folder),
      code(`import { When } from '@kanon/vitest';
import { price } from ${JSON.stringify(from(sample, folder, `${target}/cart`))};

When(${JSON.stringify(expression)}, () => {
  if (price(2) !== 4) throw new Error('wrong price');
});
`),
    );
  },
);

Given(
  'a step definition {string} in {string} that calls the code in {string} with {string} replaced',
  ({ sample }, expression: string, folder: string, target: string, replaced: string) => {
    const cart = JSON.stringify(from(sample, folder, `${target}/cart`));
    const rates = JSON.stringify(from(sample, folder, `${replaced}/rates`));
    sample.write(
      stepsFile(sample, folder),
      jest
        ? `import { jest } from '@jest/globals';
import { When } from '@kanon/jest';

jest.unstable_mockModule(${rates}, () => ({ rate: () => 3 }));
const { price } = await import(${cart});

When(${JSON.stringify(expression)}, () => {
  if (price(2) !== 6) throw new Error('wrong price');
});
`
        : `import { vi } from 'vitest';
import { When } from '@kanon/vitest';
import { price } from ${cart};

vi.mock(${rates}, () => ({ rate: () => 3 }));

When(${JSON.stringify(expression)}, () => {
  if (price(2) !== 6) throw new Error('wrong price');
});
`,
    );
  },
);

function testRun(sample: Sample, pages: boolean) {
  writeFileSync(sample.log, '');
  if (jest) sample.write('jest.config.mjs', "export default { preset: '@kanon/jest' };\n");
  else sample.write('vitest.config.mjs', "import { kanon } from '@kanon/vitest';\nexport default { plugins: [kanon()] };\n");
  const report = join(dirname(sample.root), 'report.json');
  const environment: Record<string, string | undefined> = { ...process.env, KANON_STEP_LOG: sample.log };
  for (const key of Object.keys(environment)) {
    if (key.startsWith('VITEST') || key === 'KANON_REPORT_DIR' || key === 'NODE_ENV' || key === 'TEST') delete environment[key];
  }
  if (pages) environment.KANON_PAGES = '1';
  else delete environment.KANON_PAGES;
  const command = jest
    ? [join(modules, 'jest', 'bin', 'jest.js'), '--json', `--outputFile=${report}`]
    : [join(modules, 'vitest', 'vitest.mjs'), 'run', '--reporter=default', '--reporter=json', `--outputFile.json=${report}`];
  if (jest) environment.NODE_OPTIONS = '--experimental-vm-modules';
  const completed = spawnSync(process.execPath, command, { cwd: sample.root, env: environment, encoding: 'utf8' });
  sample.code = completed.status ?? 1;
  sample.output = `${completed.stdout}${completed.stderr}`;
  sample.report = existsSync(report) ? JSON.parse(readFileSync(report, 'utf8')) : null;
}

When('the tests run', ({ sample }) => testRun(sample, false));
When('the tests run and pages are written', ({ sample }) => testRun(sample, true));

function counts(sample: Sample) {
  return { passed: sample.report?.numPassedTests ?? 0, failed: sample.report?.numFailedTests ?? 0 };
}

function check(condition: boolean, sample: Sample) {
  if (!condition) throw new Error(`Unexpected run:\n${sample.output}`);
}

Then('{int} scenario(s) pass(es)', ({ sample }, count: number) => {
  const { passed, failed } = counts(sample);
  check(passed === count && failed === 0, sample);
});

Then('{int} scenario(s) fail(s)', ({ sample }, count: number) => check(counts(sample).failed === count, sample));

Then('{int} scenario(s) fail(s) because an outgoing connection was blocked', ({ sample }, count: number) => {
  check(counts(sample).failed === count && sample.output.includes('ConnectionBlockedError'), sample);
});

Then('{int} scenario(s) fail(s) because it ran code from {string}', ({ sample }, count: number, folder: string) => {
  check(
    counts(sample).failed === count && sample.output.includes(`A unit scenario ran code from another folder: ${folder}/`),
    sample,
  );
});

Then('the steps ran:', ({ sample }, expected: string) => equal(readFileSync(sample.log, 'utf8'), expected));

function page(sample: Sample, path: string): string {
  return readFileSync(join(sample.root, 'docs/generated', path), 'utf8');
}

Then('the page {string} holds:', ({ sample }, path: string, expected: string) => {
  const text = page(sample, path);
  if (!text.includes(expected)) throw new Error(`Expected to find:\n${expected}\n\nin:\n${text}`);
});

Then('the page {string} is:', ({ sample }, path: string, expected: string) => equal(page(sample, path), expected));

Then('no pages are written', ({ sample }) => check(!existsSync(join(sample.root, 'docs/generated')), sample));

/**
 * Unit isolation: Kanon records which code each unit scenario runs with V8 precise coverage,
 * through Node's inspector, and fails a scenario that ran another folder's code. Code that
 * runs at import time is not attributed to any scenario.
 * @packageDocumentation
 */
import { Session } from 'node:inspector/promises';
import { fileURLToPath } from 'node:url';
import { folderOf, relativePath, type Project } from './project.js';

let session: Session | null = null;

interface ScriptCoverage {
  url: string;
  functions: { ranges: { count: number }[] }[];
}

/** Starts recording one scenario: the counts so far are discarded. */
export async function start(): Promise<void> {
  if (session === null) {
    session = new Session();
    session.connect();
    await session.post('Profiler.enable');
    await session.post('Profiler.startPreciseCoverage', { callCount: true, detailed: false });
  }
  await session.post('Profiler.takePreciseCoverage');
}

/**
 * Stops recording one scenario and lists the other folders' files it ran.
 * @param project - The project.
 * @param owner - The scenario's folder.
 * @returns Files from other folders, relative to the root, sorted.
 */
export async function stop(project: Project, owner: string): Promise<string[]> {
  if (session === null) return [];
  const { result } = (await session.post('Profiler.takePreciseCoverage')) as { result: ScriptCoverage[] };
  const found = new Set<string>();
  for (const script of result) {
    if (!script.functions.some((fn) => (fn.ranges[0]?.count ?? 0) > 0)) continue;
    let path: string;
    try {
      path = script.url.startsWith('file://') ? fileURLToPath(script.url) : script.url;
    } catch {
      continue;
    }
    const relative = relativePath(project, path.split('?')[0]);
    if (relative === null || !project.files.has(relative)) continue;
    if (project.files.get(relative) !== null) continue; // steps and fixtures, from any tests folder
    if (folderOf(project, relative) !== owner) found.add(relative);
  }
  return [...found].sort();
}

/**
 * Words the failure.
 * @param files - The other folders' files the scenario ran.
 * @returns The message.
 */
export function message(files: string[]): string {
  return `A unit scenario ran code from another folder: ${files.join(', ')}. Replace it with a test double.`;
}

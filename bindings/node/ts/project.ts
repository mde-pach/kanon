/**
 * The project as Kanon's core sees it: configuration, folders and test levels.
 * @packageDocumentation
 */
import { relative, resolve, sep } from 'node:path';
import { binding } from './binding.js';

/** Where a file inside a tests folder sits. */
export interface TestPlace {
  owner: string;
  level: 'unit' | 'integration' | null;
}

/** A project with a `kanon.toml`. */
export interface Project {
  root: string;
  source: string;
  tests: string;
  localHosts: string[];
  files: Map<string, TestPlace | null>;
}

interface ProjectJson {
  root: string;
  configuration: { source: string; tests: string; local_hosts: string[] };
  files: { path: string; test: { owner: string; level: 'unit' | 'integration' | null } | null }[];
}

/**
 * Reads the project that contains `cwd`.
 * @param cwd - A folder inside the project.
 * @returns The project, or `null` when no `kanon.toml` is found.
 */
export function load(cwd: string): Project | null {
  const text = binding.project(cwd);
  if (text === null) return null;
  const data = JSON.parse(text) as ProjectJson;
  return {
    root: resolve(data.root),
    source: data.configuration.source,
    tests: data.configuration.tests,
    localHosts: data.configuration.local_hosts,
    files: new Map(data.files.map((file) => [file.path, file.test ? { owner: file.test.owner, level: file.test.level } : null])),
  };
}

/**
 * A path relative to the project root, with `/` separators.
 * @param project - The project.
 * @param path - An absolute path.
 * @returns The relative path, or `null` outside the project.
 */
export function relativePath(project: Project, path: string): string | null {
  const found = relative(project.root, resolve(path));
  if (found.startsWith('..') || resolve(found) === found) return null;
  return found.split(sep).join('/');
}

/**
 * The folder a file belongs to as a unit.
 * @param project - The project.
 * @param path - A path relative to the root.
 * @returns The owner folder for a file in a tests folder, or the file's own folder.
 */
export function folderOf(project: Project, path: string): string {
  const place = project.files.get(path);
  if (place) return place.owner;
  const index = path.lastIndexOf('/');
  return index === -1 ? '' : path.slice(0, index);
}

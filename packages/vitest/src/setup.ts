/**
 * Runs in every vitest worker before the tests: blocks network outside local hosts.
 * @packageDocumentation
 */
import { install } from '@kanon/core/network';
import { load } from '@kanon/core/project';

install(load(process.cwd())?.localHosts ?? ['localhost', '127.0.0.1', '::1']);

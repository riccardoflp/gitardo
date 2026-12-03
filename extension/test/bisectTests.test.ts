/**
 * The test of a bisect in the extension (`bisect.run`): the tasks of VS Code that can be one, each with its command,
 * the action of the banner and of the menu of a commit as the engine runs it, and what the banner says and offers.
 */
import { describe, expect, it } from 'vitest';
import { engineRuns } from '../src/engine/actions';
import { BISECT_TESTING, type TaskSeen, bisectBanner, testsOfTasks } from '../src/shared/bisectTests';
import type { RepoState } from '../src/shared/protocol';

const ROOT = '/work/repo';

describe('The tasks of VS Code as tests of a bisect', () => {
  it('bisect.run: a task that is a command of a shell is a test with its command, a line as it is and words quoted', () => {
    const tasks: TaskSeen[] = [
      { name: 'check', source: 'Workspace', execution: { commandLine: 'make check' } },
      { name: 'test', source: 'npm', execution: { command: 'npm', args: ['run', 'test', { value: 'a b', quoting: 2 }] } },
      { name: 'unit', source: 'Workspace', execution: { command: 'npm test', options: { cwd: '/work/repo/' } } },
    ];
    expect(testsOfTasks(tasks, ROOT)).toEqual([
      { name: 'check', command: 'make check' },
      { name: 'npm: test', command: "npm run test 'a b'" },
      { name: 'unit', command: 'npm test' },
    ]);
  });

  it('bisect.run: a task of another folder runs from it', () => {
    const tasks: TaskSeen[] = [{ name: 'site', source: 'Workspace', execution: { commandLine: 'npm test', options: { cwd: "/work/repo/it's" } } }];
    expect(testsOfTasks(tasks, ROOT)).toEqual([{ name: 'site', command: "cd '/work/repo/it'\\''s' && npm test" }]);
  });

  it('bisect.run: a background task, a process, a task with an environment or a shell of its own and one with no command are not tests', () => {
    const tasks: TaskSeen[] = [
      { name: 'watch', source: 'Workspace', isBackground: true, execution: { commandLine: 'npm run watch' } },
      { name: 'process', source: 'Workspace', execution: { process: 'cargo', args: ['test'] } },
      { name: 'env', source: 'Workspace', execution: { commandLine: 'npm test', options: { env: { CI: '1' } } } },
      { name: 'shell', source: 'Workspace', execution: { commandLine: 'npm test', options: { executable: 'pwsh' } } },
      { name: 'custom', source: 'cargo' },
      { name: 'empty', source: 'Workspace', execution: {} },
    ];
    expect(testsOfTasks(tasks, ROOT)).toEqual([]);
  });
});

describe('The actions of a test of a bisect', () => {
  const state = { branches: [], remoteBranches: [], tags: [] } as unknown as RepoState;

  it('bisect.run: bisectRun without a commit runs it on what is checked out, and with one on that commit', () => {
    expect(engineRuns({ kind: 'bisectRun' }, state)).toEqual([{ feature: 'bisect.run', target: { kind: 'head' } }]);
    expect(engineRuns({ kind: 'bisectRun', hash: 'abc1234' }, state)).toEqual([{ feature: 'bisect.run', target: { kind: 'commit', commit: 'abc1234' } }]);
  });

  it('bisect.run: bisectStop runs nothing in the engine, since it cancels the request that runs', () => {
    expect(engineRuns({ kind: 'bisectStop' }, state)).toBeNull();
  });
});

describe('The banner of a bisect', () => {
  const bisect = { good: ['a'.repeat(40)], bad: 'e'.repeat(40), skipped: [], remaining: 4 };

  it('bisect.banner: with a good and a bad commit it asks to test the commit checked out, with Run a test… first', () => {
    expect(bisectBanner(bisect, 'c'.repeat(40), false)).toEqual({
      says: 'Bisect: test ccccccc · 4 commits can still be the first bad one',
      found: null,
      buttons: ['run', 'good', 'bad', 'skip', 'end'],
    });
  });

  it('bisect.banner: with only a bad commit marked it says to mark a good commit to begin and has End only', () => {
    expect(bisectBanner({ ...bisect, good: [], remaining: null }, null, false)).toEqual({
      says: 'Bisect: mark a good commit to begin',
      found: null,
      buttons: ['end'],
    });
    expect(bisectBanner({ ...bisect, remaining: 1 }, null, false)?.buttons).toEqual(['show', 'end']);
    expect(bisectBanner(null, null, false)).toBeNull();
  });

  it('bisect.banner: while bisect.run runs it says that the test is running and has Show the log and Stop, neither Good nor End', () => {
    const running = { says: BISECT_TESTING, found: null, buttons: ['log', 'stop'] };
    expect(bisectBanner(bisect, 'c'.repeat(40), true)).toEqual(running);
    // A test that starts the bisect is not read with it yet, and the banner is there all the same.
    expect(bisectBanner(null, null, true)).toEqual(running);
  });
});

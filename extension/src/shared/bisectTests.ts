/**
 * The tasks of VS Code that can be the test of a bisect (`bisect.run`): those VS Code runs as a command of a shell, each
 * with the line `git bisect run` gives to `sh`. The tasks are VS Code's own, so this is the extension's side of
 * `bisect.test-of-task`.
 */

/** A word of a command of a shell, as VS Code gives it: plain, or with how to quote it. */
export type ShellWord = string | { value: string; quoting?: unknown };

/** What VS Code says of a task that matters here; a `ShellExecution` has a command line, or a command and its arguments. */
export interface TaskSeen {
  name: string;
  /** Where the task comes from: `Workspace`, `npm`. */
  source: string;
  isBackground?: boolean;
  execution?: {
    commandLine?: string;
    command?: ShellWord;
    args?: readonly ShellWord[];
    /** A `ProcessExecution` has this in place of a command: it is not a command of a shell. */
    process?: string;
    options?: { cwd?: string; env?: Record<string, string>; executable?: string };
  };
}

/** A task as a test: its name as VS Code's pick shows it, and the command. */
export interface BisectTest {
  name: string;
  command: string;
}

/** A word as a POSIX shell reads it back whole: as it is when it holds only plain characters, in single quotes otherwise. */
function quoted(word: ShellWord): string {
  const value = typeof word === 'string' ? word : word.value;
  return /^[A-Za-z0-9_./=:@%+,-]+$/.test(value) ? value : `'${value.replaceAll("'", "'\\''")}'`;
}

/** The same folder, whatever the slashes and a slash at the end. */
function sameFolder(one: string, other: string): boolean {
  const plain = (folder: string) => folder.replaceAll('\\', '/').replace(/\/+$/, '');
  return plain(one) === plain(other);
}

/**
 * The tests among some tasks, in their order: a task that is a command of a shell, by its command line, or its command
 * and its arguments quoted, run from its folder when that is not the repository's. A background task never ends, and a
 * task with an environment or a shell of its own would not get them: neither is a test.
 */
export function testsOfTasks(tasks: readonly TaskSeen[], root: string): BisectTest[] {
  const tests: BisectTest[] = [];
  for (const task of tasks) {
    const execution = task.execution;
    if (!execution || task.isBackground || execution.process !== undefined) continue;
    const { options } = execution;
    if (options?.executable || (options?.env && Object.keys(options.env).length)) continue;
    // A command given as one string is a line of a shell already, as VS Code runs it.
    const command = execution.command;
    const first = typeof command === 'string' ? command : command && quoted(command);
    const line = execution.commandLine ?? (first && [first, ...(execution.args ?? []).map(quoted)].join(' '));
    if (!line?.trim()) continue;
    const from = options?.cwd && !sameFolder(options.cwd, root) ? `cd '${options.cwd.replaceAll("'", "'\\''")}' && ` : '';
    tests.push({ name: task.source && task.source !== 'Workspace' ? `${task.source}: ${task.name}` : task.name, command: `${from}${line}` });
  }
  return tests;
}

/** What the banner of a bisect says while a test of `bisect.run` runs. */
export const BISECT_TESTING = 'Bisect: the test is running on each commit · its output is in the log';

/** A button of the banner of a bisect. */
export type BannerButton = 'show' | 'run' | 'good' | 'bad' | 'skip' | 'log' | 'stop' | 'end';

/** What the banner of a bisect says, and its buttons in their order (`bisect.banner`); null when there is no banner. */
export function bisectBanner(
  bisect: { good: string[]; bad: string | null; remaining: number | null } | null,
  head: string | null,
  testing: boolean,
): { says: string; found: string | null; buttons: BannerButton[] } | null {
  // A test says so whatever is marked, also one that starts the bisect, which is not read yet.
  if (testing) return { says: BISECT_TESTING, found: null, buttons: ['log', 'stop'] };
  if (!bisect) return null;
  const { good, bad, remaining } = bisect;
  if (remaining === 1 && bad !== null) return { says: `Bisect: the first bad commit is ${bad.slice(0, 7)}`, found: bad, buttons: ['show', 'end'] };
  if (!bad) return { says: 'Bisect: mark a bad commit to begin', found: null, buttons: ['end'] };
  if (!good.length) return { says: 'Bisect: mark a good commit to begin', found: null, buttons: ['end'] };
  const says = `Bisect: test ${head ? head.slice(0, 7) : 'this commit'} · ${remaining} commits can still be the first bad one`;
  return { says, found: null, buttons: ['run', 'good', 'bad', 'skip', 'end'] };
}

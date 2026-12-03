import * as vscode from 'vscode';
import { type TaskSeen, testsOfTasks } from '../shared/bisectTests';

/** What is said once the test of a bisect was stopped (`bisect.run`). */
export const BISECT_TEST_STOPPED = 'Bisect: the test was stopped. Answer for the commit checked out, or run a test again.';

/** The first choice of the pick of the tests, which leaves the command to the question of the engine. */
export const TYPE_A_COMMAND = 'Type a command…';

/**
 * The test of a bisect, among the tasks of VS Code that are a command of a shell (`bisect.run`): the command of the task
 * picked; an empty string for **Type a command…**, or when VS Code has no such task, so that the engine asks the
 * command; undefined when the pick was closed.
 */
export async function pickBisectTest(root: string): Promise<string | undefined> {
  let tasks: readonly TaskSeen[] = [];
  try {
    tasks = (await vscode.tasks.fetchTasks()).map((task) => ({
      name: task.name,
      source: task.source,
      isBackground: task.isBackground,
      execution: task.execution as TaskSeen['execution'],
    }));
  } catch {
    // Tasks that cannot be read leave the command to be typed.
  }
  const tests = testsOfTasks(tasks, root);
  if (!tests.length) return '';
  const items = [
    { label: TYPE_A_COMMAND, description: '', command: '' },
    ...tests.map((test) => ({ label: test.name, description: test.command, command: test.command })),
  ];
  const picked = await vscode.window.showQuickPick(items, { title: 'The test to run at each commit', matchOnDescription: true });
  return picked?.command;
}

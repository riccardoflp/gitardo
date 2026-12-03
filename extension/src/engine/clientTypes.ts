/**
 * What the engine's client is given and gives back: its options, its log, who answers the questions of a feature, a
 * feature to run and how it ended, the state read in two steps, and where the client stands (`client.ts`).
 */
import type { Answer, Finished, FollowUp, LanguageModelInfo, LanguageModelRequest, LanguageModelResult, Plan, Question, Settings, SetupGiven, Target } from './messages';
import type { RepositoryState } from '../shared/state';

/** How long the exits are counted for. */
export const RESTART_WINDOW_MS = 5 * 60 * 1000;
/** The exit within that time that stops the restarts. */
export const EXITS_THAT_STOP = 3;

/** Where the client says what happens: the **Gitardo** output channel in the extension. */
export interface EngineLog {
  info(line: string): void;
  warn(line: string): void;
  error(line: string): void;
  debug(line: string): void;
}

/** What the client needs to start the engine. */
export interface EngineOptions {
  /** The binary to start. */
  binary: string;
  /** The extension's version, said in `initialize`. */
  clientVersion: string;
  /** The settings as they are now, read at each start. */
  settings: () => Settings;
  /** Whether the log says the reads too. */
  logLevel: () => 'info' | 'debug';
  log: EngineLog;
  /** The time now; the tests give their own. */
  now?: () => number;
  /**
   * The token of GitHub that VS Code keeps, for `read/github.read-pull-requests`; null when there is none. Without it the
   * engine is told the host does not answer `host/githubToken`, and reads no pull requests.
   */
  githubToken?: (ask: boolean, host: string) => Promise<string | null>;
  // Area 6 of stage 4: VS Code's language models, for the engine's questions to a model.
  /**
   * Asks a language model of VS Code; `onText` is given the whole answer so far as it comes, when a read of this client
   * asked for it. Without it the engine is told the host does not answer `host/languageModel`.
   */
  languageModel?: (request: LanguageModelRequest, onText: ((text: string) => void) | undefined, signal: AbortSignal) => Promise<LanguageModelResult>;
  /** The language models of VS Code, in its order. */
  languageModels?: () => Promise<LanguageModelInfo[]>;
}

/** Who answers the questions of a feature run: in the extension, VS Code's input boxes, picks and dialogs. */
export interface FeatureAsker {
  /** The answer to a question; null when the user backed out. */
  ask(question: Question): Promise<Answer | null>;
  /** Whether to run a plan. */
  confirm(plan: Plan): Promise<boolean>;
}

/** A feature to run, as `feature/run` takes it. */
export interface FeatureRequest {
  repository: string;
  feature: string;
  target: Target;
  /** Answers given before it asks. */
  answers?: Record<string, Answer>;
  /** The values of the inputs of `branches.format` used last. */
  inputs?: Record<string, string>;
  /** What new worktrees get in the repository's folder, for the features that save it. */
  setup?: SetupGiven;
}

/** How a feature ended, and the follow-ups the engine left the extension to carry out. */
export interface FeatureResult {
  finished: Finished;
  followUps: FollowUp[];
}

/**
 * The state of a repository read in two steps (`repo.read-first`, 1.14): `state` is its first step, and `rest` gives
 * the whole state once the engine has read it behind that answer. `rest` is null when `state` is whole already, as the
 * one of an opening that was under way.
 */
export interface StateInSteps {
  state: RepositoryState;
  rest: Promise<RepositoryState> | null;
}

/** Where the client stands. */
export type EngineStatus = 'stopped' | 'starting' | 'running' | 'restarting' | 'given up' | 'refused';

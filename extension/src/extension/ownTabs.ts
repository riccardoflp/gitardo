/**
 * The tabs that read what they show by themselves and are open once each: what a rewrite changed (`range-diff.page`)
 * and an explanation (`explain.page`). A follow-up of the engine opens each, in the repository its operation ran in.
 */
import { type ExplainHost, ExplainTab } from './explainTab';
import { RangeDiffTab } from './rangeDiffTab';

export class OwnTabs {
  /** The tab of what a rewrite changed, commit by commit. */
  readonly rangeDiff: RangeDiffTab;
  /** The tab of an explanation. */
  readonly explain: ExplainTab;

  /** Both ask the same of the controller: their page, the repository their messages are about, the activity, and their posts. */
  constructor(host: ExplainHost) {
    this.rangeDiff = new RangeDiffTab(host);
    this.explain = new ExplainTab(host);
  }
}

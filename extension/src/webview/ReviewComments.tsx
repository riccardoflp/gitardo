import { useEffect, useState } from 'react';
import { type ReviewComments, type ReviewThread, reviewHint } from '../shared/reviewComments';
import { Icon } from './Icon';
import { fullDate } from './util';
import { onMessage, post } from './vscode';

/**
 * The review comments of the pull request of the branch checked out, asked once the tab of a commit shows its changes
 * (`github.review-comments`); null while they are not read, or when the branch has no pull request.
 */
export function useReviewComments(shown: boolean): ReviewComments | null {
  const [review, setReview] = useState<ReviewComments | null>(null);
  useEffect(() => {
    if (!shown) return;
    const stop = onMessage((message) => {
      if (message.type === 'reviewComments') setReview(message.review);
    });
    post({ type: 'getReviewComments' });
    return stop;
  }, [shown]);
  return review;
}

/**
 * The mark of the review comments on a line, beside its number (`github.review-comments`): its hint says each thread
 * with its comments, and a click opens the first thread on GitHub. Muted when every thread of the line is resolved.
 */
export function ReviewMark({ threads }: { threads: readonly ReviewThread[] }) {
  const first = threads[0]?.comments[0];
  if (!first) return null;
  const hint = reviewHint(threads, fullDate);
  const resolved = threads.every((thread) => thread.isResolved);
  return (
    <button className={resolved ? 'review-mark resolved' : 'review-mark'} title={hint} aria-label={hint} onClick={() => post({ type: 'openUrl', url: first.url })}>
      <Icon name="comment" />
    </button>
  );
}

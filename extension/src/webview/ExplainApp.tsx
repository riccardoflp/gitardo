import { useEffect, useState } from 'react';
import { type Block, type ExplainRead, type Span, STOPPED, isOneCommit, markdownBlocks, sentWords, writtenBy } from '../shared/explain';
import { Icon } from './Icon';
import { Progress } from './Progress';
import { onMessage, post } from './vscode';

/** The runs of a line, each as the answer marks it; a link opens in the browser, and nothing of the answer is HTML. */
function Spans({ spans }: { spans: Span[] }) {
  return (
    <>
      {spans.map((span, index) => {
        if (span.code) return <code key={index}>{span.text}</code>;
        if (span.bold) return <strong key={index}>{span.text}</strong>;
        if (span.italic) return <em key={index}>{span.text}</em>;
        if (span.href) {
          return (
            <a key={index} href={span.href} title={span.href}>
              {span.text}
            </a>
          );
        }
        return <span key={index}>{span.text}</span>;
      })}
    </>
  );
}

/** A block of the answer. */
function BlockView({ block }: { block: Block }) {
  if (block.kind === 'code') return <pre className="explain-code">{block.text}</pre>;
  if (block.kind === 'heading') {
    return (
      <h2 className={`explain-heading explain-heading-${Math.min(block.level, 4)}`}>
        <Spans spans={block.spans} />
      </h2>
    );
  }
  if (block.kind === 'list') {
    const items = block.items.map((item, index) => (
      <li key={index}>
        <Spans spans={item} />
      </li>
    ));
    return block.ordered ? <ol>{items}</ol> : <ul>{items}</ul>;
  }
  return (
    <p>
      <Spans spans={block.spans} />
    </p>
  );
}

/**
 * The tab of an explanation (`explain.page`): the title of what is explained and what was asked, the buttons, the
 * answer as Markdown while it comes and once whole, what was sent for it, or why there is none. The extension asks
 * the engine and sends what the tab shows.
 */
export function ExplainApp() {
  const [read, setRead] = useState<ExplainRead | null>(null);

  useEffect(() => {
    const stop = onMessage((message) => {
      if (message.type === 'explain') setRead(message.read);
    });
    post({ type: 'ready' });
    return stop;
  }, []);

  if (!read) {
    return (
      <main className="explain">
        <Progress label="Explaining" page />
      </main>
    );
  }
  const { target } = read;
  const text = read.kind === 'answered' ? read.markdown : read.kind === 'failed' ? '' : read.text;
  const asking = read.kind === 'asking';
  const other = target.asks === 'changes' ? 'Draft Release Notes' : 'Explain';
  return (
    <main className="explain">
      {asking && <Progress label="Explaining" page />}
      <header className="explain-head">
        <h1>{target.title}</h1>
        <span className="muted">{target.asks === 'changes' ? 'What it does' : 'Release notes, a draft'}</span>
        <span className="explain-buttons">
          {asking && (
            <button className="button" onClick={() => post({ type: 'explain', ask: 'stop' })}>
              <Icon name="debug-stop" />
              Stop
            </button>
          )}
          {!asking && !isOneCommit(target.subject) && (
            <button className="button" title="Ask the same commits the other question" onClick={() => post({ type: 'explain', ask: 'other' })}>
              <Icon name="sparkle" />
              {other}
            </button>
          )}
          {!asking && read.kind !== 'failed' && (
            <button className="button" onClick={() => post({ type: 'explain', ask: 'again' })}>
              <Icon name="refresh" />
              Ask Again
            </button>
          )}
          {!asking && text.trim() && (
            <button className="button primary" title="Copy the answer as Markdown" onClick={() => post({ type: 'copy', text })}>
              <Icon name="copy" />
              Copy
            </button>
          )}
        </span>
      </header>
      {asking && !text.trim() && <p className="muted">Reading the commits and waiting for the first words…</p>}
      {read.kind === 'stopped' && !text.trim() && <p className="muted">{STOPPED}</p>}
      <div className="explain-answer">
        {markdownBlocks(text).map((block, index) => (
          <BlockView key={index} block={block} />
        ))}
      </div>
      {read.kind === 'answered' && (
        <p className="muted explain-sent">
          {sentWords(read.sent)} {writtenBy(read.model)}
        </p>
      )}
      {read.kind === 'failed' && (
        <>
          <p className="explain-error">{read.message}</p>
          <button className="button" onClick={() => post({ type: 'explain', ask: 'again' })}>
            <Icon name="refresh" />
            Try Again
          </button>
        </>
      )}
    </main>
  );
}

import './Related.css';

const RELATED = [
  { name: 'Localix Code', text: 'Continue coding agent sessions across Mac, web, Android, VS Code and Chrome.', href: 'https://localix.ai/code' },
  { name: 'flowdown', text: 'The Rust and React streaming Markdown engine rendering llx replies.', href: 'https://localix.ai/flowdown' },
  { name: 'flowschema', text: 'Incremental JSON Schema validation used for llx tool calls and structured output.', href: 'https://localix.ai/flowschema' },
  { name: 'localix-twin', text: 'Virtual machines on Apple silicon that your coding agent can see, click and drive.', href: 'https://localix.ai/twin' },
];

export function Related() {
  return (
    <section className="related wrap" aria-labelledby="related-title">
      <div className="related-head">
        <h2 id="related-title">Part of Localix Lab</h2>
        <p className="related-aside">Built on our open-source Rust libraries</p>
      </div>
      <ul className="related-grid">
        {RELATED.map((item) => (
          <li key={item.href}>
            <a className="related-card" href={item.href}>
              <span className="related-name">{item.name}</span>
              <span className="related-text">{item.text}</span>
              <span className="related-go">
                Explore <span aria-hidden="true">→</span>
              </span>
            </a>
          </li>
        ))}
      </ul>
    </section>
  );
}

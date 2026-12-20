import { GitHubIcon } from './GitHubIcon';
import { DOCS, GITHUB, MAKER, onSite } from '../links';
import './Nav.css';

/** The bar over every page: `Localix / CLI` on the left so visitors can jump back to the lab hub
 *  from any page, and Docs + GitHub on the right. */
export function Nav({ at = 'home' }: { at?: 'home' | 'docs' | 'elsewhere' }) {
  return (
    <>
      <a className="skip" href="#main">
        Skip to the content
      </a>
      <header className="nav wrap">
        <div className="nav-brand">
          <a className="nav-parent" href={MAKER.href}>
            Localix
          </a>
          <span className="nav-sep" aria-hidden="true">
            /
          </span>
          <a className="wordmark" href={at === 'home' ? '#top' : onSite('/')} aria-label="Localix CLI home" aria-current={at === 'home' ? 'page' : undefined}>
            CLI
          </a>
        </div>
        <nav className="nav-links" aria-label="Site">
          <a className="nav-link" href={onSite(DOCS)} aria-current={at === 'docs' ? 'true' : undefined}>
            Docs
          </a>
          <a className="gh" href={GITHUB} aria-label="llx on GitHub" title="GitHub">
            <GitHubIcon size={20} />
          </a>
        </nav>
      </header>
    </>
  );
}

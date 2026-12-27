import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import Downloads, { metadata } from '../page';

const html = renderToStaticMarkup(<Downloads />);
const RELEASES =
  'https://github.com/hieudoanm/open.drop/releases/latest/download';

describe('downloads page', () => {
  it('exports downloads metadata', () => {
    expect(metadata.title).toBe('Downloads');
    expect(metadata.description).toBeTruthy();
  });

  it('renders the intro with a link to the latest release', () => {
    expect(html).toContain(
      'https://github.com/hieudoanm/open.drop/releases/latest'
    );
    expect(html).toContain('latest release');
  });

  it('renders the desktop section', () => {
    expect(html).toContain('Desktop</h2>');
  });

  it('merges macOS variants into a single dropdown card', () => {
    expect(html).toContain('macOS');
    expect(html).toContain('Silicon OpenDrop.dmg');
    expect(html).toContain('Intel OpenDrop.dmg');
  });

  it('links every release artifact', () => {
    expect(html).toContain(`${RELEASES}/open-drop-aarch64-apple-darwin.dmg`);
    expect(html).toContain(`${RELEASES}/open-drop-x86_64-apple-darwin.dmg`);
    expect(html).toContain(`${RELEASES}/open-drop-x86_64-pc-windows-msvc.exe`);
    expect(html).toContain(`${RELEASES}/open-drop-aarch64-pc-windows-msvc.exe`);
    expect(html).toContain(`${RELEASES}/open-drop-x86_64-unknown-linux-gnu`);
    expect(html).toContain(
      `${RELEASES}/open-drop-server-x86_64-unknown-linux-gnu`
    );
    expect(html).toContain(`${RELEASES}/open-drop-server-aarch64-apple-darwin`);
    expect(html).toContain(
      `${RELEASES}/open-drop-server-x86_64-pc-windows-msvc.exe`
    );
  });

  it('offers a linux binary', () => {
    expect(html).toContain('Linux');
    expect(html).toContain('x86_64 binary');
  });

  it('renders the command-line section', () => {
    expect(html).toContain('Command line</h2>');
    expect(html).toContain('open-drop-server');
  });

  it('ships the install script panel', () => {
    expect(html).toContain('curl -fsSL');
    expect(html).toContain('scripts/install.sh');
  });
});

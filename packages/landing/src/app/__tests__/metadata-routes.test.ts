import { readFileSync } from 'node:fs';
import type { MetadataRoute } from 'next';
import { describe, expect, it } from 'vitest';
import manifest from '../manifest';
import robots from '../robots';
import sitemap from '../sitemap';

describe('sitemap', () => {
  it('contains the canonical home and downloads routes exactly once', () => {
    const entries: MetadataRoute.Sitemap = sitemap();
    const urls = entries.map((entry) => entry.url);
    expect(urls).toEqual([
      'https://hieudoanm.github.io/open.drop/',
      'https://hieudoanm.github.io/open.drop/downloads/',
    ]);
    expect(entries[0]).toMatchObject({
      changeFrequency: 'weekly',
      priority: 1,
    });
    expect(entries[1]).toMatchObject({
      changeFrequency: 'monthly',
      priority: 0.8,
    });
  });
});

describe('robots', () => {
  it('welcomes search and AI crawlers and points to the sitemap', () => {
    const result = robots();
    expect(result.sitemap).toBe(
      'https://hieudoanm.github.io/open.drop/sitemap.xml'
    );
    expect(result.rules).toEqual([
      { userAgent: '*', allow: '/' },
      {
        userAgent: [
          'GPTBot',
          'OAI-SearchBot',
          'ChatGPT-User',
          'ClaudeBot',
          'Claude-User',
          'PerplexityBot',
          'Google-Extended',
          'Applebot-Extended',
          'CCBot',
        ],
        allow: '/',
      },
    ]);
  });
});

describe('manifest', () => {
  it('describes the installable application with production scoped URLs', () => {
    const result = manifest();
    expect(result).toMatchObject({
      name: 'OpenDrop — drag-and-drop LAN file transfer',
      short_name: 'OpenDrop',
      id: '/open.drop/',
      start_url: '/open.drop/',
      scope: '/open.drop/',
      display: 'standalone',
    });
    expect(result.icons).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ src: '/open.drop/favicon.ico' }),
        expect.objectContaining({
          src: '/open.drop/logo.svg',
          purpose: 'any',
        }),
      ])
    );
  });
});

describe('GEO text files', () => {
  it('ships llms.txt with canonical links and direct facts', () => {
    const llms = readFileSync('public/llms.txt', 'utf8');
    expect(llms).toContain('# OpenDrop');
    expect(llms).toContain('https://github.com/hieudoanm/open.drop');
    expect(llms).toContain('https://hieudoanm.github.io/open.drop/');
    expect(llms).toContain('local-first');
    expect(llms).toContain('privacy-first');
    expect(llms).toContain(
      '[OpenDrop overview](https://hieudoanm.github.io/open.drop/index.md)'
    );
  });

  it('ships a Markdown alternate for the home page', () => {
    const home = readFileSync('public/index.md', 'utf8');
    expect(home).toContain('# OpenDrop');
    expect(home).toContain('## Frequently asked questions');
    expect(home).toContain('cargo run --release');
  });

  it('ships an expanded llms-full.txt with concise answers for AI systems', () => {
    const full = readFileSync('public/llms-full.txt', 'utf8');
    expect(full).toContain('## Direct answers');
    expect(full).toContain('### Does OpenDrop upload my files?');
    expect(full).toContain('### How does drag-and-drop transfer work?');
    expect(full).toContain('### Is OpenDrop built with Electron or a webview?');
    expect(full).toContain('No. Files travel directly');
    expect(full).toContain('cargo run --release');
  });

  it('ships humans.txt attribution', () => {
    const humans = readFileSync('public/humans.txt', 'utf8');
    expect(humans).toContain('Project: OpenDrop');
    expect(humans).toContain('Source: https://github.com/hieudoanm/open.drop');
  });
});

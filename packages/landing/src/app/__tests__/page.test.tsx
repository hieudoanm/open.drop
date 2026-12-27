import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import HomePage, { metadata } from '../page';

describe('HomePage', () => {
  it('renders the hero, features, install and CTA sections', () => {
    render(<HomePage />);

    expect(
      screen.getByRole('heading', {
        level: 1,
        name: /drop files here\. pick them up anywhere/i,
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', {
        name: /direct transfer, without a service in the middle/i,
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /start sharing in one minute/i })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /answers in plain language/i })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /your wi-fi is already the cable/i })
    ).toBeInTheDocument();
  });

  it('shows real build commands in the install terminal', () => {
    const { container } = render(<HomePage />);
    expect(container.textContent).toContain(
      'git clone https://github.com/hieudoanm/open.drop'
    );
    expect(container.textContent).toContain(
      'cd open.drop/packages/apps/desktop/rune'
    );
    expect(container.textContent).toContain('cargo run --release');
    expect(container.textContent).toContain(
      'Running `target/release/open-drop-desktop`'
    );
  });

  it('links to GitHub and the install anchor', () => {
    render(<HomePage />);
    expect(
      screen.getAllByRole('link', { name: /install opendrop/i })[0]
    ).toHaveAttribute('href', '#install');
    expect(
      screen.getAllByRole('link', { name: /view on github/i })[0]
    ).toHaveAttribute('href', 'https://github.com/hieudoanm/open.drop');
  });

  it('renders the desktop controller preview', () => {
    const { container } = render(<HomePage />);
    expect(container.textContent).toContain(
      'OpenDrop — native desktop controller'
    );
    const img = container.querySelector('img');
    expect(img).toHaveAttribute(
      'alt',
      expect.stringContaining('pairing QR code')
    );
  });

  it('renders citation-friendly FAQ content and FAQ structured data', () => {
    const { container } = render(<HomePage />);
    expect(screen.getByText('What is OpenDrop?')).toBeInTheDocument();
    expect(
      screen.getByText('Does OpenDrop upload my files to the cloud?')
    ).toBeInTheDocument();
    expect(
      screen.getByText(
        /local-first file-transfer app for Linux, macOS and Windows/
      )
    ).toBeInTheDocument();

    const scripts = [
      ...container.querySelectorAll('script[type="application/ld+json"]'),
    ];
    expect(scripts).toHaveLength(1);
    const jsonLd = JSON.parse(scripts[0].textContent ?? '{}') as {
      '@type': string;
      mainEntity: { name: string; acceptedAnswer: { text: string } }[];
    };
    expect(jsonLd['@type']).toBe('FAQPage');
    expect(jsonLd.mainEntity).toHaveLength(5);
    expect(jsonLd.mainEntity.map((item) => item.name)).toContain(
      'Which platforms are supported?'
    );
    expect(jsonLd.mainEntity.map((item) => item.name)).toContain(
      'How do I send files from a phone back to the computer?'
    );
  });

  it('exports canonical metadata for the home page', () => {
    expect(metadata.alternates).toMatchObject({
      canonical: '/',
      types: {
        'text/markdown': [
          { url: '/index.md', title: 'OpenDrop overview in Markdown' },
        ],
      },
    });
  });
});

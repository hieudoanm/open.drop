import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import HomePage, { metadata } from '../page';

describe('HomePage', () => {
  it('renders the hero, features, install and CTA sections', () => {
    render(<HomePage />);

    expect(
      screen.getByRole('heading', {
        level: 1,
        name: /drag-and-drop, without the acrobatics/i,
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', {
        name: /everything important, nothing ornamental/i,
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /one cargo command away/i })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /answers in plain language/i })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /stop holding the mouse/i })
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
      'Finished `release` profile [optimized]'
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

  it('renders the shelf preview with staged items', () => {
    const { container } = render(<HomePage />);
    expect(container.textContent).toContain('quarterly-report.pdf');
    expect(container.textContent).toContain('Drop files here to stage them');
  });

  it('renders citation-friendly FAQ content and FAQ structured data', () => {
    const { container } = render(<HomePage />);
    expect(screen.getByText('What is OpenDrop?')).toBeInTheDocument();
    expect(
      screen.getByText('Does OpenDrop upload my files?')
    ).toBeInTheDocument();
    expect(
      screen.getByText(/native macOS drag-and-drop shelf written in Rust/)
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
      'Is OpenDrop built with Electron or a webview?'
    );
    expect(jsonLd.mainEntity.map((item) => item.name)).toContain(
      'What happens to shelf items when I quit?'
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

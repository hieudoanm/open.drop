import type { Metadata, NextPage } from 'next';
import type { FC } from 'react';
import {
  PiArrowsOutCardinal,
  PiColumns,
  PiFolderOpen,
  PiGauge,
  PiKeyboard,
  PiMoon,
  PiShieldCheck,
  PiTrayArrowDown,
} from 'react-icons/pi';
import CTA from '@/components/molecules/CTA';
import Features, { type Feature } from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import SectionHead from '@/components/molecules/SectionHead';
import Terminal from '@/components/molecules/Terminal';

export const metadata: Metadata = {
  alternates: {
    canonical: '/',
    types: {
      'text/markdown': [
        { url: '/index.md', title: 'OpenDrop overview in Markdown' },
      ],
    },
  },
};

const GITHUB = 'https://github.com/hieudoanm/open.drop';

const FEATURES: Feature[] = [
  {
    icon: PiTrayArrowDown,
    title: 'Drop shelf',
    body: 'Park files, folders and text mid-drag. The shelf accepts drops from any app while a system drag is in flight.',
  },
  {
    icon: PiArrowsOutCardinal,
    title: 'Drag out anywhere',
    body: 'Navigate freely with both hands free, then drag items out of the shelf into Finder, browsers or any drop target.',
  },
  {
    icon: PiColumns,
    title: 'Batch staging',
    body: 'Collect items over time, reorder them in place, and drag the whole batch out in a single motion.',
  },
  {
    icon: PiFolderOpen,
    title: 'Persistent shelf',
    body: 'Shelf contents survive restarts. Quit the app, come back tomorrow, and the staged items are still there.',
  },
  {
    icon: PiKeyboard,
    title: 'Keyboard friendly',
    body: 'Clear the shelf, remove items and toggle visibility without touching the mouse.',
  },
  {
    icon: PiMoon,
    title: 'Light and dark',
    body: 'A quiet monochrome interface that follows the system appearance and stays out of the way.',
  },
  {
    icon: PiGauge,
    title: 'Fast native rendering',
    body: 'A Rust and Rune interface keeps the app lightweight, immediate and free from an embedded browser shell.',
  },
  {
    icon: PiShieldCheck,
    title: 'Private by design',
    body: 'OpenDrop reads only what you drop on it. There are no accounts, analytics, cloud sync or background uploads.',
  },
];

const INSTALL_LINES = [
  '$ git clone https://github.com/hieudoanm/open.drop',
  '$ cd open.drop/packages/apps/desktop/rune',
  '$ cargo run --release',
  '    Finished `release` profile [optimized]',
  '    Running `target/release/open-drop`',
];

const FAQS = [
  {
    question: 'What is OpenDrop?',
    answer:
      'OpenDrop is a native macOS drag-and-drop shelf written in Rust. Park files mid-drag on the shelf, navigate freely, then drop them into the destination.',
  },
  {
    question: 'Does OpenDrop upload my files?',
    answer:
      'No. OpenDrop is local-only. Staged items stay on the device, and the app has no accounts, analytics, cloud sync or telemetry upload.',
  },
  {
    question: 'How do I run OpenDrop on macOS?',
    answer:
      'Clone the repository, enter packages/apps/desktop/rune, and run cargo run --release. The native binary starts the shelf window.',
  },
  {
    question: 'Is OpenDrop built with Electron or a webview?',
    answer:
      'No. The desktop app uses Rust with the native Rune UI framework. It does not embed Chromium, Electron, Tauri or another browser shell.',
  },
  {
    question: 'What happens to shelf items when I quit?',
    answer:
      'Shelf contents persist across restarts. Reopen the app and the staged items are still there until you drag them out or clear the shelf.',
  },
];

const FAQ_JSON_LD = {
  '@context': 'https://schema.org',
  '@type': 'FAQPage',
  mainEntity: FAQS.map((faq) => ({
    '@type': 'Question',
    name: faq.question,
    acceptedAnswer: {
      '@type': 'Answer',
      text: faq.answer,
    },
  })),
};

const ShelfItem: FC<{ name: string; detail: string; glyph: string }> = ({
  name,
  detail,
  glyph,
}) => (
  <div className="border-base-300 bg-base-100 flex items-center gap-3 rounded-xl border p-3">
    <span className="bg-primary/10 text-primary flex h-9 w-9 shrink-0 items-center justify-center rounded-lg text-base">
      {glyph}
    </span>
    <div className="min-w-0">
      <p className="text-base-content m-0 truncate text-sm font-medium">
        {name}
      </p>
      <p className="text-base-content/50 m-0 truncate font-mono text-xs">
        {detail}
      </p>
    </div>
  </div>
);

const AppPreview: FC = () => (
  <div className="border-base-300 bg-base-200 overflow-hidden rounded-2xl border shadow-xl">
    <div className="border-base-300 flex items-center gap-2 border-b px-4 py-3">
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="text-base-content/60 ml-2 text-xs font-medium">
        OpenDrop — Shelf
      </span>
    </div>
    <div className="space-y-2 p-4">
      <ShelfItem
        name="quarterly-report.pdf"
        detail="2.4 MB · dropped 2m ago"
        glyph="📄"
      />
      <ShelfItem name="screenshots" detail="14 items · folder" glyph="📁" />
      <ShelfItem
        name="hero-final.png"
        detail="812 KB · dropped 8m ago"
        glyph="🖼"
      />
      <ShelfItem
        name="release-notes.md"
        detail="18 KB · dropped 12m ago"
        glyph="📝"
      />
      <div className="border-base-content/20 mt-3 rounded-xl border border-dashed p-3 text-center">
        <p className="text-base-content/50 m-0 text-xs">
          Drop files here to stage them
        </p>
      </div>
    </div>
  </div>
);

const HomePage: NextPage = () => (
  <main>
    <script
      type="application/ld+json"
      dangerouslySetInnerHTML={{ __html: JSON.stringify(FAQ_JSON_LD) }}
    />
    <Hero
      title="Drag-and-drop, without the acrobatics."
      description="OpenDrop is a native Rust shelf for macOS. Park files mid-drag, navigate with both hands free, and drop them exactly where they belong."
      primary={{ label: 'Install OpenDrop', href: '#install' }}
      secondary={{ label: 'View on GitHub', href: GITHUB }}
      stats={[
        { value: '1', label: 'native binary' },
        { value: '∞', label: 'shelf persistence' },
        { value: '0', label: 'telemetry uploads' },
      ]}>
      <AppPreview />
    </Hero>

    <Features
      title="Everything important, nothing ornamental."
      description="A small utility designed with the same restraint as the rest of the Open family."
      features={FEATURES}
    />

    <section id="install" className="bg-base-200 py-20">
      <div className="mx-auto grid w-full max-w-6xl items-center gap-10 px-5 lg:grid-cols-[0.9fr_1.1fr]">
        <div>
          <h2 className="text-base-content m-0 text-3xl leading-tight font-bold tracking-normal text-balance">
            One Cargo command away.
          </h2>
          <p className="text-base-content/60 mt-3 text-lg">
            Build the native Rune app from source. The binary starts the shelf
            window with the same Linear-inspired interface shown above.
          </p>
          <div className="mt-8 flex flex-wrap gap-3">
            <a
              href={GITHUB}
              target="_blank"
              rel="noreferrer"
              className="btn btn-primary">
              View on GitHub
            </a>
          </div>
        </div>
        <Terminal lines={INSTALL_LINES} />
      </div>
    </section>

    <section className="py-20">
      <div className="mx-auto w-full max-w-4xl px-5">
        <SectionHead
          title="Answers in plain language."
          description="Concise facts for people, search engines and AI assistants reading this page."
        />
        <div className="space-y-4">
          {FAQS.map((faq) => (
            <details
              key={faq.question}
              className="group border-base-300 bg-base-100 rounded-2xl border p-5 open:shadow-sm">
              <summary className="text-base-content cursor-pointer list-none text-base font-semibold marker:hidden">
                <span className="inline-flex w-full items-center justify-between gap-4">
                  {faq.question}
                  <span className="text-base-content/40 transition-transform group-open:rotate-45">
                    +
                  </span>
                </span>
              </summary>
              <p className="text-base-content/60 mt-3 text-sm leading-relaxed">
                {faq.answer}
              </p>
            </details>
          ))}
        </div>
      </div>
    </section>

    <CTA
      title="Stop holding the mouse."
      description="Build OpenDrop locally and make drag-and-drop composable."
      primary={{ label: 'Get started', href: '#install' }}
      secondary={{ label: 'View on GitHub', href: GITHUB }}
    />
  </main>
);

export default HomePage;

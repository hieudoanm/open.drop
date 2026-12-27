import type { Metadata, NextPage } from 'next';
import Image from 'next/image';
import type { FC } from 'react';
import {
  PiArrowsOutCardinal,
  PiDeviceMobile,
  PiFolderOpen,
  PiGauge,
  PiMoon,
  PiQrCode,
  PiShieldCheck,
  PiTrayArrowDown,
} from 'react-icons/pi';
import CTA from '@/components/molecules/CTA';
import Features, { type Feature } from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import SectionHead from '@/components/molecules/SectionHead';
import Terminal from '@/components/molecules/Terminal';
import { BASE } from '@/lib/paths';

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
    title: 'Drop files into the app',
    body: 'Drag files or folders onto the native desktop window. OpenDrop copies them into the shared folder and starts sharing automatically.',
  },
  {
    icon: PiQrCode,
    title: 'Pair with one scan',
    body: 'A QR code carries the LAN address and random pairing token. Scan it from a phone or tablet and the transfer page opens in the browser.',
  },
  {
    icon: PiDeviceMobile,
    title: 'No mobile app required',
    body: 'iOS, iPadOS and Android devices use the embedded browser UI. Any desktop on the same Wi-Fi can join the same way.',
  },
  {
    icon: PiArrowsOutCardinal,
    title: 'Two-way transfers',
    body: 'Download shared files on other devices, or upload back through the browser and find the files in the desktop shared folder.',
  },
  {
    icon: PiFolderOpen,
    title: 'A real local folder',
    body: 'Transfers are ordinary files in a folder you choose. There is no proprietary library, sync database or hidden remote copy.',
  },
  {
    icon: PiShieldCheck,
    title: 'LAN-only by design',
    body: 'No accounts, cloud relay, analytics or telemetry. The token-protected server listens only on the network you already control.',
  },
  {
    icon: PiGauge,
    title: 'Native and lightweight',
    body: 'The controller is Rust plus Rune, not Electron or a webview shell. Large files stream without loading them into memory.',
  },
  {
    icon: PiMoon,
    title: 'Light and dark',
    body: 'A quiet Linear-inspired interface follows the system appearance, with deterministic light and dark screenshot modes.',
  },
];

const INSTALL_LINES = [
  '$ curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.drop/master/scripts/install.sh | bash',
  '# or build the native controller from source',
  '$ git clone https://github.com/hieudoanm/open.drop',
  '$ cd open.drop/packages/apps/desktop/rune',
  '$ cargo run --release',
  '    Running `target/release/open-drop-desktop`',
];

const FAQS = [
  {
    question: 'What is OpenDrop?',
    answer:
      'OpenDrop is a local-first file-transfer app for Linux, macOS and Windows. Drag files onto the desktop window, scan the QR code from another device, and download them through a browser on the same Wi-Fi network.',
  },
  {
    question: 'Does OpenDrop upload my files to the cloud?',
    answer:
      'No. OpenDrop has no cloud service, accounts, analytics or telemetry. Files travel directly between devices over your existing local network.',
  },
  {
    question: 'How does drag-and-drop transfer work?',
    answer:
      'Drop files or folders onto the desktop app. They are copied into the chosen shared folder, the transfer server starts automatically if needed, and paired devices can download them immediately.',
  },
  {
    question: 'How do I send files from a phone back to the computer?',
    answer:
      'Scan the QR code or open the pairing link, then use Upload in the browser UI. Uploaded files are written directly into the shared folder on the desktop.',
  },
  {
    question: 'Which platforms are supported?',
    answer:
      'The native controller targets Linux, macOS and Windows. iOS, iPadOS, Android and other computers act as clients through the embedded browser UI, so no separate mobile app is required.',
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

const AppPreview: FC = () => (
  <div className="border-base-300 bg-base-200 overflow-hidden rounded-2xl border shadow-xl">
    <div className="border-base-300 flex items-center gap-2 border-b px-4 py-3">
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="bg-base-content/25 h-2.5 w-2.5 rounded-full" />
      <span className="text-base-content/60 ml-2 text-xs font-medium">
        OpenDrop — native desktop controller
      </span>
    </div>
    <Image
      src={`${BASE}/desktop.png`}
      alt="OpenDrop desktop window with a drag-and-drop target, pairing QR code and transfer statistics"
      width={980}
      height={740}
      className="block h-auto w-full"
      priority
    />
  </div>
);

const HomePage: NextPage = () => (
  <main>
    <script
      type="application/ld+json"
      dangerouslySetInnerHTML={{ __html: JSON.stringify(FAQ_JSON_LD) }}
    />
    <Hero
      title="Drop files here. Pick them up anywhere."
      description="OpenDrop is a native Rust file-transfer controller for Linux, macOS and Windows. Drag files onto the desktop app, scan one QR code, and move files over the Wi-Fi network you already have."
      primary={{ label: 'Install OpenDrop', href: '#install' }}
      secondary={{ label: 'View on GitHub', href: GITHUB }}
      stats={[
        { value: '3', label: 'desktop platforms' },
        { value: '1', label: 'QR scan to pair' },
        { value: '0', label: 'cloud uploads' },
      ]}>
      <AppPreview />
    </Hero>

    <Features
      title="Direct transfer, without a service in the middle."
      description="A native desktop controller, a token-protected LAN server and a browser client for everything else."
      features={FEATURES}
    />

    <section id="install" className="bg-base-200 py-20">
      <div className="mx-auto grid w-full max-w-6xl items-center gap-10 px-5 lg:grid-cols-[0.9fr_1.1fr]">
        <div>
          <h2 className="text-base-content m-0 text-3xl leading-tight font-bold tracking-normal text-balance">
            Start sharing in one minute.
          </h2>
          <p className="text-base-content/60 mt-3 text-lg">
            Install a release build or compile the native Rune controller from
            source. Drop a file onto the window, scan the QR code, and the other
            device is ready to download.
          </p>
          <div className="mt-8 flex flex-wrap gap-3">
            <a
              href={GITHUB}
              target="_blank"
              rel="noreferrer"
              className="btn btn-primary">
              View on GitHub
            </a>
            <a href="/downloads/" className="btn btn-outline">
              Downloads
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
      title="Your Wi-Fi is already the cable."
      description="Install OpenDrop and move files directly between the devices around you."
      primary={{ label: 'Get started', href: '#install' }}
      secondary={{ label: 'Download releases', href: '/downloads/' }}
    />
  </main>
);

export default HomePage;

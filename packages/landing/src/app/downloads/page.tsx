import type { Metadata } from 'next';
import type { FC } from 'react';

import {
  PiAppleLogo,
  PiDesktop,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';
import DownloadsTemplate from '@/components/templates/DownloadsTemplate';
import type { DownloadCell } from '@/components/templates/DownloadsTemplate';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download OpenDrop — the native macOS drag-and-drop file shelf — for Apple Silicon and Intel Macs, or Windows.',
  alternates: { canonical: '/downloads/' },
};

const GITHUB = 'https://github.com/hieudoanm/open.drop';
const RELEASES = `${GITHUB}/releases/latest/download`;
const RELEASE_PAGE = `${GITHUB}/releases/latest`;
const INSTALL_SH = `curl -fsSL ${GITHUB}/raw/master/scripts/install.sh | bash`;

const DESKTOP: DownloadCell[] = [
  {
    name: 'macOS (Silicon)',
    icon: PiAppleLogo,
    desc: 'Apple Silicon Macs — M1 and later.',
    assets: [
      {
        label: 'OpenDrop.dmg',
        href: `${RELEASES}/open-drop-aarch64-apple-darwin.dmg`,
      },
    ],
  },
  {
    name: 'macOS (Intel)',
    icon: PiAppleLogo,
    desc: 'Intel-based Macs.',
    assets: [
      {
        label: 'OpenDrop.dmg',
        href: `${RELEASES}/open-drop-x86_64-apple-darwin.dmg`,
      },
    ],
  },
  {
    name: 'Windows',
    icon: PiWindowsLogo,
    desc: 'Windows 10/11, x86_64.',
    assets: [
      {
        label: '.exe',
        href: `${RELEASES}/open-drop-x86_64-pc-windows-msvc.exe`,
      },
    ],
  },
  {
    name: 'Windows (ARM)',
    icon: PiWindowsLogo,
    desc: 'Windows 11 on ARM — Snapdragon and similar.',
    assets: [
      {
        label: '.exe',
        href: `${RELEASES}/open-drop-aarch64-pc-windows-msvc.exe`,
      },
    ],
  },
];

const Downloads: FC = () => (
  <DownloadsTemplate
    title="Download OpenDrop"
    tagline="Native desktop app — a drag-and-drop file shelf that keeps your files exactly where you dropped them."
    releaseUrl={RELEASE_PAGE}
    sections={[
      { icon: PiDesktop, title: 'Desktop', cells: DESKTOP, dropdown: true },
    ]}
    panels={[
      {
        icon: PiTerminal,
        title: 'Install script',
        body: (
          <>
            Downloads the right OpenDrop.app bundle for your Mac, or builds from
            source if no release matches your platform.
          </>
        ),
        command: INSTALL_SH,
      },
    ]}
  />
);

export default Downloads;

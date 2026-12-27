import type { Metadata } from 'next';
import type { FC } from 'react';

import {
  PiAppleLogo,
  PiDesktop,
  PiLinuxLogo,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';
import DownloadsTemplate from '@/components/templates/DownloadsTemplate';
import type { DownloadCell } from '@/components/templates/DownloadsTemplate';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download OpenDrop — native drag-and-drop LAN file transfer for Linux, macOS and Windows, plus the open-drop-server command-line binary.',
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
    name: 'Linux',
    icon: PiLinuxLogo,
    desc: 'x86_64 Linux — raw executable.',
    assets: [
      {
        label: 'Executable',
        href: `${RELEASES}/open-drop-x86_64-unknown-linux-gnu`,
      },
    ],
  },
  {
    name: 'Linux',
    icon: PiLinuxLogo,
    desc: 'x86_64 GNU/Linux — Wayland and X11.',
    assets: [
      {
        label: 'x86_64 binary',
        href: `${RELEASES}/open-drop-x86_64-unknown-linux-gnu`,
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

const CLI: DownloadCell[] = [
  {
    name: 'Linux (x86_64)',
    icon: PiLinuxLogo,
    desc: 'Headless or terminal-first Linux sharing.',
    assets: [
      {
        label: 'open-drop-server',
        href: `${RELEASES}/open-drop-server-x86_64-unknown-linux-gnu`,
      },
    ],
  },
  {
    name: 'Linux (ARM64)',
    icon: PiLinuxLogo,
    desc: 'ARM64 Linux servers and single-board computers.',
    assets: [
      {
        label: 'open-drop-server',
        href: `${RELEASES}/open-drop-server-aarch64-unknown-linux-gnu`,
      },
    ],
  },
  {
    name: 'macOS (Silicon)',
    icon: PiAppleLogo,
    desc: 'Command-line server for Apple Silicon Macs.',
    assets: [
      {
        label: 'open-drop-server',
        href: `${RELEASES}/open-drop-server-aarch64-apple-darwin`,
      },
    ],
  },
  {
    name: 'macOS (Intel)',
    icon: PiAppleLogo,
    desc: 'Command-line server for Intel Macs.',
    assets: [
      {
        label: 'open-drop-server',
        href: `${RELEASES}/open-drop-server-x86_64-apple-darwin`,
      },
    ],
  },
  {
    name: 'Windows',
    icon: PiWindowsLogo,
    desc: 'Command-line server, x86_64.',
    assets: [
      {
        label: '.exe',
        href: `${RELEASES}/open-drop-server-x86_64-pc-windows-msvc.exe`,
      },
    ],
  },
  {
    name: 'Windows (ARM)',
    icon: PiWindowsLogo,
    desc: 'Command-line server for Windows on ARM.',
    assets: [
      {
        label: '.exe',
        href: `${RELEASES}/open-drop-server-aarch64-pc-windows-msvc.exe`,
      },
    ],
  },
];

const Downloads: FC = () => (
  <DownloadsTemplate
    title="Download OpenDrop"
    tagline="Native desktop app — share a folder on your network and pair any device with a QR code."
    releaseUrl={RELEASE_PAGE}
    sections={[
      { icon: PiDesktop, title: 'Desktop', cells: DESKTOP, dropdown: true },
      { icon: PiTerminal, title: 'Command line', cells: CLI, dropdown: true },
    ]}
    panels={[
      {
        icon: PiTerminal,
        title: 'Install script',
        body: (
          <>
            Downloads the right native build for Linux or macOS, or builds from
            source if no release matches your platform. Windows builds are
            available as direct downloads above.
          </>
        ),
        command: INSTALL_SH,
      },
    ]}
  />
);

export default Downloads;

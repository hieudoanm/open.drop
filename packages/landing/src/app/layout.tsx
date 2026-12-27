import type { Metadata } from 'next';
import { Inter } from 'next/font/google';
import type { FC, ReactNode } from 'react';
import Footer from '@/components/molecules/Footer';
import Navbar from '@/components/molecules/Navbar';
import { BASE } from '@/lib/paths';
import {
  GITHUB_URL,
  OG_IMAGE_URL,
  SITE_DESCRIPTION,
  SITE_NAME,
  SITE_URL,
} from '@/lib/site';
import './globals.css';

const THEME_INIT_SCRIPT = `(function(){try{var t=localStorage.getItem('open-drop-theme');if(!t){t='open-drop-light';}document.documentElement.setAttribute('data-theme',t);}catch(e){}})();`;

const inter = Inter({ subsets: ['latin'] });

const LOGO = `${BASE}/logo.svg`;

const NAV_LINKS: { label: string; href: string }[] = [
  { label: 'Features', href: '/#features' },
  { label: 'Install', href: '/#install' },
  { label: 'Downloads', href: '/downloads/' },
];

const KEYWORDS = [
  'LAN file transfer',
  'Wi-Fi file transfer',
  'drag-and-drop file transfer',
  'Linux file transfer',
  'macOS file transfer',
  'Windows file transfer',
  'iPhone file transfer',
  'Android file transfer',
  'Rust desktop app',
  'local-first privacy',
];

export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  title: {
    default: 'OpenDrop — drag-and-drop LAN file transfer',
    template: '%s — OpenDrop',
  },
  description: SITE_DESCRIPTION,
  applicationName: SITE_NAME,
  keywords: KEYWORDS,
  authors: [{ name: 'Hieu Doan', url: 'https://hieudoanm.github.io' }],
  creator: 'Hieu Doan',
  publisher: 'Hieu Doan',
  category: 'developer tools',
  alternates: {
    canonical: '/',
    languages: { 'en-US': '/' },
    types: {
      'text/markdown': [
        { url: '/index.md', title: 'OpenDrop overview in Markdown' },
      ],
    },
  },
  formatDetection: {
    email: false,
    address: false,
    telephone: false,
  },
  openGraph: {
    siteName: SITE_NAME,
    type: 'website',
    locale: 'en_US',
    title: 'OpenDrop — drag-and-drop LAN file transfer',
    description: SITE_DESCRIPTION,
    url: SITE_URL,
    images: [
      {
        url: OG_IMAGE_URL,
        width: 1200,
        height: 630,
        alt: 'OpenDrop desktop transfer window with pairing QR code',
      },
    ],
  },
  twitter: {
    card: 'summary_large_image',
    title: 'OpenDrop — drag-and-drop LAN file transfer',
    description: SITE_DESCRIPTION,
    images: [OG_IMAGE_URL],
  },
  robots: {
    index: true,
    follow: true,
    googleBot: {
      index: true,
      follow: true,
      'max-video-preview': -1,
      'max-image-preview': 'large',
      'max-snippet': -1,
    },
  },
  appleWebApp: {
    capable: true,
    title: SITE_NAME,
    statusBarStyle: 'default',
  },
  icons: {
    icon: [
      { url: `${BASE}/favicon.svg`, type: 'image/svg+xml' },
      { url: `${BASE}/favicon.ico`, sizes: 'any' },
    ],
    apple: [{ url: `${BASE}/apple-touch-icon.png`, sizes: '180x180' }],
  },
};

const JSON_LD = {
  '@context': 'https://schema.org',
  '@graph': [
    {
      '@type': 'Person',
      '@id': `${SITE_URL}#author`,
      name: 'Hieu Doan',
      url: 'https://hieudoanm.github.io',
    },
    {
      '@type': 'WebSite',
      '@id': `${SITE_URL}#website`,
      name: SITE_NAME,
      url: SITE_URL,
      description: SITE_DESCRIPTION,
      inLanguage: 'en-US',
      author: { '@id': `${SITE_URL}#author` },
    },
    {
      '@type': 'SoftwareApplication',
      '@id': `${SITE_URL}#app`,
      name: SITE_NAME,
      applicationCategory: 'UtilitiesApplication',
      operatingSystem: 'Linux, macOS, Windows, iOS, iPadOS, Android',
      url: SITE_URL,
      downloadUrl: `${GITHUB_URL}/releases`,
      description: SITE_DESCRIPTION,
      inLanguage: 'en-US',
      isAccessibleForFree: true,
      license: 'https://opensource.org/licenses/MIT',
      author: { '@id': `${SITE_URL}#author` },
      image: OG_IMAGE_URL,
      offers: {
        '@type': 'Offer',
        price: '0',
        priceCurrency: 'USD',
        availability: 'https://schema.org/InStock',
      },
      featureList: [
        'Drag-and-drop file sharing',
        'QR-code device pairing',
        'Browser uploads and downloads',
        'Linux, macOS and Windows desktop controller',
        'LAN-only privacy-first operation',
      ],
    },
    {
      '@type': 'SoftwareSourceCode',
      '@id': `${GITHUB_URL}#source`,
      name: SITE_NAME,
      codeRepository: GITHUB_URL,
      programmingLanguage: 'Rust',
      license: 'https://opensource.org/licenses/MIT',
      author: { '@id': `${SITE_URL}#author` },
    },
  ],
};

interface RootLayoutProps {
  children: ReactNode;
}

const RootLayout: FC<RootLayoutProps> = ({ children }) => (
  <html
    lang="en"
    data-theme="open-drop-light"
    className={inter.className}
    suppressHydrationWarning>
    <body
      suppressHydrationWarning
      className="bg-base-100 text-base-content m-0 leading-relaxed">
      <link rel="describedby" href={`${BASE}/llms.txt`} />
      <script dangerouslySetInnerHTML={{ __html: THEME_INIT_SCRIPT }} />
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
      />
      <Navbar
        name="OpenDrop"
        logoSrc={LOGO}
        links={NAV_LINKS}
        githubUrl={GITHUB_URL}
      />
      {children}
      <Footer
        name="OpenDrop"
        tagline="LAN file transfer · MIT licensed"
        githubUrl={GITHUB_URL}
      />
    </body>
  </html>
);

export default RootLayout;

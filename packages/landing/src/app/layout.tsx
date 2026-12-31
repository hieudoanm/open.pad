import type { Metadata } from 'next';
import './globals.css';

const JSON_LD = {
  '@context': 'https://schema.org',
  '@graph': [
    {
      '@type': 'WebSite',
      name: 'open.pad',
      url: 'https://hieudoanm.github.io/open.pad/',
      description: 'Slide along your MacBook trackpad edges to adjust volume and brightness. Headphone-aware per-channel volume. Free and open source.',
    },
    {
      '@type': 'SoftwareApplication',
      name: 'open.pad',
      applicationCategory: 'DeveloperApplication',
      operatingSystem: 'Any',
      description: 'Slide along your MacBook trackpad edges to adjust volume and brightness. Headphone-aware per-channel volume. Free and open source.',
      url: 'https://hieudoanm.github.io/open.pad/',
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    },
  ],
};

export const metadata: Metadata = {
  metadataBase: new URL('https://hieudoanm.github.io/open.pad/'),
  title: 'OpenPad — trackpad edges as volume & brightness dials',
  description:
    'Slide along your MacBook trackpad edges to adjust volume and brightness. Headphone-aware per-channel volume. Free and open source.',
  keywords: ['brightness', 'desktop-app', 'macos', 'multitouch', 'rust', 'trackpad', 'utility', 'volume', 'hieudoanm'],
  openGraph: {
    title: 'OpenPad — trackpad edges as volume & brightness dials',
    description:
      'Slide along your MacBook trackpad edges to adjust volume and brightness. Headphone-aware per-channel volume. Free and open source.',
    url: 'https://hieudoanm.github.io/open.pad/',
    images: ['/og.png'],
  },
  twitter: { card: 'summary_large_image', images: ['/og.png'] },
};

// Applies the stored/system theme before first paint so there is no flash.
const themeScript = `(() => {
  try {
    const stored = localStorage.getItem('theme');
    const dark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    document.documentElement.dataset.theme = stored || (dark ? 'open-pad-dark' : 'open-pad-light');
  } catch {
    document.documentElement.dataset.theme = 'open-pad-light';
  }
})();`;

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en" data-theme="open-pad-light">
      <head>
        <script dangerouslySetInnerHTML={{ __html: themeScript }} />
      </head>
      <body className="bg-base-100 text-base-content min-h-screen antialiased">
        {children}
            <script
              type="application/ld+json"
              dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
            />
      </body>
    </html>
  );
}

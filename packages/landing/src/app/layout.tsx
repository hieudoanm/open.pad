import type { Metadata } from 'next';
import './globals.css';

export const metadata: Metadata = {
  title: 'OpenPad — trackpad edges as volume & brightness dials',
  description:
    'Slide along your MacBook trackpad edges to adjust volume and brightness. Headphone-aware per-channel volume. Free and open source.',
  openGraph: {
    title: 'OpenPad — trackpad edges as volume & brightness dials',
    description:
      'Slide along your MacBook trackpad edges to adjust volume and brightness. Headphone-aware per-channel volume. Free and open source.',
    images: ['/og.png']
  }
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en" data-theme="dark">
      <body className="bg-base-100 text-base-content min-h-screen antialiased">{children}</body>
    </html>
  );
}

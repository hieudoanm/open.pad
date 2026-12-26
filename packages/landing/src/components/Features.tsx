import {
  PiHandSwipeLeft,
  PiSliders,
  PiSpeakerHigh,
  PiSun,
  PiTerminal,
} from 'react-icons/pi';
import type { IconType } from 'react-icons';
import Reveal from './Reveal';

interface Feature {
  icon: IconType;
  title: string;
  body: string;
}

const FEATURES: Feature[] = [
  {
    icon: PiSpeakerHigh,
    title: 'Volume on the side edges',
    body: 'Slide up or down along the left or right edge of the trackpad. The further you drag, the further the volume moves — continuous, like a dial.',
  },
  {
    icon: PiSun,
    title: 'Brightness on the horizontal edges',
    body: 'Slide left or right along the top or bottom edge — rightward brightens, leftward dims. No reaching for the keyboard, no Control Center detour.',
  },
  {
    icon: PiSliders,
    title: 'Headphone-aware channels',
    body: 'With headphones, the left edge drives the left channel and the right edge the right channel — instant balance correction without Accessibility settings.',
  },
  {
    icon: PiHandSwipeLeft,
    title: 'Only the edges, never the middle',
    body: 'Gestures start exclusively inside configurable edge margins. Normal cursor movement, clicks and scrolls are never intercepted.',
  },
  {
    icon: PiSpeakerHigh,
    title: 'Live levels in the menu bar',
    body: 'A flat speaker icon in the menu bar shows live volume and brightness percentages, updating the instant the system responds. OpenPad runs as a true background utility — no Dock icon, no Cmd-Tab entry, closing the window never quits it.',
  },
  {
    icon: PiTerminal,
    title: 'One honest config screen',
    body: 'A single Linear-styled screen with a live trackpad visual, every setting, and real capture status. Nothing hidden in plists.',
  },
];

export const Features = () => (
  <Reveal duration={0.5}>
    <section id="features" className="bg-base-200 py-16">
      <div className="mx-auto max-w-6xl px-5">
        <div className="mx-auto mb-10 max-w-2xl text-center">
          <h2 className="m-0 text-3xl font-bold tracking-tight text-balance md:text-4xl">
            Hardware feel, software implementation
          </h2>
          <p className="text-base-content/60 mt-4 text-lg">
            Continuous adjustment, edge-only activation, and a Rust engine that
            never gets in the way of normal trackpad use.
          </p>
        </div>
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {FEATURES.map((feature) => (
            <article
              key={feature.title}
              className="card border-base-300 bg-base-100 border">
              <div className="card-body p-6">
                <feature.icon className="text-primary h-6 w-6" />
                <h3 className="m-0 mt-2 font-semibold">{feature.title}</h3>
                <p className="text-base-content/60 m-0 text-sm leading-6">
                  {feature.body}
                </p>
              </div>
            </article>
          ))}
        </div>
      </div>
    </section>
  </Reveal>
);

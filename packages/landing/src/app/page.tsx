import type { NextPage } from 'next';
import {
  PiAppleLogo,
  PiArrowRight,
  PiCheck,
  PiDownloadSimple,
  PiGithubLogo,
  PiHandSwipeLeft,
  PiInfo,
  PiLightning,
  PiSliders,
  PiSpeakerHigh,
  PiSun,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';
import { ThemeToggle } from '@/components/theme-toggle';

const GITHUB = 'https://github.com/hieudoanm/open.pad';
const RELEASES = `${GITHUB}/releases`;
const MAC_ARM64 = `${RELEASES}/latest/download/openpad-macos-arm64.dmg`;
const MAC_X86_64 = `${RELEASES}/latest/download/openpad-macos-x86_64.dmg`;

function TrackpadVisual() {
  return (
    <div className="rounded-box border-base-300 bg-base-200 relative mx-auto aspect-[1.45/1] w-full max-w-md border p-3">
      <div className="rounded-box border-base-300 bg-base-100 relative h-full w-full border">
        <div className="rounded-field bg-primary/15 absolute inset-y-2 left-2 w-[14%]" />
        <div className="rounded-field bg-primary/15 absolute inset-y-2 right-2 w-[14%]" />
        <div className="rounded-field bg-primary/15 absolute inset-x-[18%] top-2 h-[12%]" />
        <div className="rounded-field bg-primary/15 absolute inset-x-[18%] bottom-2 h-[12%]" />
        <span className="text-primary absolute top-1/2 left-[7%] -translate-x-1/2 -translate-y-1/2 text-[10px] font-bold tracking-wider">
          VOL
        </span>
        <span className="text-primary absolute top-1/2 right-[7%] translate-x-1/2 -translate-y-1/2 text-[10px] font-bold tracking-wider">
          VOL
        </span>
        <span className="text-primary absolute top-[7%] left-1/2 -translate-x-1/2 text-[10px] font-bold tracking-wider">
          BRI
        </span>
        <span className="text-primary absolute bottom-[7%] left-1/2 -translate-x-1/2 text-[10px] font-bold tracking-wider">
          BRI
        </span>
        <span className="text-base-content/40 absolute inset-0 flex items-center justify-center text-xs">
          slide the edges
        </span>
      </div>
    </div>
  );
}

function Navbar() {
  return (
    <header className="border-base-300 bg-base-100 sticky top-0 z-50 border-b">
      <nav className="mx-auto flex h-16 w-full max-w-6xl items-center gap-2 px-5">
        <a href="#" className="flex items-center gap-2 font-semibold">
          <span className="bg-base-content text-base-100 rounded-field flex h-8 w-8 items-center justify-center">
            <PiHandSwipeLeft className="h-5 w-5" />
          </span>
          OpenPad
        </a>
        <div className="ml-6 hidden items-center gap-1 md:flex">
          <a href="#features" className="btn btn-ghost btn-sm">
            Features
          </a>
          <a href="#how-it-works" className="btn btn-ghost btn-sm">
            How it works
          </a>
          <a href="#download" className="btn btn-ghost btn-sm">
            Download
          </a>
        </div>
        <div className="ml-auto flex items-center gap-1">
          <a
            href={GITHUB}
            target="_blank"
            rel="noreferrer"
            className="btn btn-ghost btn-circle"
            aria-label="GitHub repository">
            <PiGithubLogo className="h-5 w-5" />
          </a>
          <ThemeToggle />
          <a
            href="#download"
            className="btn btn-primary btn-sm ml-1 hidden sm:inline-flex">
            <PiDownloadSimple className="h-4 w-4" />
            Download
          </a>
        </div>
      </nav>
    </header>
  );
}

const FEATURES = [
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
    icon: PiLightning,
    title: 'A bezel that answers every slide',
    body: 'While you slide, a click-through bezel appears bottom-center with a live 16-segment meter — blue for volume, red for brightness — and vanishes when you lift. Drawn by OpenPad itself, so it works on every macOS version.',
  },
  {
    icon: PiTerminal,
    title: 'One honest config screen',
    body: 'A single Linear-styled screen with a live trackpad visual, every setting, and real capture status. Nothing hidden in plists.',
  },
];

const Home: NextPage = () => (
  <main>
    <Navbar />
    <section className="overflow-hidden pt-16 pb-16 md:pt-24">
      <div className="mx-auto grid w-full max-w-6xl items-center gap-12 px-5 lg:grid-cols-[1.05fr_0.95fr]">
        <div>
          <div className="badge badge-primary badge-soft mb-5 gap-2 px-4 py-3">
            <PiAppleLogo className="h-4 w-4" />
            macOS first · Windows on the roadmap
          </div>
          <h1 className="m-0 max-w-2xl text-4xl leading-[1.05] font-bold tracking-tight text-balance md:text-6xl">
            The volume and brightness dials your trackpad never had.
          </h1>
          <p className="text-base-content/60 mt-6 max-w-xl text-xl leading-8">
            OpenPad turns the edges of your MacBook trackpad into control
            surfaces: slide up or down the sides for volume, left or right along
            the top and bottom for brightness — with a live bezel HUD answering
            every slide.
          </p>
          <div className="mt-8 flex flex-wrap gap-3">
            <a href={MAC_ARM64} className="btn btn-primary btn-lg">
              <PiDownloadSimple className="h-5 w-5" />
              Download for macOS
            </a>
            <a
              href={GITHUB}
              target="_blank"
              rel="noreferrer"
              className="btn btn-ghost btn-lg">
              View source
              <PiArrowRight className="h-4 w-4" />
            </a>
          </div>
          <dl className="mt-10 grid grid-cols-3 gap-5">
            <div>
              <dt className="text-2xl font-bold tabular-nums">4</dt>
              <dd className="text-base-content/60 m-0 text-sm">
                control edges
              </dd>
            </div>
            <div>
              <dt className="text-2xl font-bold tabular-nums">1</dt>
              <dd className="text-base-content/60 m-0 text-sm">
                config screen
              </dd>
            </div>
            <div>
              <dt className="text-2xl font-bold tabular-nums">0</dt>
              <dd className="text-base-content/60 m-0 text-sm">
                hijacked cursors
              </dd>
            </div>
          </dl>
        </div>
        <TrackpadVisual />
      </div>
    </section>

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

    <section id="how-it-works" className="py-16">
      <div className="mx-auto grid max-w-6xl gap-10 px-5 lg:grid-cols-2 lg:items-center">
        <div>
          <div className="badge badge-primary badge-soft mb-4">
            How it works
          </div>
          <h2 className="m-0 text-3xl font-bold tracking-tight md:text-4xl">
            Raw contacts in, hardware control out.
          </h2>
          <ul className="text-base-content/70 mt-6 space-y-3 text-sm">
            <li className="flex gap-3">
              <PiCheck className="text-primary mt-0.5 h-5 w-5 shrink-0" />
              Raw trackpad contact frames stream into a pure-Rust gesture
              engine.
            </li>
            <li className="flex gap-3">
              <PiCheck className="text-primary mt-0.5 h-5 w-5 shrink-0" />A
              touch is only a gesture if it begins inside the edge margin —
              center-born touches are ignored forever.
            </li>
            <li className="flex gap-3">
              <PiCheck className="text-primary mt-0.5 h-5 w-5 shrink-0" />
              Travel along the edge maps to continuous adjustment — vertical for
              volume, horizontal for brightness — with tunable sensitivity and
              invertible direction.
            </li>
            <li className="flex gap-3">
              <PiCheck className="text-primary mt-0.5 h-5 w-5 shrink-0" />
              Volume uses the CoreAudio hardware layer — master or per-channel;
              brightness uses the display services interface.
            </li>
            <li className="flex gap-3">
              <PiCheck className="text-primary mt-0.5 h-5 w-5 shrink-0" />
              The worker always acts on the newest frame — no queue lag, no
              redundant writes — so adjustment tracks the finger smoothly.
            </li>
          </ul>
          <a
            href={`${GITHUB}/tree/main/docs`}
            target="_blank"
            rel="noreferrer"
            className="btn btn-neutral mt-7">
            Read the design docs
            <PiArrowRight className="h-4 w-4" />
          </a>
        </div>
        <div className="mockup-code text-sm">
          <pre data-prefix="$">
            <code>git clone https://github.com/hieudoanm/open.pad.git</code>
          </pre>
          <pre data-prefix="$">
            <code>cd open.pad</code>
          </pre>
          <pre data-prefix="$">
            <code>cargo test -p openpad</code>
          </pre>
          <pre data-prefix="$">
            <code>./scripts/install-local.sh</code>
          </pre>
        </div>
      </div>
    </section>

    <section id="download" className="bg-base-200 py-20">
      <div className="mx-auto max-w-6xl px-5">
        <div className="mx-auto mb-10 max-w-2xl text-center">
          <h2 className="m-0 text-3xl font-bold tracking-tight text-balance md:text-4xl">
            Download OpenPad
          </h2>
          <p className="text-base-content/60 mt-4 text-lg leading-8">
            Early builds are unsigned. On first launch, right-click → Open once.
          </p>
        </div>
        <div className="mx-auto grid max-w-3xl gap-5 md:grid-cols-2">
          <article className="card border-primary/30 bg-base-100 border">
            <div className="card-body p-7">
              <PiAppleLogo className="h-7 w-7" />
              <h3 className="m-0 text-xl font-semibold">macOS</h3>
              <p className="text-base-content/60 m-0 text-sm">
                macOS 14 or newer. Fully functional: capture, volume,
                brightness, per-channel control.
              </p>
              <a href={MAC_ARM64} className="btn btn-primary mt-4">
                <PiDownloadSimple className="h-5 w-5" />
                Apple Silicon (arm64)
              </a>
              <a href={MAC_X86_64} className="btn btn-neutral mt-2">
                <PiDownloadSimple className="h-5 w-5" />
                Intel (x86_64)
              </a>
            </div>
          </article>
          <article className="card border-base-300 bg-base-100 border">
            <div className="card-body p-7">
              <PiWindowsLogo className="h-7 w-7" />
              <h3 className="m-0 text-xl font-semibold">Windows</h3>
              <p className="text-base-content/60 m-0 text-sm">
                Raw precision-touchpad capture requires driver-level work —
                tracked openly in the research docs. The engine and UI are
                already cross-platform.
              </p>
              <a
                href={RELEASES}
                target="_blank"
                rel="noreferrer"
                className="btn btn-neutral mt-4">
                Follow the roadmap
                <PiArrowRight className="h-4 w-4" />
              </a>
            </div>
          </article>
        </div>
        <div className="border-base-300 bg-base-100 rounded-box mx-auto mt-6 flex max-w-3xl items-start gap-3 border p-4">
          <PiInfo className="mt-0.5 h-5 w-5 shrink-0" />
          <div>
            <h3 className="font-semibold">What OpenPad can and cannot touch</h3>
            <p className="text-sm">
              OpenPad reads raw trackpad contacts and writes volume/brightness
              settings — nothing else. It cannot intercept keystrokes, see
              screen contents, or affect touches outside the edges. The full
              data flow is documented and auditable in the source.
            </p>
          </div>
        </div>
      </div>
    </section>
  </main>
);

export default Home;

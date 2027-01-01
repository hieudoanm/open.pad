import { PiArrowRight, PiCheck } from 'react-icons/pi';
import { GITHUB } from '@/lib/links';
import Reveal from './Reveal';

const STEPS = [
  'Raw trackpad contact frames stream into a pure-Rust gesture engine.',
  'A touch is only a gesture if it begins inside the edge margin — center-born touches are ignored forever.',
  'Travel along the edge maps to continuous adjustment — vertical for volume, horizontal for brightness — with tunable sensitivity and invertible direction.',
  'Volume uses the CoreAudio hardware layer — master or per-channel; brightness uses the display services interface.',
  'The worker always acts on the newest frame — no queue lag, no redundant writes — so adjustment tracks the finger smoothly.',
];

const BUILD_COMMANDS = [
  'git clone https://github.com/hieudoanm/open.pad.git',
  'cd open.pad',
  'cargo test -p @open.pad/workspace',
  './scripts/install-local.sh',
];

export const HowItWorks = () => (
  <Reveal duration={0.5}>
    <section id="how-it-works" className="py-16">
      <div className="mx-auto grid max-w-6xl gap-10 px-5 lg:grid-cols-2 lg:items-center">
        <div>
          <div className="badge border-primary/40 bg-primary/10 text-primary mb-4">
            How it works
          </div>
          <h2 className="m-0 text-3xl font-bold tracking-tight md:text-4xl">
            Raw contacts in, hardware control out.
          </h2>
          <ul className="text-base-content/70 mt-6 space-y-3 text-sm">
            {STEPS.map((step) => (
              <li key={step.slice(0, 32)} className="flex gap-3">
                <PiCheck className="text-primary mt-0.5 h-5 w-5 shrink-0" />
                {step}
              </li>
            ))}
          </ul>
          <a
            href={`${GITHUB}/tree/master/docs`}
            target="_blank"
            rel="noreferrer"
            className="btn btn-neutral mt-7">
            Read the design docs
            <PiArrowRight className="h-4 w-4" />
          </a>
        </div>
        <div className="mockup-code bg-base-200 text-base-content/80 border-base-300 border text-sm">
          {BUILD_COMMANDS.map((command) => (
            <pre key={command} data-prefix="$">
              <code>{command}</code>
            </pre>
          ))}
        </div>
      </div>
    </section>
  </Reveal>
);

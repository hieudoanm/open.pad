import {
  PiDownloadSimple,
  PiGithubLogo,
  PiHandSwipeLeft,
} from 'react-icons/pi';
import { ThemeToggle } from '@/components/ThemeToggle';
import { GITHUB } from '@/lib/links';

export const Navbar = () => (
  <header className="border-base-300 bg-base-100 sticky top-0 z-50 border-b">
    <nav className="mx-auto flex h-16 w-full max-w-6xl items-center gap-2 px-5">
      <a href="#" className="flex items-center gap-2 font-semibold">
        <span className="bg-base-100 text-base-content border-base-300 rounded-field flex h-8 w-8 items-center justify-center border">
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

'use client';

import { PiMoon, PiSun } from 'react-icons/pi';

const LIGHT = 'open-pad-light';
const DARK = 'open-pad-dark';

// Stateless: both icons are always rendered and CSS keyed off html[data-theme]
// decides which is visible, so there is no hydration mismatch and no effect.
export const ThemeToggle = () => {
  const toggle = () => {
    const next = document.documentElement.dataset.theme === DARK ? LIGHT : DARK;
    document.documentElement.dataset.theme = next;
    localStorage.setItem('theme', next);
  };

  return (
    <button
      type="button"
      onClick={toggle}
      className="btn btn-ghost btn-circle"
      aria-label="Toggle theme">
      <PiSun className="theme-icon-sun h-5 w-5" />
      <PiMoon className="theme-icon-moon h-5 w-5" />
    </button>
  );
};

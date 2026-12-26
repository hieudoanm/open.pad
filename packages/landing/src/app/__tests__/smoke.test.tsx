import { renderToStaticMarkup } from 'react-dom/server';
import type { ReactElement } from 'react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn(), prefetch: vi.fn() }),
  usePathname: () => '/',
  useSearchParams: () => new URLSearchParams(),
  useParams: () => ({}),
}));

async function renderPage(
  page: (props: never) => unknown,
  props: Record<string, unknown>
): Promise<string> {
  const result = await (page as (p: unknown) => unknown)(props);
  return renderToStaticMarkup(result as ReactElement);
}

describe('page.tsx page', () => {
  it('renders without crashing', async () => {
    const mod = await import('../page');
    const props = { params: Promise.resolve({}), searchParams: Promise.resolve({}) };
    const html = await renderPage(mod.default, props as never);
    expect(html.length).toBeGreaterThan(0);
  });
});


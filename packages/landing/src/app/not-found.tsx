export default function NotFound() {
  return (
    <main className="flex min-h-screen items-center justify-center">
      <div className="text-center">
        <h1 className="text-4xl font-bold">404</h1>
        <p className="text-base-content/60 mt-2">
          This page slid off the edge.
        </p>
        <a href="./" className="btn btn-primary mt-6">
          Back to OpenPad
        </a>
      </div>
    </main>
  );
}

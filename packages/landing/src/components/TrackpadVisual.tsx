export const TrackpadVisual = () => (
  <div className="rounded-box border-base-300 bg-base-200 relative mx-auto aspect-[1.64/1] w-full max-w-md border p-3">
    <div className="rounded-box border-base-300 bg-base-100 relative h-full w-full border">
      <div className="rounded-field bg-primary absolute inset-y-2 left-2 w-[14%]" />
      <div className="rounded-field bg-primary absolute inset-y-2 right-2 w-[14%]" />
      <div className="rounded-field bg-primary absolute inset-x-[18%] top-2 h-[12%]" />
      <div className="rounded-field bg-primary absolute inset-x-[18%] bottom-2 h-[12%]" />
      <span className="text-primary-content absolute top-1/2 left-[7%] -translate-x-1/2 -translate-y-1/2 text-[10px] font-bold tracking-wider">
        VOL
      </span>
      <span className="text-primary-content absolute top-1/2 right-[7%] translate-x-1/2 -translate-y-1/2 text-[10px] font-bold tracking-wider">
        VOL
      </span>
      <span className="text-primary-content absolute top-[7%] left-1/2 -translate-x-1/2 text-[10px] font-bold tracking-wider">
        BRI
      </span>
      <span className="text-primary-content absolute bottom-[7%] left-1/2 -translate-x-1/2 text-[10px] font-bold tracking-wider">
        BRI
      </span>
      <span className="text-base-content/40 absolute inset-0 flex items-center justify-center text-xs">
        slide the edges
      </span>
    </div>
  </div>
);

import type { ReactNode } from 'react';
import { AlertTriangle, RefreshCw, WifiOff } from 'lucide-react';

/** Loading: hatched placeholder lines that pulse. */
export function LoadingBlock({ label, rows = 3 }: { label: string; rows?: number }) {
  return (
    <div role="status" aria-busy="true" aria-live="polite" className="space-y-2.5 p-3.5">
      <p className="font-mono-tech text-xs font-bold uppercase tracking-wider text-[#0F4C81]">{label}</p>
      {Array.from({ length: rows }).map((_, i) => (
        <div key={i} className="flex animate-pulse items-center gap-3">
          <div className="hatch-blue h-12 w-14 shrink-0 border-2 border-dashed border-[#9CB6D0]" />
          <div className="flex-1 space-y-2">
            <div className="hatch-blue h-3.5 w-2/3 border border-dashed border-[#9CB6D0]" />
            <div className="hatch-blue h-3 w-full border border-dashed border-[#C5D6E6]" />
          </div>
        </div>
      ))}
    </div>
  );
}

/** Error: plain words, nothing lost, big Try again button. */
export function ErrorBlock({
  title,
  body,
  onRetry,
}: {
  title: string;
  body: string;
  onRetry: () => void;
}) {
  return (
    <div role="alert" className="m-3.5 border-2 border-[#C23B22] bg-[#FDECE9] p-3.5">
      <div className="flex items-start gap-2.5">
        <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0 text-[#962713]" aria-hidden="true" />
        <div>
          <p className="font-display text-base font-bold text-[#5E1608]">{title}</p>
          <p className="mt-0.5 text-sm font-medium leading-snug text-[#5E1608]">{body}</p>
        </div>
      </div>
      <button
        type="button"
        onClick={onRetry}
        className="mt-3 inline-flex min-h-[48px] w-full items-center justify-center gap-2 border-2 border-[#962713] bg-white px-4 text-base font-bold text-[#962713] transition hover:bg-[#FFF5F3] active:translate-y-[1px]"
      >
        <RefreshCw className="h-4 w-4 stroke-[2.5]" aria-hidden="true" />
        Try again
      </button>
    </div>
  );
}

/** Empty: dashed drawing frame with one clear sentence. */
export function EmptyBlock({
  icon,
  title,
  body,
}: {
  icon: ReactNode;
  title: string;
  body: string;
}) {
  return (
    <div className="m-3.5 border-2 border-dashed border-[#0F4C81]/55 bg-[#F4F8FC] p-5 text-center">
      <div className="mx-auto flex h-11 w-11 items-center justify-center border-2 border-[#0F4C81] bg-white text-[#0F4C81]">
        {icon}
      </div>
      <p className="mt-2.5 font-display text-base font-bold text-[#072642]">{title}</p>
      <p className="mx-auto mt-1 max-w-xs text-sm font-medium leading-snug text-[#435A70]">{body}</p>
    </div>
  );
}

/** Offline note: shown when we are showing a saved copy. */
export function OfflineNote({ text }: { text: string }) {
  return (
    <div
      role="status"
      className="flex items-start gap-2 border-b-2 border-[#7C3800]/40 bg-[#FFF5DE] px-3.5 py-2 text-sm font-semibold leading-snug text-[#5A2900]"
    >
      <WifiOff className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
      <span>{text}</span>
    </div>
  );
}

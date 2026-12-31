import { CalendarClock, CheckCircle2, ClipboardCheck, FolderOpen } from 'lucide-react';
import {
  BirDeadline,
  daysFromToday,
  formatPeso,
  monthDay,
  relativeDueLabel,
} from '../data/mockBookkeepingData';
import { ErrorBlock, LoadingBlock, OfflineNote } from './StateBlocks';

export type DataStatus = 'loading' | 'ready' | 'error';

interface StatusStripsProps {
  status: DataStatus;
  offline: boolean;
  deadlines: BirDeadline[];
  waitingCount: number;
  documentCount: number;
  /** Approve is owner-only: staff see the count but cannot navigate to Approve. */
  approveEnabled: boolean;
  onRetry: () => void;
  onExplain: (deadlineId: string) => void;
  onOpenApprove: () => void;
  onOpenFiles: () => void;
}

function ConfirmBadge({ status }: { status: BirDeadline['status'] }) {
  if (status === 'confirmed') {
    return (
      <span className="inline-flex shrink-0 items-center gap-1 border-2 border-[#0E7A4D] bg-[#E6F6EE] px-2 py-0.5 font-mono-tech text-[11px] font-bold uppercase tracking-wider text-[#095937]">
        <CheckCircle2 className="h-3.5 w-3.5" aria-hidden="true" />
        Confirmed
      </span>
    );
  }
  return (
    <span className="hatch-amber inline-flex shrink-0 items-center border-2 border-dashed border-[#D97706] px-2 py-0.5 font-mono-tech text-[11px] font-bold uppercase tracking-wider text-[#5A2900]">
      Unconfirmed
    </span>
  );
}

export function StatusStrips({
  status,
  offline,
  deadlines,
  waitingCount,
  documentCount,
  approveEnabled,
  onRetry,
  onExplain,
  onOpenApprove,
  onOpenFiles,
}: StatusStripsProps) {
  const loading = status === 'loading';
  const failed = status === 'error';

  return (
    <div className="space-y-3">
      {/* Next 3 deadlines */}
      <section aria-labelledby="deadlines-heading" className="arch-sheet bg-white" id="section-deadlines">
        <div className="flex items-center gap-2 border-b-2 border-[#0F4C81] bg-[#F4F8FC] px-3.5 py-2.5">
          <CalendarClock className="h-5 w-5 shrink-0 text-[#0F4C81]" aria-hidden="true" />
          <div>
            <p className="font-mono-tech text-[11px] font-bold uppercase tracking-widest text-[#0F4C81]">
              02 · Coming up
            </p>
            <h2 id="deadlines-heading" className="font-display text-base font-bold text-[#072642]">
              Next 3 deadlines
            </h2>
          </div>
        </div>
        {offline && !loading && !failed && <OfflineNote text="You are offline. Showing the last saved copy." />}

        {loading && <LoadingBlock label="Loading deadlines…" rows={3} />}
        {failed && (
          <ErrorBlock
            title="Could not load deadlines"
            body="Something went wrong on our side. Nothing was lost."
            onRetry={onRetry}
          />
        )}
        {status === 'ready' && (
          <ul className="divide-y-2 divide-[#D4E2EF]">
            {deadlines.map((d) => {
              const { month, day } = monthDay(d.dueISO);
              return (
                <li key={d.id}>
                  <button
                    type="button"
                    onClick={() => onExplain(d.id)}
                    data-deadline={d.formCode}
                    className="flex min-h-[72px] w-full items-stretch gap-3 px-3.5 py-3 text-left transition hover:bg-[#F4F8FC] active:bg-[#EDF4FB]"
                  >
                    <div className="flex w-[54px] shrink-0 flex-col items-center justify-center border-2 border-[#0F4C81] bg-[#EDF5FC] py-1 text-[#0F4C81]">
                      <span className="font-mono-tech text-[11px] font-bold uppercase">{month}</span>
                      <span className="font-display text-xl font-bold leading-none">{day}</span>
                    </div>
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center justify-between gap-2">
                        <span className="font-display text-base font-bold text-[#072642]">Form {d.formCode}</span>
                        <ConfirmBadge status={d.status} />
                      </div>
                      <p className="text-sm font-medium leading-snug text-[#072642]">{d.plain}</p>
                      <p className="mt-0.5 font-mono-tech text-xs font-semibold text-[#435A70]">
                        {d.estimatedCentavos !== null && (
                          <>
                            Est. <span className="peso-num text-[#072642]">{formatPeso(d.estimatedCentavos)}</span> ·{' '}
                          </>
                        )}
                        {relativeDueLabel(daysFromToday(d.dueISO))}
                      </p>
                    </div>
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </section>

      {/* Pending summary badges */}
      <section aria-label="What is waiting" className="grid grid-cols-2 gap-3">
        <button
          type="button"
          onClick={approveEnabled ? onOpenApprove : undefined}
          disabled={!approveEnabled}
          data-badge="waiting"
          className="arch-sheet flex min-h-[88px] flex-col justify-between bg-white p-3 text-left transition hover:bg-[#F4F8FC] active:translate-y-[1px] disabled:cursor-default disabled:hover:bg-white"
        >
          <span className="flex items-center gap-2">
            <ClipboardCheck className="h-5 w-5 shrink-0 text-[#D97706]" aria-hidden="true" />
            {loading ? (
              <span className="hatch-blue h-7 w-8 animate-pulse border border-dashed border-[#9CB6D0]" />
            ) : (
              <span className="peso-num text-[30px] font-bold leading-none text-[#072642]">
                {failed ? '–' : waitingCount}
              </span>
            )}
          </span>
          <span className="mt-1.5 text-sm font-bold leading-tight text-[#0F4C81]">
            Waiting for Owner Approval
          </span>
        </button>

        <button
          type="button"
          onClick={onOpenFiles}
          data-badge="documents"
          className="arch-sheet flex min-h-[88px] flex-col justify-between bg-white p-3 text-left transition hover:bg-[#F4F8FC] active:translate-y-[1px]"
        >
          <span className="flex items-center gap-2">
            <FolderOpen className="h-5 w-5 shrink-0 text-[#0E7A4D]" aria-hidden="true" />
            {loading ? (
              <span className="hatch-blue h-7 w-8 animate-pulse border border-dashed border-[#9CB6D0]" />
            ) : (
              <span className="peso-num text-[30px] font-bold leading-none text-[#072642]">
                {failed ? '–' : documentCount}
              </span>
            )}
          </span>
          <span className="mt-1.5 text-sm font-bold leading-tight text-[#0F4C81]">Documents Ready</span>
        </button>
      </section>
    </div>
  );
}

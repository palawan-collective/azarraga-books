import { CheckCircle2, ClipboardCheck, Lock } from 'lucide-react';
import { DraftEntry, formatPeso, Role } from '../data/mockBookkeepingData';
import { DraftCard, DraftHandlers } from './DraftCard';
import { EmptyBlock, ErrorBlock, LoadingBlock, OfflineNote } from './StateBlocks';
import type { DataStatus } from './StatusStrips';

interface ApprovalsViewProps {
  role: Role;
  status: DataStatus;
  offline: boolean;
  waiting: DraftEntry[];
  approved: DraftEntry[];
  onRetry: () => void;
  onBackToChat: () => void;
  draftHandlers: DraftHandlers;
}

export function ApprovalsView({
  role,
  status,
  offline,
  waiting,
  approved,
  onRetry,
  onBackToChat,
  draftHandlers,
}: ApprovalsViewProps) {
  const isOwner = role === 'owner';
  const total = waiting.reduce((sum, d) => sum + d.totalAmountCentavos, 0);

  return (
    <section id="section-approvals" aria-labelledby="approve-heading" className="arch-sheet arch-corners bg-white">
      <div className="flex items-center justify-between gap-2 bg-[#0F4C81] px-3.5 py-2.5 text-white">
        <div className="flex items-center gap-2.5">
          <ClipboardCheck className="h-5 w-5 text-[#9ED4FA]" aria-hidden="true" />
          <div>
            <p className="font-mono-tech text-[11px] font-bold uppercase tracking-widest text-[#9ED4FA]">
              03 · Approve
            </p>
            <h2 id="approve-heading" className="font-display text-lg font-bold leading-tight">
              Waiting for Owner Approval
            </h2>
          </div>
        </div>
        <span className="border border-white/40 bg-white/10 px-2 py-1 font-mono-tech text-xs font-bold">
          {waiting.length}
        </span>
      </div>

      {/* Not-allowed state for staff */}
      {!isOwner && (
        <div
          role="note"
          data-testid="staff-approve-note"
          className="hatch-blue flex items-start gap-2.5 border-b-2 border-[#435A70] px-3.5 py-3"
        >
          <Lock className="mt-0.5 h-5 w-5 shrink-0 text-[#072642]" aria-hidden="true" />
          <div>
            <p className="font-display text-base font-bold text-[#072642]">Only the owner can approve</p>
            <p className="text-sm font-medium leading-snug text-[#072642]">
              You can see what is waiting. The owner will check each one.
            </p>
          </div>
        </div>
      )}

      {offline && status === 'ready' && <OfflineNote text="You are offline. Showing the last saved copy." />}

      {status === 'loading' && <LoadingBlock label="Loading drafts…" rows={2} />}
      {status === 'error' && (
        <ErrorBlock
          title="Could not load the waiting list"
          body="Something went wrong on our side. Nothing was lost."
          onRetry={onRetry}
        />
      )}

      {status === 'ready' && (
        <div className="p-3">
          {waiting.length === 0 ? (
            <EmptyBlock
              icon={<CheckCircle2 className="h-6 w-6" aria-hidden="true" />}
              title="Nothing is waiting"
              body="When staff send a draft for approval, it shows up here."
            />
          ) : (
            <>
              <p className="mb-2.5 font-mono-tech text-xs font-semibold text-[#435A70]">
                Together: <span className="peso-num font-bold text-[#072642]">{formatPeso(total)}</span>
              </p>
              <div className="space-y-3">
                {waiting.map((d) => (
                  <DraftCard key={d.id} draft={d} role={role} mode="queue" {...draftHandlers} />
                ))}
              </div>
            </>
          )}

          {approved.length > 0 && (
            <div className="mt-4 border-t-2 border-[#D4E2EF] pt-3">
              <p className="font-mono-tech text-xs font-bold uppercase tracking-wider text-[#095937]">
                Approved today ({approved.length})
              </p>
              <ul className="mt-2 space-y-1.5">
                {approved.map((d) => (
                  <li
                    key={d.id}
                    className="flex items-center justify-between gap-3 border border-[#0E7A4D]/50 bg-[#F2FBF6] px-3 py-2"
                  >
                    <span className="flex min-w-0 items-center gap-1.5 text-sm font-semibold text-[#072642]">
                      <CheckCircle2 className="h-4 w-4 shrink-0 text-[#0E7A4D]" aria-hidden="true" />
                      <span className="truncate">{d.partyName}</span>
                    </span>
                    <span className="peso-num shrink-0 text-sm font-bold text-[#095937]">
                      {formatPeso(d.totalAmountCentavos)}
                    </span>
                  </li>
                ))}
              </ul>
            </div>
          )}

          <button
            type="button"
            onClick={onBackToChat}
            className="mt-4 min-h-[52px] w-full border-2 border-[#0F4C81] bg-white px-4 text-base font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB]"
          >
            Back to chat
          </button>
        </div>
      )}
    </section>
  );
}

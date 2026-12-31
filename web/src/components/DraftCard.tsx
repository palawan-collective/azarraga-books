import type { ReactNode } from 'react';
import {
  AlertTriangle,
  ArrowDownLeft,
  ArrowUpRight,
  Check,
  CheckCircle2,
  Clock,
  Copy,
  FileText,
  Lock,
  Pencil,
  RotateCcw,
  Send,
  Undo2,
  X,
} from 'lucide-react';
import {
  CheckField,
  DraftEntry,
  formatPeso,
  getSendBlockers,
  Role,
} from '../data/mockBookkeepingData';

export interface DraftHandlers {
  onEdit: (draft: DraftEntry) => void;
  onSendForApproval: (id: string) => void;
  onApprove: (id: string) => void;
  onReturn: (id: string) => void;
  onConfirmChecked: (id: string) => void;
  onKeepDuplicate: (id: string) => void;
  onDiscard: (id: string) => void;
  onRestore: (id: string) => void;
  onOpenApproveTab: () => void;
}

interface DraftCardProps extends DraftHandlers {
  draft: DraftEntry;
  role: Role;
  /** chat = inside the conversation. queue = inside the Approve tab. */
  mode: 'chat' | 'queue';
}

const KIND_META = {
  sale: {
    label: 'SALE DRAFT',
    partyLabel: 'Customer',
    topBar: 'bg-[#0E7A4D]',
    badge: 'bg-[#E6F6EE] text-[#095937] border-[#0E7A4D]',
    amount: 'text-[#095937]',
    Icon: ArrowUpRight,
  },
  expense: {
    label: 'EXPENSE DRAFT',
    partyLabel: 'Supplier',
    topBar: 'bg-[#C23B22]',
    badge: 'bg-[#FDECE9] text-[#962713] border-[#C23B22]',
    amount: 'text-[#962713]',
    Icon: ArrowDownLeft,
  },
  quote: {
    label: 'QUOTE DRAFT',
    partyLabel: 'Client',
    topBar: 'bg-[#0089B8]',
    badge: 'bg-[#E3F4FA] text-[#005A7A] border-[#0089B8]',
    amount: 'text-[#005A7A]',
    Icon: FileText,
  },
} as const;

const STATUS_TEXT: Record<DraftEntry['status'], string> = {
  draft: 'DRAFT',
  returned: 'SENT BACK BY OWNER',
  pending_approval: 'WAITING FOR OWNER',
  approved: 'APPROVED',
  discarded: 'DISCARDED',
};

function Field({
  label,
  children,
  flag,
  wide,
}: {
  label: string;
  children: ReactNode;
  flag?: boolean;
  wide?: boolean;
}) {
  return (
    <div
      className={`${wide ? 'col-span-2' : ''} border-t border-[#D4E2EF] pt-1.5 ${
        flag ? 'bg-[#FFF5DE] px-1.5 pb-1.5 ring-2 ring-inset ring-[#D97706]' : ''
      }`}
    >
      <dt className="flex items-center gap-1.5 font-mono-tech text-[11px] font-semibold uppercase tracking-wider text-[#435A70]">
        {label}
        {flag && <span className="bg-[#7C3800] px-1 text-[10px] font-bold text-white">CHECK</span>}
      </dt>
      <dd className="mt-0.5 text-sm font-semibold leading-snug text-[#072642]">{children}</dd>
    </div>
  );
}

export function DraftCard(props: DraftCardProps) {
  const { draft, role, mode } = props;
  const meta = KIND_META[draft.kind];
  const Icon = meta.Icon;
  const isOwner = role === 'owner';
  const blockers = getSendBlockers(draft);
  const needsCheck = blockers.includes('check_values');
  const dupOpen = blockers.includes('duplicate');
  const open = draft.status === 'draft' || draft.status === 'returned';
  const pending = draft.status === 'pending_approval';
  const flagged = (f: CheckField) => needsCheck && draft.uncertainFields.includes(f);

  // Discarded drafts collapse into one small row with Undo.
  if (draft.status === 'discarded') {
    return (
      <div className="flex items-center justify-between gap-3 border-2 border-dashed border-[#9CB6D0] bg-[#F4F8FC] px-3.5 py-2.5">
        <p className="text-sm font-semibold text-[#435A70]">
          Draft discarded: {draft.partyName} · {formatPeso(draft.totalAmountCentavos)}
        </p>
        <button
          type="button"
          onClick={() => props.onRestore(draft.id)}
          className="inline-flex min-h-[44px] shrink-0 items-center gap-1.5 border-2 border-[#0F4C81] bg-white px-3 text-sm font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB]"
        >
          <Undo2 className="h-4 w-4" aria-hidden="true" />
          Undo
        </button>
      </div>
    );
  }

  const statusTone =
    draft.status === 'approved'
      ? 'border-[#0E7A4D] bg-[#E6F6EE] text-[#095937]'
      : pending
      ? 'border-[#D97706] bg-[#FFF5DE] text-[#5A2900]'
      : draft.status === 'returned'
      ? 'border-[#C23B22] bg-[#FDECE9] text-[#962713]'
      : 'border-[#0F4C81]/50 bg-white text-[#0F4C81]';

  return (
    <article
      className={`relative border-2 bg-white ${
        draft.status === 'approved' ? 'border-[#0E7A4D]' : 'border-[#0F4C81]'
      }`}
      aria-label={`${meta.label} for ${draft.partyName}`}
      data-draft-id={draft.id}
      data-status={draft.status}
    >
      <div className={`h-1.5 w-full ${draft.status === 'approved' ? 'bg-[#0E7A4D]' : meta.topBar}`} />

      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#C5D6E6] bg-[#F4F8FC] px-3 py-2">
        <div className="flex flex-wrap items-center gap-2">
          <span
            className={`inline-flex items-center gap-1.5 border px-2 py-1 font-mono-tech text-xs font-bold tracking-wider ${meta.badge}`}
          >
            <Icon className="h-3.5 w-3.5 stroke-[2.5]" aria-hidden="true" />
            {meta.label}
          </span>
          <span className="font-mono-tech text-xs font-semibold text-[#0F4C81]">{draft.id}</span>
        </div>
        <span
          className={`inline-flex items-center gap-1 border px-2 py-1 font-mono-tech text-[11px] font-bold tracking-wide ${statusTone}`}
        >
          {pending && <Clock className="h-3.5 w-3.5" aria-hidden="true" />}
          {draft.status === 'approved' && <CheckCircle2 className="h-3.5 w-3.5" aria-hidden="true" />}
          {STATUS_TEXT[draft.status]}
        </span>
      </div>

      {/* Low-confidence banner */}
      {open && draft.confidence === 'low' && (
        <div
          role="alert"
          className={`hatch-amber border-b-2 px-3 py-2.5 ${
            needsCheck ? 'border-[#D97706]' : 'border-[#0E7A4D] bg-[#E6F6EE]'
          }`}
        >
          {needsCheck ? (
            <>
              <p className="flex items-center gap-1.5 text-sm font-bold text-[#5A2900]">
                <AlertTriangle className="h-4 w-4 shrink-0" aria-hidden="true" />
                Please check the yellow values
              </p>
              {draft.confidenceNote && (
                <p className="mt-1 text-sm font-medium leading-snug text-[#3D1C00]">{draft.confidenceNote}</p>
              )}
              <button
                type="button"
                onClick={() => props.onConfirmChecked(draft.id)}
                className="mt-2.5 inline-flex min-h-[48px] w-full items-center justify-center gap-2 border-2 border-[#7C3800] bg-white px-3 text-sm font-bold text-[#5A2900] transition hover:bg-[#FFF5DE] active:translate-y-[1px]"
              >
                <Check className="h-4 w-4 stroke-[2.6]" aria-hidden="true" />
                I checked. These values are right
              </button>
              <p className="mt-1.5 text-xs font-semibold text-[#5A2900]">Or tap Edit to fix them.</p>
            </>
          ) : (
            <p className="flex items-center gap-1.5 text-sm font-bold text-[#095937]">
              <CheckCircle2 className="h-4 w-4 shrink-0" aria-hidden="true" />
              You checked the values.
            </p>
          )}
        </div>
      )}

      {/* Possible-duplicate banner */}
      {open && draft.duplicate && (
        <div
          role="alert"
          className={`border-b-2 px-3 py-2.5 ${
            dupOpen ? 'border-[#C23B22] bg-[#FDECE9]' : 'border-[#0E7A4D] bg-[#E6F6EE]'
          }`}
        >
          {dupOpen ? (
            <>
              <p className="flex items-center gap-1.5 text-sm font-bold text-[#5E1608]">
                <Copy className="h-4 w-4 shrink-0" aria-hidden="true" />
                Possible duplicate
              </p>
              <p className="mt-1 text-sm font-medium leading-snug text-[#3A0E05]">
                We already recorded <strong>{draft.duplicate.matchLabel}</strong> on {draft.duplicate.matchDate} for{' '}
                <strong>{formatPeso(draft.duplicate.matchCentavos)}</strong>.
              </p>
              <div className="mt-2.5 grid grid-cols-2 gap-2">
                <button
                  type="button"
                  onClick={() => props.onKeepDuplicate(draft.id)}
                  className="min-h-[52px] border-2 border-[#0F4C81] bg-white px-2 text-sm font-bold leading-tight text-[#0F4C81] transition hover:bg-[#EDF4FB] active:translate-y-[1px]"
                >
                  It is different. Keep it
                </button>
                <button
                  type="button"
                  onClick={() => props.onDiscard(draft.id)}
                  className="inline-flex min-h-[52px] items-center justify-center gap-1.5 border-2 border-[#962713] bg-white px-2 text-sm font-bold leading-tight text-[#962713] transition hover:bg-[#FFF5F3] active:translate-y-[1px]"
                >
                  <X className="h-4 w-4 shrink-0" aria-hidden="true" />
                  Discard draft
                </button>
              </div>
            </>
          ) : (
            <p className="flex items-center gap-1.5 text-sm font-bold text-[#095937]">
              <CheckCircle2 className="h-4 w-4 shrink-0" aria-hidden="true" />
              You said this is not a duplicate.
            </p>
          )}
        </div>
      )}

      {/* Values */}
      <div className="px-3 pb-3 pt-3">
        <div className="flex items-start justify-between gap-3 border-b border-dashed border-[#9CB6D0] pb-2.5">
          <div
            className={`min-w-0 flex-1 ${
              flagged('partyName') ? 'bg-[#FFF5DE] px-1.5 py-1 ring-2 ring-inset ring-[#D97706]' : ''
            }`}
          >
            <p className="font-mono-tech text-[11px] font-semibold uppercase tracking-wider text-[#435A70]">
              {meta.partyLabel}
              {flagged('partyName') && (
                <span className="ml-1.5 bg-[#7C3800] px-1 text-[10px] font-bold text-white">CHECK</span>
              )}
            </p>
            <p className="font-display text-lg font-bold leading-snug text-[#072642]">{draft.partyName}</p>
            <p className="font-mono-tech text-xs text-[#435A70]">TIN: {draft.partyTin}</p>
          </div>
          <div
            className={`shrink-0 text-right ${
              flagged('totalAmountCentavos') ? 'bg-[#FFF5DE] px-1.5 py-1 ring-2 ring-inset ring-[#D97706]' : ''
            }`}
          >
            <p className="font-mono-tech text-[11px] font-semibold uppercase tracking-wider text-[#435A70]">
              {draft.kind === 'quote' ? 'Quote total' : 'Total'}
              {flagged('totalAmountCentavos') && (
                <span className="ml-1.5 bg-[#7C3800] px-1 text-[10px] font-bold text-white">CHECK</span>
              )}
            </p>
            <p className={`peso-num text-[23px] font-bold leading-tight ${meta.amount}`}>
              {formatPeso(draft.totalAmountCentavos)}
            </p>
          </div>
        </div>

        {draft.receiptPhotoLabel && (
          <p className="mt-2 border border-[#0089B8]/50 bg-[#EDF8FC] px-2.5 py-1.5 text-xs font-semibold text-[#072642]">
            From your photo: <span className="font-mono-tech text-[#0F4C81]">{draft.receiptPhotoLabel}</span>
          </p>
        )}

        <dl className="mt-2.5 grid grid-cols-2 gap-x-3 gap-y-2">
          <Field label="What" wide>
            {draft.itemDescription}
          </Field>
          <Field label="Qty × price">
            <span className="peso-num">
              {draft.quantity} {draft.unitLabel} × {formatPeso(draft.unitPriceCentavos)}
            </span>
          </Field>
          <Field label="Date" flag={flagged('date')}>
            {draft.date}
          </Field>
          <Field label="Before VAT">
            <span className="peso-num">{formatPeso(draft.netAmountCentavos)}</span>
          </Field>
          <Field label={draft.taxLabel}>
            <span className="peso-num text-[#0F4C81]">{formatPeso(draft.taxAmountCentavos)}</span>
          </Field>
          <Field label="Paid by">{draft.paymentMethod}</Field>
          <Field label="Reference">{draft.referenceNo}</Field>
          <Field label="Goes in the books as" wide>
            <span className="text-[#0F4C81]">{draft.birCategory}</span>
          </Field>
        </dl>

        <p className="mt-2.5 border-l-4 border-[#0F4C81] bg-[#F2F7FC] px-3 py-2 text-[13px] font-medium leading-snug text-[#072642]">
          <span className="font-bold text-[#0F4C81]">Note: </span>
          {draft.plainEnglishNote}
        </p>

        {(mode === 'queue' || pending) && (
          <p className="mt-2 font-mono-tech text-xs text-[#435A70]">
            Sent by {draft.submittedBy} · {draft.submittedAt}
          </p>
        )}

        {/* ── Actions ── */}
        {open && (
          <div className="mt-3 space-y-2">
            <div className="grid grid-cols-2 gap-2">
              <button
                type="button"
                data-action="edit"
                onClick={() => props.onEdit(draft)}
                className="inline-flex min-h-[52px] items-center justify-center gap-2 border-2 border-[#0F4C81] bg-white px-3 text-base font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB] active:translate-y-[1px]"
              >
                <Pencil className="h-4 w-4 stroke-[2.4]" aria-hidden="true" />
                Edit
              </button>
              <button
                type="button"
                data-action="send"
                disabled={blockers.length > 0}
                onClick={() => props.onSendForApproval(draft.id)}
                className="inline-flex min-h-[52px] items-center justify-center gap-2 border-2 border-[#0F4C81] bg-[#0F4C81] px-2 text-base font-bold leading-tight text-white shadow-[0_2px_0_#072642] transition hover:bg-[#0A3861] active:translate-y-[1px] disabled:cursor-not-allowed disabled:border-[#8CA9C6] disabled:bg-[#8CA9C6] disabled:shadow-none"
              >
                <Send className="h-4 w-4 shrink-0 stroke-[2.4]" aria-hidden="true" />
                Send for approval
              </button>
            </div>

            {blockers.length > 0 && (
              <p className="text-xs font-semibold text-[#5A2900]">
                {needsCheck
                  ? 'Check the yellow values first, then you can send it.'
                  : 'Decide about the possible duplicate first, then you can send it.'}
              </p>
            )}

            {isOwner ? (
              <button
                type="button"
                data-action="approve"
                disabled={blockers.length > 0}
                onClick={() => props.onApprove(draft.id)}
                className="inline-flex min-h-[52px] w-full items-center justify-center gap-2 border-2 border-[#0E7A4D] bg-[#0E7A4D] px-4 text-base font-bold text-white shadow-[0_2px_0_#07452B] transition hover:bg-[#0A623D] active:translate-y-[1px] disabled:cursor-not-allowed disabled:border-[#8CB3A0] disabled:bg-[#8CB3A0] disabled:shadow-none"
              >
                <Check className="h-5 w-5 stroke-[2.6]" aria-hidden="true" />
                Approve
              </button>
            ) : (
              <p className="flex items-center gap-1.5 text-xs font-semibold text-[#435A70]">
                <Lock className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                Only the owner can approve. Send it and the owner will check it.
              </p>
            )}
          </div>
        )}

        {pending && (
          <div className="mt-3 space-y-2">
            {isOwner ? (
              <div className="grid grid-cols-2 gap-2">
                <button
                  type="button"
                  data-action="approve"
                  onClick={() => props.onApprove(draft.id)}
                  className={`inline-flex min-h-[52px] items-center justify-center gap-2 border-2 border-[#0E7A4D] bg-[#0E7A4D] px-4 text-base font-bold text-white shadow-[0_2px_0_#07452B] transition hover:bg-[#0A623D] active:translate-y-[1px] ${
                    mode === 'queue' ? 'col-span-2' : ''
                  }`}
                >
                  <Check className="h-5 w-5 stroke-[2.6]" aria-hidden="true" />
                  Approve
                </button>
                <button
                  type="button"
                  data-action="edit"
                  onClick={() => props.onEdit(draft)}
                  className="inline-flex min-h-[52px] items-center justify-center gap-2 border-2 border-[#0F4C81] bg-white px-3 text-base font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB] active:translate-y-[1px]"
                >
                  <Pencil className="h-4 w-4 stroke-[2.4]" aria-hidden="true" />
                  Edit
                </button>
                {mode === 'queue' && (
                  <button
                    type="button"
                    data-action="return"
                    onClick={() => props.onReturn(draft.id)}
                    className="inline-flex min-h-[52px] items-center justify-center gap-2 border-2 border-[#962713] bg-white px-3 text-base font-bold text-[#962713] transition hover:bg-[#FFF5F3] active:translate-y-[1px]"
                  >
                    <RotateCcw className="h-4 w-4 stroke-[2.4]" aria-hidden="true" />
                    Send back
                  </button>
                )}
              </div>
            ) : (
              <>
                <p className="flex items-center gap-1.5 border-2 border-dashed border-[#9CB6D0] bg-[#F4F8FC] px-3 py-2 text-sm font-semibold text-[#435A70]">
                  <Lock className="h-4 w-4 shrink-0" aria-hidden="true" />
                  Sent. Only the owner can approve it.
                </p>
                {mode === 'chat' && (
                  <button
                    type="button"
                    onClick={props.onOpenApproveTab}
                    className="min-h-[48px] w-full border-2 border-[#0F4C81] bg-white px-3 text-sm font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB]"
                  >
                    See what is waiting
                  </button>
                )}
              </>
            )}
          </div>
        )}

        {draft.status === 'approved' && (
          <p className="mt-3 flex items-center gap-1.5 border-2 border-[#0E7A4D] bg-[#E6F6EE] px-3 py-2 text-sm font-bold text-[#095937]">
            <CheckCircle2 className="h-4 w-4 shrink-0" aria-hidden="true" />
            Approved by the owner.
          </p>
        )}
      </div>
    </article>
  );
}

import React, { useEffect, useState } from 'react';
import { Save, X } from 'lucide-react';
import {
  BOOK_CATEGORIES,
  DraftEntry,
  DraftKind,
  FAKE_PAYMENT_METHODS,
  formatPeso,
  recalculateDraftAmounts,
  TAX_LABEL,
} from '../data/mockBookkeepingData';

/** Peso text from the number input → whole centavos (integer). Input parsing only. */
function pesoToCentavos(value: string): number {
  const n = Number(value);
  return Number.isFinite(n) ? Math.round(n * 100) : 0;
}

interface EditDraftModalProps {
  draft: DraftEntry | null;
  onClose: () => void;
  onSave: (updated: DraftEntry) => void;
}

export const EditDraftModal: React.FC<EditDraftModalProps> = ({
  draft,
  onClose,
  onSave,
}) => {
  const [form, setForm] = useState<DraftEntry | null>(draft);

  useEffect(() => {
    setForm(draft);
  }, [draft]);

  useEffect(() => {
    if (!draft) return;
    const handleKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', handleKey);
    return () => window.removeEventListener('keydown', handleKey);
  }, [draft, onClose]);

  if (!form) return null;

  const handleKindChange = (newKind: DraftKind) => {
    const updatedTaxLabel = TAX_LABEL[newKind];
    const updatedCategory = BOOK_CATEGORIES[newKind][0];
    const updatedNote =
      newKind === 'sale'
        ? 'Changed to a Sale Draft. It counts as a sale once the owner approves.'
        : newKind === 'expense'
        ? 'Changed to an Expense Draft. Keep the paper receipt from the supplier.'
        : 'Changed to a Quote Draft. A quote is not a sale yet.';

    setForm((prev) => {
      if (!prev) return null;
      const next: DraftEntry = {
        ...prev,
        kind: newKind,
        taxLabel: updatedTaxLabel,
        birCategory: updatedCategory,
        plainEnglishNote: updatedNote,
      };
      return {
        ...next,
        ...recalculateDraftAmounts(next, next.quantity, next.unitPriceCentavos),
      };
    });
  };

  const handleQtyOrPriceChange = (qty: number, unitPriceCentavos: number) => {
    setForm((prev) => {
      if (!prev) return null;
      return {
        ...prev,
        ...recalculateDraftAmounts(prev, qty, unitPriceCentavos),
      };
    });
  };

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!form) return;
    onSave(form);
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-end justify-center bg-[#072642]/70 p-0 backdrop-blur-[2px] sm:items-center sm:p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="edit-draft-title"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="arch-sheet arch-corners flex max-h-[92vh] w-full max-w-xl flex-col bg-white">
        {/* Sticky Header */}
        <div className="flex items-center justify-between border-b-2 border-[#0F4C81] bg-[#0F4C81] px-4 py-3 text-white">
          <div>
            <p className="font-mono-tech text-[11px] font-semibold uppercase tracking-widest text-[#9ED4FA]">
              Edit Draft Ticket · {form.id}
            </p>
            <h2 id="edit-draft-title" className="font-display text-lg font-bold">
              Update Values &amp; Peso Amounts
            </h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close edit draft sheet"
            className="inline-flex h-11 w-11 items-center justify-center border border-white/40 bg-white/10 text-white transition hover:bg-white/20"
          >
            <X className="h-6 w-6" />
          </button>
        </div>

        {/* Form with Scrollable Fields + Pinned Action Footer */}
        <form onSubmit={handleSubmit} className="flex min-h-0 flex-1 flex-col">
          <div className="flex-1 overflow-y-auto px-4 py-4 space-y-4">
          {/* Draft Type Switcher */}
          <div>
            <label className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#0F4C81]">
              Entry Type
            </label>
            <div className="mt-1.5 grid grid-cols-3 gap-2">
              {(['sale', 'expense', 'quote'] as DraftKind[]).map((k) => {
                const active = form.kind === k;
                return (
                  <button
                    key={k}
                    type="button"
                    onClick={() => handleKindChange(k)}
                    className={`min-h-[48px] border-2 px-3 py-2 text-sm font-bold uppercase tracking-wide transition ${
                      active
                        ? 'border-[#0F4C81] bg-[#0F4C81] text-white'
                        : 'border-[#9CB6D0] bg-white text-[#072642] hover:bg-[#EDF4FB]'
                    }`}
                  >
                    {k}
                  </button>
                );
              })}
            </div>
          </div>

          {/* Live Calculated Peso Summary Strip */}
          <div className="grid grid-cols-3 gap-2 border-2 border-[#0F4C81]/30 bg-[#F2F7FC] p-3">
            <div>
              <p className="font-mono-tech text-[10px] font-bold uppercase text-[#435A70]">
                Net (No VAT)
              </p>
              <p className="peso-num text-sm font-bold text-[#072642]">
                {formatPeso(form.netAmountCentavos)}
              </p>
            </div>
            <div>
              <p className="font-mono-tech text-[10px] font-bold uppercase text-[#435A70]">
                12% VAT
              </p>
              <p className="peso-num text-sm font-bold text-[#0F4C81]">
                {formatPeso(form.taxAmountCentavos)}
              </p>
            </div>
            <div>
              <p className="font-mono-tech text-[10px] font-bold uppercase text-[#435A70]">
                Total (PHP)
              </p>
              <p className="peso-num text-base font-bold text-[#095937]">
                {formatPeso(form.totalAmountCentavos)}
              </p>
            </div>
          </div>

          {/* Party Name & TIN */}
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div>
              <label
                htmlFor="edit-party-name"
                className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
              >
                {form.kind === 'expense' ? 'Supplier Name' : 'Customer / Client Name'}
              </label>
              <input
                id="edit-party-name"
                type="text"
                required
                value={form.partyName}
                onChange={(e) => setForm({ ...form, partyName: e.target.value })}
                className="mt-1 min-h-[48px] w-full border-2 border-[#8CA9C6] bg-white px-3 text-base font-semibold text-[#072642] focus:border-[#0F4C81]"
              />
            </div>
            <div>
              <label
                htmlFor="edit-party-tin"
                className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
              >
                TIN (Optional / Sample)
              </label>
              <input
                id="edit-party-tin"
                type="text"
                value={form.partyTin}
                onChange={(e) => setForm({ ...form, partyTin: e.target.value })}
                className="mt-1 min-h-[48px] w-full border-2 border-[#8CA9C6] bg-white px-3 font-mono-tech text-sm font-medium text-[#072642] focus:border-[#0F4C81]"
              />
            </div>
          </div>

          {/* Description */}
          <div>
            <label
              htmlFor="edit-description"
              className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
            >
              Item / Job Description
            </label>
            <textarea
              id="edit-description"
              rows={2}
              required
              value={form.itemDescription}
              onChange={(e) => setForm({ ...form, itemDescription: e.target.value })}
              className="mt-1 w-full border-2 border-[#8CA9C6] bg-white px-3 py-2 text-base font-medium text-[#072642] focus:border-[#0F4C81]"
            />
          </div>

          {/* Quantity, Unit, Unit Price */}
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
            <div>
              <label
                htmlFor="edit-qty"
                className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
              >
                Quantity
              </label>
              <input
                id="edit-qty"
                type="number"
                min={1}
                step="any"
                required
                value={form.quantity}
                onChange={(e) =>
                  handleQtyOrPriceChange(parseFloat(e.target.value) || 1, form.unitPriceCentavos)
                }
                className="peso-num mt-1 min-h-[48px] w-full border-2 border-[#8CA9C6] bg-white px-3 text-base font-bold text-[#072642] focus:border-[#0F4C81]"
              />
            </div>
            <div>
              <label
                htmlFor="edit-unit"
                className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
              >
                Unit
              </label>
              <input
                id="edit-unit"
                type="text"
                value={form.unitLabel}
                onChange={(e) => setForm({ ...form, unitLabel: e.target.value })}
                className="mt-1 min-h-[48px] w-full border-2 border-[#8CA9C6] bg-white px-3 text-base font-medium text-[#072642] focus:border-[#0F4C81]"
              />
            </div>
            <div>
              <label
                htmlFor="edit-unit-price"
                className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
              >
                Unit Price (₱)
              </label>
              <input
                id="edit-unit-price"
                type="number"
                min={0}
                step="0.01"
                required
                value={form.unitPriceCentavos / 100}
                onChange={(e) =>
                  handleQtyOrPriceChange(form.quantity, pesoToCentavos(e.target.value))
                }
                className="peso-num mt-1 min-h-[48px] w-full border-2 border-[#8CA9C6] bg-white px-3 text-base font-bold text-[#072642] focus:border-[#0F4C81]"
              />
            </div>
          </div>

          {/* Date, Payment Method, Reference # */}
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
            <div>
              <label
                htmlFor="edit-date"
                className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
              >
                Date
              </label>
              <input
                id="edit-date"
                type="text"
                value={form.date}
                onChange={(e) => setForm({ ...form, date: e.target.value })}
                className="mt-1 min-h-[48px] w-full border-2 border-[#8CA9C6] bg-white px-3 font-mono-tech text-sm font-semibold text-[#072642] focus:border-[#0F4C81]"
              />
            </div>
            <div>
              <label
                htmlFor="edit-payment"
                className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
              >
                Payment / Terms
              </label>
              <select
                id="edit-payment"
                value={form.paymentMethod}
                onChange={(e) => setForm({ ...form, paymentMethod: e.target.value })}
                className="mt-1 min-h-[48px] w-full border-2 border-[#8CA9C6] bg-white px-3 text-sm font-semibold text-[#072642] focus:border-[#0F4C81]"
              >
                {(FAKE_PAYMENT_METHODS.includes(form.paymentMethod)
                  ? FAKE_PAYMENT_METHODS
                  : [form.paymentMethod, ...FAKE_PAYMENT_METHODS]
                ).map((pm) => (
                  <option key={pm} value={pm}>
                    {pm}
                  </option>
                ))}
              </select>
            </div>
            <div>
              <label
                htmlFor="edit-ref"
                className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
              >
                Reference
              </label>
              <input
                id="edit-ref"
                type="text"
                value={form.referenceNo}
                onChange={(e) => setForm({ ...form, referenceNo: e.target.value })}
                className="mt-1 min-h-[48px] w-full border-2 border-[#8CA9C6] bg-white px-3 font-mono-tech text-sm font-semibold text-[#072642] focus:border-[#0F4C81]"
              />
            </div>
          </div>

          {/* BIR Category */}
          <div>
            <label
              htmlFor="edit-category"
              className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
            >
              BIR Book Category (Plain English)
            </label>
            <select
              id="edit-category"
              value={form.birCategory}
              onChange={(e) => setForm({ ...form, birCategory: e.target.value })}
              className="mt-1 min-h-[48px] w-full border-2 border-[#8CA9C6] bg-white px-3 text-sm font-semibold text-[#072642] focus:border-[#0F4C81]"
            >
              {(BOOK_CATEGORIES[form.kind].includes(form.birCategory)
                ? BOOK_CATEGORIES[form.kind]
                : [form.birCategory, ...BOOK_CATEGORIES[form.kind]]
              ).map((cat) => (
                <option key={cat} value={cat}>
                  {cat}
                </option>
              ))}
            </select>
          </div>

          {/* Plain-English Note */}
          <div>
            <label
              htmlFor="edit-note"
              className="block font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]"
            >
              Shop Note
            </label>
            <textarea
              id="edit-note"
              rows={2}
              value={form.plainEnglishNote}
              onChange={(e) => setForm({ ...form, plainEnglishNote: e.target.value })}
              className="mt-1 w-full border-2 border-[#8CA9C6] bg-white px-3 py-2 text-sm font-medium text-[#072642] focus:border-[#0F4C81]"
            />
          </div>

          </div>

          {/* Pinned Footer Buttons */}
          <div className="grid shrink-0 grid-cols-1 gap-2.5 border-t-2 border-[#D4E2EF] bg-[#F7FAFD] px-4 py-3.5 sm:grid-cols-2">
            <button
              type="button"
              onClick={onClose}
              className="min-h-[52px] w-full border-2 border-[#0F4C81] bg-white px-4 text-base font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB]"
            >
              Cancel
            </button>
            <button
              type="submit"
              className="inline-flex min-h-[52px] w-full items-center justify-center gap-2 border-2 border-[#0F4C81] bg-[#0F4C81] px-4 text-base font-bold text-white shadow-[0_2px_0_#072642] transition hover:bg-[#0A3861]"
            >
              <Save className="h-5 w-5" aria-hidden="true" />
              Save changes
            </button>
          </div>
        </form>
      </div>
    </div>
  );
};

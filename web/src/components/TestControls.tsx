import { FlaskConical } from 'lucide-react';
import type { ConnectionMode, TaxRegime } from '../data/mockBookkeepingData';

interface TestControlsProps {
  connection: ConnectionMode;
  onConnectionChange: (c: ConnectionMode) => void;
  taxRegime: TaxRegime;
  onTaxRegimeChange: (p: TaxRegime) => void;
  onClearChat: () => void;
}

const CONNECTION_OPTIONS: { id: ConnectionMode; label: string; hint: string }[] = [
  { id: 'online', label: 'Online', hint: 'Everything works' },
  { id: 'slow', label: 'Slow', hint: 'Shows loading' },
  { id: 'offline', label: 'Offline', hint: 'Shows retry' },
  { id: 'error', label: 'Server error', hint: 'Shows error' },
];

const PROFILE_OPTIONS: { id: TaxRegime; label: string; hint: string }[] = [
  { id: 'vat', label: 'VAT-registered', hint: 'Shows form 2550Q' },
  { id: 'percentage', label: 'Percentage tax', hint: 'Shows form 2551Q' },
  { id: 'eight_percent', label: '8% option', hint: 'Shows 2551Q until the accountant confirms' },
];

function OptionGrid<T extends string>({
  label,
  groupLabel,
  options,
  value,
  onChange,
}: {
  label: string;
  groupLabel: string;
  options: { id: T; label: string; hint: string }[];
  value: T;
  onChange: (v: T) => void;
}) {
  return (
    <div>
      <p className="font-mono-tech text-xs font-bold uppercase tracking-wider text-[#072642]">{label}</p>
      <div role="radiogroup" aria-label={groupLabel} className="mt-1.5 grid grid-cols-2 gap-2">
        {options.map((o) => {
          const active = value === o.id;
          return (
            <button
              key={o.id}
              type="button"
              role="radio"
              aria-checked={active}
              onClick={() => onChange(o.id)}
              className={`min-h-[52px] border-2 px-3 py-1.5 text-left transition ${
                active
                  ? 'border-[#0F4C81] bg-[#0F4C81] text-white'
                  : 'border-[#9CB6D0] bg-white text-[#072642] hover:bg-[#EDF4FB]'
              }`}
            >
              <span className="block text-sm font-bold">{o.label}</span>
              <span className={`block text-xs font-medium ${active ? 'text-[#C8E6FC]' : 'text-[#435A70]'}`}>
                {o.hint}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
}

/** Prototype-only. Lets a reviewer force the loading, offline and error states and swap the tax profile. */
export function TestControls({
  connection,
  onConnectionChange,
  taxRegime,
  onTaxRegimeChange,
  onClearChat,
}: TestControlsProps) {
  return (
    <details className="arch-sheet bg-white" data-testid="test-controls">
      <summary className="flex min-h-[52px] cursor-pointer list-none items-center gap-2 px-3.5 py-2 font-mono-tech text-xs font-bold uppercase tracking-wider text-[#435A70]">
        <FlaskConical className="h-4 w-4 shrink-0" aria-hidden="true" />
        Prototype test controls — not part of the app
      </summary>
      <div className="space-y-3 border-t-2 border-dashed border-[#9CB6D0] p-3.5">
        <OptionGrid
          label="Pretend the connection is:"
          groupLabel="Pretend connection"
          options={CONNECTION_OPTIONS}
          value={connection}
          onChange={onConnectionChange}
        />
        <OptionGrid
          label="Pretend the shop is:"
          groupLabel="Pretend tax regime"
          options={PROFILE_OPTIONS}
          value={taxRegime}
          onChange={onTaxRegimeChange}
        />
        <p className="text-xs font-semibold leading-snug text-[#435A70]">
          The tax regime only changes the deadline and the Q1 file (2550Q for VAT; 2551Q for percentage tax and the 8% option until the accountant confirms). Draft cards keep their VAT lines for now. The full parameterized TaxProfile comes from /tax-profile (owner only) when the real API is wired.
        </p>
        <button
          type="button"
          onClick={onClearChat}
          className="min-h-[48px] w-full border-2 border-[#0F4C81] bg-white px-4 text-sm font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB]"
        >
          Reset demo (empty chat, original drafts)
        </button>
      </div>
    </details>
  );
}

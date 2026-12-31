import { Lock, ShieldCheck } from 'lucide-react';
import { ROLE_INFO, Role, SHOP_INFO } from '../data/mockBookkeepingData';

interface AppHeaderProps {
  role: Role;
  onRoleChange: (role: Role) => void;
}

export function AppHeader({ role, onRoleChange }: AppHeaderProps) {
  const info = ROLE_INFO[role];
  const RoleIcon = role === 'owner' ? ShieldCheck : Lock;

  return (
    <header className="arch-sheet arch-corners bg-white">
      {/* Title-block strip */}
      <div className="flex items-center justify-between bg-[#0F4C81] px-3.5 py-1.5 text-white">
        <span className="font-mono-tech text-[11px] font-bold uppercase tracking-widest">
          {SHOP_INFO.sheetCode}
        </span>
        <span className="font-mono-tech text-[11px] font-bold tracking-wider text-[#C8E6FC]">
          {SHOP_INFO.todayLabel}
        </span>
      </div>

      {/* Business name */}
      <div className="flex items-center gap-3 px-3.5 py-3">
        <div
          className="flex h-11 w-11 shrink-0 items-center justify-center border-2 border-[#0F4C81] bg-[#EDF5FC]"
          aria-hidden="true"
        >
          <svg viewBox="0 0 48 48" className="h-8 w-8" fill="none">
            <rect x="4" y="4" width="40" height="40" stroke="#0F4C81" strokeWidth="3" />
            <line x1="24" y1="4" x2="24" y2="44" stroke="#0F4C81" strokeWidth="2.5" />
            <line x1="4" y1="15" x2="44" y2="15" stroke="#0F4C81" strokeWidth="2" />
            <line x1="9" y1="26" x2="18" y2="19" stroke="#0089B8" strokeWidth="2" />
            <line x1="9" y1="33" x2="20" y2="23" stroke="#0089B8" strokeWidth="1.5" />
            <line x1="29" y1="30" x2="39" y2="21" stroke="#0089B8" strokeWidth="2" />
          </svg>
        </div>
        <div className="min-w-0">
          <h1 className="font-display text-[19px] font-bold leading-tight tracking-tight text-[#072642] sm:text-2xl">
            {SHOP_INFO.name}
          </h1>
          <p className="mt-0.5 text-[13px] font-semibold text-[#0F4C81] sm:text-sm">{SHOP_INFO.city}</p>
        </div>
      </div>

      {/* Role indicator + role switch (testing) */}
      <div className="flex items-end justify-between gap-3 border-t-2 border-dashed border-[#9CB6D0] bg-[#F4F8FC] px-3.5 py-2.5">
        <div className="min-w-0">
          <p className="font-mono-tech text-[11px] font-bold uppercase tracking-wider text-[#435A70]">
            You are
          </p>
          <p
            className="flex items-center gap-1.5 font-display text-base font-bold leading-tight text-[#072642]"
            data-testid="role-indicator"
          >
            <RoleIcon className="h-4 w-4 shrink-0 text-[#0F4C81]" aria-hidden="true" />
            <span>{info.label}</span>
          </p>
          <p className="text-xs font-semibold text-[#435A70]">
            {role === 'staff' ? info.person : 'Can approve drafts'}
          </p>
        </div>

        <div className="shrink-0">
          <p className="mb-1 text-right font-mono-tech text-[11px] font-bold uppercase tracking-wider text-[#435A70]">
            Switch role (test)
          </p>
          <div
            role="group"
            aria-label="Switch role for testing"
            className="grid grid-cols-2 border-2 border-[#0F4C81] bg-white"
          >
            {(['staff', 'owner'] as Role[]).map((r) => {
              const active = role === r;
              return (
                <button
                  key={r}
                  type="button"
                  aria-pressed={active}
                  onClick={() => onRoleChange(r)}
                  className={`min-h-[48px] min-w-[88px] px-3 text-sm font-bold transition ${
                    active ? 'bg-[#0F4C81] text-white' : 'bg-white text-[#0F4C81] hover:bg-[#EDF4FB]'
                  } ${r === 'owner' ? 'border-l-2 border-[#0F4C81]' : ''}`}
                >
                  {ROLE_INFO[r].label}
                </button>
              );
            })}
          </div>
        </div>
      </div>
    </header>
  );
}

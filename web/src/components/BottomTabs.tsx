import { ClipboardCheck, FolderOpen, MessageSquareText } from 'lucide-react';
import type { Role } from '../data/mockBookkeepingData';

export type HomeTab = 'chat' | 'approve' | 'files';

interface BottomTabsProps {
  role: Role;
  tab: HomeTab;
  onChange: (tab: HomeTab) => void;
  approveCount: number;
  filesCount: number;
}

export function BottomTabs({ role, tab, onChange, approveCount, filesCount }: BottomTabsProps) {
  const items: { id: HomeTab; label: string; Icon: typeof MessageSquareText; count?: number }[] = [
    { id: 'chat', label: 'CHAT', Icon: MessageSquareText },
    // Approve is owner-only: staff never sees the tab (server enforces regardless).
    ...(role === 'owner'
      ? [{ id: 'approve' as HomeTab, label: 'APPROVE', Icon: ClipboardCheck, count: approveCount }]
      : []),
    { id: 'files', label: 'FILES', Icon: FolderOpen, count: filesCount },
  ];

  return (
    <nav
      aria-label="Home sections"
      className="fixed inset-x-0 bottom-0 z-30 border-t-2 border-[#0F4C81] bg-white pb-[env(safe-area-inset-bottom)] shadow-[0_-4px_12px_rgba(7,38,66,0.12)]"
    >
      <div className={`mx-auto grid max-w-[760px] ${items.length === 3 ? 'grid-cols-3' : 'grid-cols-2'}`}>
        {items.map(({ id, label, Icon, count }, i) => {
          const active = tab === id;
          return (
            <button
              key={id}
              type="button"
              aria-current={active ? 'page' : undefined}
              onClick={() => onChange(id)}
              className={`flex min-h-[62px] flex-col items-center justify-center gap-0.5 px-2 py-1.5 transition ${
                i > 0 ? 'border-l-2 border-[#C5D6E6]' : ''
              } ${active ? 'bg-[#0F4C81] text-white' : 'bg-white text-[#0F4C81] hover:bg-[#EDF4FB]'}`}
            >
              <span className="relative inline-flex">
                <Icon className="h-6 w-6 stroke-[2.2]" aria-hidden="true" />
                {count !== undefined && (
                  <span
                    className={`absolute -right-4 -top-2 inline-flex h-5 min-w-[20px] items-center justify-center px-1 font-mono-tech text-[11px] font-bold ${
                      active ? 'bg-white text-[#0F4C81]' : 'bg-[#D97706] text-white'
                    }`}
                    aria-label={`${count} ${id === 'approve' ? 'waiting' : 'ready'}`}
                  >
                    {count}
                  </span>
                )}
              </span>
              <span className="font-mono-tech text-xs font-bold tracking-wider">{label}</span>
            </button>
          );
        })}
      </div>
    </nav>
  );
}

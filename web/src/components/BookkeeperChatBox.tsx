import { useEffect, useRef, useState } from 'react';
import {
  AlertTriangle,
  CalendarClock,
  Camera,
  FileText,
  FolderOpen,
  Lock,
  MessageSquareText,
  Receipt,
  RefreshCw,
  ScanLine,
  SendHorizontal,
  Users,
  Wallet,
  WifiOff,
} from 'lucide-react';
import {
  ChatAction,
  ChatMessage,
  ConnectionMode,
  DraftEntry,
  FastId,
  InfoCard,
  Role,
} from '../data/mockBookkeepingData';
import { DraftCard, DraftHandlers } from './DraftCard';

export type FastAction = FastId | 'scan';

interface BookkeeperChatBoxProps {
  messages: ChatMessage[];
  drafts: DraftEntry[];
  role: Role;
  typingLabel: string | null;
  connection: ConnectionMode;
  onSubmitText: (text: string) => void;
  onFast: (id: FastAction) => void;
  onOpenCamera: () => void;
  onRetry: (messageId: string) => void;
  onChatAction: (id: ChatAction['id']) => void;
  draftHandlers: DraftHandlers;
}

const FAST_BUTTONS: {
  id: FastAction;
  label: string;
  Icon: typeof Camera;
  ownerOnly?: boolean;
}[] = [
  { id: 'scan', label: 'Scan Receipt', Icon: ScanLine },
  { id: 'quote', label: 'New Quote', Icon: FileText },
  { id: 'sale', label: 'Record Sale', Icon: Receipt },
  { id: 'due', label: "What's Due?", Icon: CalendarClock },
  { id: 'unpaid', label: 'Sales & Unpaid', Icon: Wallet },
  { id: 'payroll', label: 'Payroll', Icon: Users, ownerOnly: true },
  { id: 'documents', label: 'Documents', Icon: FolderOpen },
];

function InfoCardView({ card }: { card: InfoCard }) {
  return (
    <div className="border-2 border-[#0F4C81] bg-white">
      <div className="border-b-2 border-[#0F4C81] bg-[#EDF5FC] px-3 py-2">
        {card.subtitle && (
          <p className="font-mono-tech text-[11px] font-bold uppercase tracking-wider text-[#435A70]">
            {card.subtitle}
          </p>
        )}
        <p className="font-display text-base font-bold text-[#072642]">{card.title}</p>
      </div>
      <ul className="divide-y divide-[#D4E2EF]">
        {card.rows.map((row, i) => (
          <li key={i} className="flex items-start justify-between gap-3 px-3 py-2">
            <div className="min-w-0">
              <p className="text-sm font-semibold leading-snug text-[#072642]">{row.label}</p>
              {row.sub && (
                <p
                  className={`text-xs font-semibold leading-snug ${
                    row.tone === 'warn' ? 'text-[#962713]' : 'text-[#435A70]'
                  }`}
                >
                  {row.sub}
                </p>
              )}
            </div>
            <p
              className={`peso-num shrink-0 text-sm font-bold ${
                row.tone === 'warn' ? 'text-[#962713]' : 'text-[#072642]'
              }`}
            >
              {row.value}
            </p>
          </li>
        ))}
      </ul>
      {card.footnote && (
        <p className="border-t border-dashed border-[#9CB6D0] bg-[#F7FAFD] px-3 py-1.5 text-xs font-semibold text-[#435A70]">
          {card.footnote}
        </p>
      )}
    </div>
  );
}

export function BookkeeperChatBox({
  messages,
  drafts,
  role,
  typingLabel,
  connection,
  onSubmitText,
  onFast,
  onOpenCamera,
  onRetry,
  onChatAction,
  draftHandlers,
}: BookkeeperChatBoxProps) {
  const [text, setText] = useState('');
  const feedRef = useRef<HTMLDivElement | null>(null);
  const prevLen = useRef(0);

  // The page scrolls (no scroll box inside the page). When something new arrives,
  // bring it into view: the "working on it" bubble, then the top of the reply.
  useEffect(() => {
    const feed = feedRef.current;
    if (!feed) return;
    const grew = messages.length > prevLen.current;
    prevLen.current = messages.length;
    if (typingLabel !== null) {
      feed.querySelector<HTMLElement>('[data-testid="typing"]')?.scrollIntoView({ behavior: 'smooth', block: 'center' });
      return;
    }
    if (!grew) return;
    const last = messages[messages.length - 1];
    feed
      .querySelector<HTMLElement>(`[data-msg-id="${last.id}"]`)
      ?.scrollIntoView({ behavior: 'smooth', block: last.sender === 'assistant' ? 'start' : 'center' });
  }, [messages, typingLabel]);

  const submit = () => {
    const trimmed = text.trim();
    if (!trimmed) return;
    onSubmitText(trimmed);
    setText('');
  };

  const isEmpty = messages.length === 0 && typingLabel === null;

  return (
    <section
      id="section-chat"
      aria-labelledby="chat-heading"
      className="arch-sheet arch-corners bg-white"
    >
      {/* Header */}
      <div className="flex items-center justify-between gap-2 bg-[#0F4C81] px-3.5 py-2.5 text-white">
        <div className="flex items-center gap-2.5">
          <MessageSquareText className="h-5 w-5 text-[#9ED4FA]" aria-hidden="true" />
          <div>
            <p className="font-mono-tech text-[11px] font-bold uppercase tracking-widest text-[#9ED4FA]">
              01 · Ask or tell me
            </p>
            <h2 id="chat-heading" className="font-display text-lg font-bold leading-tight">
              Shop Bookkeeper Chat
            </h2>
          </div>
        </div>
        <span className="border border-white/40 bg-white/10 px-2 py-1 font-mono-tech text-[11px] font-bold tracking-wider">
          ₱ PESO
        </span>
      </div>

      {/* Connection banners */}
      {connection === 'offline' && (
        <div
          role="status"
          className="flex items-start gap-2 border-b-2 border-[#7C3800] bg-[#FFF5DE] px-3.5 py-2 text-sm font-bold leading-snug text-[#5A2900]"
        >
          <WifiOff className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
          You are offline. Messages will not send until you are back online.
        </div>
      )}
      {connection === 'slow' && (
        <div
          role="status"
          className="border-b-2 border-[#0F4C81]/40 bg-[#EDF5FC] px-3.5 py-2 text-sm font-semibold text-[#0F4C81]"
        >
          Slow connection. Replies may take a few seconds.
        </div>
      )}

      {/* Conversation */}
      <div
        ref={feedRef}
        aria-live="polite"
        className={`bg-[#F7FAFD] px-3 py-3 ${isEmpty ? '' : 'space-y-3'}`}
      >
        {isEmpty && (
          <div className="px-1 py-1 text-center" data-testid="chat-empty">
            <div className="mx-auto flex h-11 w-11 items-center justify-center border-2 border-[#0F4C81] bg-white">
              <svg viewBox="0 0 48 48" className="h-7 w-7" fill="none" aria-hidden="true">
                <rect x="6" y="6" width="36" height="36" stroke="#0F4C81" strokeWidth="3" />
                <line x1="24" y1="6" x2="24" y2="42" stroke="#0F4C81" strokeWidth="2.5" />
                <line x1="9" y1="28" x2="19" y2="19" stroke="#0089B8" strokeWidth="2" />
                <line x1="29" y1="33" x2="39" y2="23" stroke="#0089B8" strokeWidth="2" />
              </svg>
            </div>
            <p className="mt-2 font-display text-lg font-bold text-[#072642]">What do you need today?</p>
            <p className="mx-auto mt-0.5 max-w-sm text-[15px] font-medium leading-snug text-[#435A70]">
              Take a photo of a receipt, or type what happened. I will make a draft for you to check.
            </p>
            <p className="mx-auto mt-1.5 max-w-sm font-mono-tech text-xs font-semibold leading-relaxed text-[#0F4C81]">
              Try: “Sold 1 sliding door to Juan Dela Cruz ₱28,500 GCash”
            </p>
          </div>
        )}

        {messages.map((msg, idx) => {
          const draft = msg.draftId ? drafts.find((d) => d.id === msg.draftId) : undefined;
          const isLast = idx === messages.length - 1;

          if (msg.sender === 'user') {
            const failed = msg.delivery === 'failed_offline' || msg.delivery === 'failed_error';
            return (
              <div key={msg.id} data-msg-id={msg.id} className="flex flex-col items-end">
                <div
                  className={`max-w-[92%] border-2 px-3.5 py-2.5 text-white ${
                    failed
                      ? 'border-[#5A2900] bg-[#435A70]'
                      : 'border-[#072642] bg-[#0F4C81] shadow-[0_2px_0_#072642]'
                  }`}
                >
                  {msg.receiptThumb && (
                    <div className="mb-2 flex items-center gap-2.5 border border-white/40 bg-[#0A3861] p-2">
                      {msg.receiptThumb.imageDataUrl ? (
                        <img
                          src={msg.receiptThumb.imageDataUrl}
                          alt="Your receipt photo"
                          className="h-14 w-14 border border-white/30 object-cover"
                        />
                      ) : (
                        <div className="flex h-14 w-14 items-center justify-center border border-white/40 bg-white/10">
                          <ScanLine className="h-6 w-6 text-[#9ED4FA]" aria-hidden="true" />
                        </div>
                      )}
                      <p className="text-sm font-bold">{msg.receiptThumb.label}</p>
                    </div>
                  )}
                  <p className="text-[15px] font-medium leading-snug">{msg.text}</p>
                </div>

                {failed ? (
                  <div
                    role="alert"
                    className="mt-1.5 w-full max-w-[92%] border-2 border-[#C23B22] bg-[#FDECE9] p-2.5"
                  >
                    <p className="flex items-start gap-1.5 text-sm font-bold leading-snug text-[#5E1608]">
                      <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
                      {msg.delivery === 'failed_offline'
                        ? 'Not sent. You are offline.'
                        : 'Something went wrong on our side. Your message was not lost.'}
                    </p>
                    <button
                      type="button"
                      data-action="retry"
                      onClick={() => onRetry(msg.id)}
                      className="mt-2 inline-flex min-h-[48px] w-full items-center justify-center gap-2 border-2 border-[#962713] bg-white px-3 text-base font-bold text-[#962713] transition hover:bg-[#FFF5F3] active:translate-y-[1px]"
                    >
                      <RefreshCw className="h-4 w-4 stroke-[2.5]" aria-hidden="true" />
                      Try again
                    </button>
                  </div>
                ) : (
                  <span className="mt-1 font-mono-tech text-[11px] font-semibold text-[#435A70]">
                    You · {msg.timestamp}
                  </span>
                )}
              </div>
            );
          }

          return (
            <div
              key={msg.id}
              data-msg-id={msg.id}
              data-last={isLast ? 'true' : undefined}
              className="space-y-2.5"
            >
              <p className="border-l-4 border-[#0F4C81] bg-white px-3.5 py-2.5 text-[15px] font-medium leading-snug text-[#072642] shadow-[0_1px_0_rgba(15,76,129,0.18)]">
                {msg.text}
              </p>

              {msg.infoCard && <InfoCardView card={msg.infoCard} />}

              {msg.notAllowed && (
                <div
                  role="alert"
                  className="hatch-blue border-2 border-[#435A70] bg-white p-3"
                  data-testid="not-allowed"
                >
                  <p className="flex items-center gap-2 font-display text-base font-bold text-[#072642]">
                    <Lock className="h-4 w-4 shrink-0" aria-hidden="true" />
                    {msg.notAllowed.title}
                  </p>
                  <p className="mt-1 text-sm font-medium leading-snug text-[#072642]">{msg.notAllowed.reason}</p>
                </div>
              )}

              {draft && <DraftCard draft={draft} role={role} mode="chat" {...draftHandlers} />}

              {msg.actions && (
                <div className="grid grid-cols-1 gap-2">
                  {msg.actions.map((a) => (
                    <button
                      key={a.id}
                      type="button"
                      onClick={() => onChatAction(a.id)}
                      className="min-h-[52px] w-full border-2 border-[#0F4C81] bg-white px-4 text-base font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB] active:translate-y-[1px]"
                    >
                      {a.label}
                    </button>
                  ))}
                </div>
              )}

              <span className="block font-mono-tech text-[11px] font-semibold text-[#435A70]">
                Bookkeeper · {msg.timestamp}
              </span>
            </div>
          );
        })}

        {typingLabel !== null && (
          <div
            role="status"
            aria-live="polite"
            data-testid="typing"
            className="flex items-center gap-3 border-l-4 border-[#0F4C81] bg-white px-3.5 py-3"
          >
            <span className="flex gap-1" aria-hidden="true">
              <span className="h-2.5 w-2.5 animate-pulse bg-[#0F4C81]" />
              <span className="h-2.5 w-2.5 animate-pulse bg-[#0F4C81] [animation-delay:150ms]" />
              <span className="h-2.5 w-2.5 animate-pulse bg-[#0F4C81] [animation-delay:300ms]" />
            </span>
            <p className="text-[15px] font-semibold text-[#072642]">
              {typingLabel}
              {connection === 'slow' && <span className="text-[#435A70]"> This is taking a while.</span>}
            </p>
          </div>
        )}
      </div>

      {/* Composer: big box + camera + Send */}
      <form
        onSubmit={(e) => {
          e.preventDefault();
          submit();
        }}
        className="border-t-2 border-[#0F4C81] bg-[#EDF4FB] p-3"
      >
        <div className="flex items-stretch gap-2">
          <button
            type="button"
            onClick={onOpenCamera}
            aria-label="Take or upload a receipt photo"
            className="flex min-h-[64px] w-[64px] shrink-0 flex-col items-center justify-center gap-0.5 border-2 border-[#0F4C81] bg-[#0089B8] text-white shadow-[0_2px_0_#072642] transition hover:bg-[#00739B] active:translate-y-[1px]"
          >
            <Camera className="h-6 w-6 stroke-[2.2]" aria-hidden="true" />
            <span className="text-xs font-bold">Photo</span>
          </button>

          <label htmlFor="chat-input" className="sr-only">
            Type a sale, expense or question
          </label>
          <textarea
            id="chat-input"
            rows={2}
            value={text}
            onChange={(e) => setText(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter' && !e.shiftKey) {
                e.preventDefault();
                submit();
              }
            }}
            placeholder="Type what happened…"
            className="min-h-[64px] min-w-0 flex-1 resize-none border-2 border-[#0F4C81] bg-white px-3 py-2 text-base font-medium leading-snug text-[#072642] placeholder:text-[#5B7288] focus:border-[#072642]"
          />

          <button
            type="submit"
            disabled={!text.trim()}
            aria-label="Send message"
            className="flex min-h-[64px] w-[64px] shrink-0 flex-col items-center justify-center gap-0.5 border-2 border-[#0F4C81] bg-[#0F4C81] text-white shadow-[0_2px_0_#072642] transition hover:bg-[#0A3861] active:translate-y-[1px] disabled:cursor-not-allowed disabled:border-[#8CA9C6] disabled:bg-[#8CA9C6] disabled:shadow-none"
          >
            <SendHorizontal className="h-6 w-6 stroke-[2.2]" aria-hidden="true" />
            <span className="text-xs font-bold">Send</span>
          </button>
        </div>
      </form>

      {/* Fast buttons directly under the chat */}
      <div className="border-t-2 border-[#C5D6E6] bg-white p-3">
        <p className="mb-2 font-mono-tech text-xs font-bold uppercase tracking-wider text-[#0F4C81]">
          Quick buttons
        </p>
        <div className="grid grid-cols-2 gap-2">
          {FAST_BUTTONS.map(({ id, label, Icon, ownerOnly }, i) => {
            const locked = ownerOnly && role !== 'owner';
            const primary = id === 'scan';
            return (
              <button
                key={id}
                type="button"
                data-fast={id}
                onClick={() => onFast(id)}
                className={`flex min-h-[56px] items-center justify-center gap-2 border-2 px-2.5 py-2 text-[15px] font-bold leading-tight transition active:translate-y-[1px] ${
                  i === 0 ? 'col-span-2' : ''
                } ${
                  primary
                    ? 'border-[#0F4C81] bg-[#0F4C81] text-white shadow-[0_2px_0_#072642] hover:bg-[#0A3861]'
                    : locked
                    ? 'border-dashed border-[#435A70] bg-[#F4F8FC] text-[#435A70] hover:bg-[#EDF4FB]'
                    : 'border-[#0F4C81] bg-white text-[#0F4C81] hover:bg-[#EDF4FB]'
                }`}
              >
                {locked ? (
                  <Lock className="h-5 w-5 shrink-0 stroke-[2.2]" aria-hidden="true" />
                ) : (
                  <Icon className="h-5 w-5 shrink-0 stroke-[2.2]" aria-hidden="true" />
                )}
                <span className="text-left">
                  {label}
                  {locked && <span className="block text-xs font-semibold">Owner only</span>}
                </span>
              </button>
            );
          })}
        </div>
      </div>
    </section>
  );
}

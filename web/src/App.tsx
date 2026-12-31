import { useEffect, useRef, useState } from 'react';
import { AlertTriangle, CheckCircle2, Info, RotateCcw, X } from 'lucide-react';
import {
  buildDocumentFileContent,
  buildReply,
  ChatAction,
  ChatInput,
  ChatMessage,
  ConnectionMode,
  describeInput,
  DownloadableDocument,
  DraftEntry,
  formatPeso,
  getDeadlines,
  getDocuments,
  getSendBlockers,
  INITIAL_DRAFTS,
  MockReceipt,
  nextDraftId,
  nextMockTime,
  resetMockSequence,
  ROLE_INFO,
  Role,
  TaxRegime,
} from './data/mockBookkeepingData';
import { AppHeader } from './components/AppHeader';
import { BookkeeperChatBox, FastAction } from './components/BookkeeperChatBox';
import { StatusStrips, DataStatus } from './components/StatusStrips';
import { ApprovalsView } from './components/ApprovalsView';
import { FilesView } from './components/FilesView';
import { BottomTabs, HomeTab } from './components/BottomTabs';
import { TestControls } from './components/TestControls';
import { EditDraftModal } from './components/EditDraftModal';
import { ReceiptCameraModal } from './components/ReceiptCameraModal';
import { DocumentPreviewModal } from './components/DocumentPreviewModal';
import type { DraftHandlers } from './components/DraftCard';

interface ToastNotice {
  id: number;
  message: string;
  tone: 'info' | 'success' | 'warning';
  undoLabel?: string;
  onUndo?: () => void;
  actionLabel?: string;
  onAction?: () => void;
}

type ToastExtras = Partial<Pick<ToastNotice, 'undoLabel' | 'onUndo' | 'actionLabel' | 'onAction'>>;

export function App() {
  const [role, setRole] = useState<Role>('staff');
  const [tab, setTab] = useState<HomeTab>('chat');
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [drafts, setDrafts] = useState<DraftEntry[]>(INITIAL_DRAFTS);
  const [typingCount, setTypingCount] = useState(0);
  const [typingLabel, setTypingLabel] = useState('Working on it…');
  const [connection, setConnection] = useState<ConnectionMode>('online');
  const [taxRegime, setTaxRegime] = useState<TaxRegime>('vat');
  const [dataStatus, setDataStatus] = useState<DataStatus>('loading');
  const [reloadKey, setReloadKey] = useState(0);
  const [editingDraft, setEditingDraft] = useState<DraftEntry | null>(null);
  const [cameraOpen, setCameraOpen] = useState(false);
  const [previewDoc, setPreviewDoc] = useState<DownloadableDocument | null>(null);
  const [recentlyDownloadedId, setRecentlyDownloadedId] = useState<string | null>(null);
  const [toast, setToast] = useState<ToastNotice | null>(null);

  // Refs so delayed callbacks always see the latest values.
  const roleRef = useRef(role);
  const connRef = useRef(connection);
  const draftsRef = useRef(drafts);
  const regimeRef = useRef(taxRegime);
  const seqRef = useRef(0);
  useEffect(() => {
    roleRef.current = role;
  }, [role]);

  // Approve is owner-only: if the role switches to staff while the Approve
  // tab is open, leave it. The server enforces this regardless of the screen.
  useEffect(() => {
    if (role !== 'owner') {
      setTab((cur) => (cur === 'approve' ? 'chat' : cur));
    }
  }, [role]);
  useEffect(() => {
    connRef.current = connection;
  }, [connection]);
  useEffect(() => {
    draftsRef.current = drafts;
  }, [drafts]);
  useEffect(() => {
    regimeRef.current = taxRegime;
  }, [taxRegime]);

  // Same mock list, same dates, on every device. The tax regime only swaps 2550Q / 2551Q.
  // Payroll documents are owner-only; staff never sees them.
  const deadlines = getDeadlines(taxRegime);
  const documents = getDocuments(taxRegime, role);

  // Deadlines, counts and files "load" on start, on retry, and when the connection changes.
  useEffect(() => {
    setDataStatus('loading');
    const t = window.setTimeout(
      () => setDataStatus(connection === 'error' ? 'error' : 'ready'),
      connection === 'slow' ? 2200 : 700
    );
    return () => window.clearTimeout(t);
  }, [connection, reloadKey]);

  const waiting = drafts.filter((d) => d.status === 'pending_approval');
  const approved = drafts.filter((d) => d.status === 'approved');

  // ── Toast + connection guard ────────────────────────────────────────────────
  function showToast(message: string, tone: ToastNotice['tone'] = 'info', extras?: ToastExtras) {
    const id = ++seqRef.current;
    setToast({ id, message, tone, ...extras });
    window.setTimeout(() => setToast((cur) => (cur && cur.id === id ? null : cur)), 7000);
  }

  /** Runs an action that needs the server. Offline or error: nothing changes, user can retry. */
  function runOnline(label: string, fn: () => void) {
    const conn = connRef.current;
    if (conn === 'offline') {
      showToast(`You are offline. ${label} did not go through.`, 'warning', {
        actionLabel: 'Try again',
        onAction: () => runOnline(label, fn),
      });
      return;
    }
    if (conn === 'error') {
      showToast(`Something went wrong on our side. ${label} did not go through. Nothing was changed.`, 'warning', {
        actionLabel: 'Try again',
        onAction: () => runOnline(label, fn),
      });
      return;
    }
    fn();
  }

  function changeTab(next: HomeTab) {
    setTab(next);
    // A "go to the list" toast is pointless once you are there. Keep Undo toasts.
    setToast((cur) => (cur && cur.onAction && !cur.onUndo ? null : cur));
    window.scrollTo({ top: 0, behavior: 'smooth' });
  }

  // ── Chat ────────────────────────────────────────────────────────────────────
  function markDelivery(id: string, delivery: ChatMessage['delivery']) {
    setMessages((prev) => prev.map((m) => (m.id === id ? { ...m, delivery } : m)));
  }

  function processInput(input: ChatInput, existingId?: string) {
    const time = nextMockTime();
    const msgId = existingId ?? `u-${++seqRef.current}`;

    if (existingId) {
      markDelivery(msgId, 'sent');
    } else {
      const userMsg: ChatMessage = {
        id: msgId,
        sender: 'user',
        text: describeInput(input),
        timestamp: time,
        input,
        delivery: 'sent',
        receiptThumb:
          input.kind === 'receipt' ? { label: 'Receipt photo', imageDataUrl: input.imageDataUrl } : undefined,
      };
      setMessages((prev) => [...prev, userMsg]);
    }

    if (connRef.current === 'offline') {
      markDelivery(msgId, 'failed_offline');
      return;
    }

    setTypingLabel(input.kind === 'receipt' ? 'Reading your receipt…' : 'Working on it…');
    setTypingCount((c) => c + 1);

    window.setTimeout(
      () => {
        setTypingCount((c) => Math.max(0, c - 1));
        const conn = connRef.current;
        if (conn === 'offline') {
          markDelivery(msgId, 'failed_offline');
          return;
        }
        if (conn === 'error') {
          markDelivery(msgId, 'failed_error');
          return;
        }

        const reply = buildReply(input, {
          role: roleRef.current,
          pendingCount: draftsRef.current.filter((d) => d.status === 'pending_approval').length,
          documentCount: getDocuments(regimeRef.current, roleRef.current).length,
          deadlines: getDeadlines(regimeRef.current),
        });

        let draftId: string | undefined;
        if (reply.draft) {
          const draft: DraftEntry = {
            ...reply.draft,
            id: nextDraftId(),
            status: 'draft',
            submittedBy: ROLE_INFO[roleRef.current].person,
            submittedAt: `Today, ${time}`,
          };
          draftId = draft.id;
          setDrafts((prev) => [draft, ...prev]);
        }

        const replyMsg: ChatMessage = {
          id: `a-${++seqRef.current}`,
          sender: 'assistant',
          text: reply.text,
          timestamp: time,
          draftId,
          infoCard: reply.infoCard,
          notAllowed: reply.notAllowed,
          actions: reply.actions,
        };
        setMessages((prev) => [...prev, replyMsg]);
      },
      connRef.current === 'slow' ? 2600 : 700
    );
  }

  function handleFast(id: FastAction) {
    if (id === 'scan') {
      setCameraOpen(true);
      return;
    }
    processInput({ kind: 'fast', id });
  }

  function handleReceiptRead(receipt: MockReceipt, imageDataUrl?: string) {
    setCameraOpen(false);
    processInput({ kind: 'receipt', receiptId: receipt.id, imageDataUrl });
  }

  function handleRetry(messageId: string) {
    const msg = messages.find((m) => m.id === messageId);
    if (msg && msg.input) processInput(msg.input, msg.id);
  }

  function handleChatAction(id: ChatAction['id']) {
    if (id === 'open-approve') {
      // Approve is owner-only; staff never navigates there (server enforces).
      if (roleRef.current === 'owner') changeTab('approve');
      return;
    }
    changeTab('files');
  }

  function handleExplain(deadlineId: string) {
    processInput({ kind: 'explain', deadlineId });
    document.getElementById('section-chat')?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  // ── Drafts ──────────────────────────────────────────────────────────────────
  function patchDraft(id: string, patch: Partial<DraftEntry>) {
    setDrafts((prev) => prev.map((d) => (d.id === id ? { ...d, ...patch } : d)));
  }
  function findDraft(id: string): DraftEntry | undefined {
    return draftsRef.current.find((d) => d.id === id);
  }

  function handleSend(id: string) {
    const d = findDraft(id);
    if (!d) return;
    if (getSendBlockers(d).length > 0) {
      showToast('Check the draft first, then send it.', 'warning');
      return;
    }
    runOnline('Sending for approval', () => {
      patchDraft(id, {
        status: 'pending_approval',
        submittedBy: ROLE_INFO[roleRef.current].person,
        submittedAt: `Today, ${nextMockTime()}`,
      });
      showToast(`Sent ${d.partyName} (${formatPeso(d.totalAmountCentavos)}) to the owner.`, 'success', {
        actionLabel: 'See waiting list',
        onAction: () => changeTab('approve'),
      });
    });
  }

  function handleApprove(id: string) {
    // Hard rule: only the owner can approve, whatever the screen shows.
    if (roleRef.current !== 'owner') {
      showToast('Only the owner can approve.', 'warning');
      return;
    }
    const d = findDraft(id);
    if (!d) return;
    if (getSendBlockers(d).length > 0) {
      showToast('Check the draft first, then approve it.', 'warning');
      return;
    }
    runOnline('Approving', () => {
      const before = d.status;
      patchDraft(id, { status: 'approved' });
      showToast(`Approved ${d.partyName} (${formatPeso(d.totalAmountCentavos)}).`, 'success', {
        undoLabel: 'Undo',
        onUndo: () => patchDraft(id, { status: before }),
      });
    });
  }

  function handleReturn(id: string) {
    if (roleRef.current !== 'owner') {
      showToast('Only the owner can send a draft back.', 'warning');
      return;
    }
    const d = findDraft(id);
    if (!d) return;
    runOnline('Sending back', () => {
      patchDraft(id, { status: 'returned' });
      showToast(`Sent ${d.partyName} back to ${d.submittedBy}.`, 'info', {
        undoLabel: 'Undo',
        onUndo: () => patchDraft(id, { status: 'pending_approval' }),
      });
    });
  }

  function handleConfirmChecked(id: string) {
    patchDraft(id, { checked: true });
  }

  function handleKeepDuplicate(id: string) {
    const d = findDraft(id);
    if (!d || !d.duplicate) return;
    patchDraft(id, { duplicate: { ...d.duplicate, resolution: 'kept_both' } });
  }

  function handleDiscard(id: string) {
    patchDraft(id, { status: 'discarded' });
  }

  function handleRestore(id: string) {
    patchDraft(id, { status: 'draft' });
  }

  function handleSaveEdit(updated: DraftEntry) {
    // Saving an edit counts as checking the values.
    patchDraft(updated.id, { ...updated, checked: true });
    setEditingDraft(null);
    showToast(`Saved changes. Total ${formatPeso(updated.totalAmountCentavos)}.`, 'success');
  }

  const draftHandlers: DraftHandlers = {
    onEdit: (d) => setEditingDraft(d),
    onSendForApproval: handleSend,
    onApprove: handleApprove,
    onReturn: handleReturn,
    onConfirmChecked: handleConfirmChecked,
    onKeepDuplicate: handleKeepDuplicate,
    onDiscard: handleDiscard,
    onRestore: handleRestore,
    onOpenApproveTab: () => changeTab('approve'),
  };

  // ── Files ───────────────────────────────────────────────────────────────────
  function handleDownload(doc: DownloadableDocument) {
    runOnline('Downloading', () => {
      const blob = new Blob([buildDocumentFileContent(doc)], { type: doc.mimeType });
      const url = URL.createObjectURL(blob);
      const link = document.createElement('a');
      link.href = url;
      link.download = doc.filename;
      document.body.appendChild(link);
      link.click();
      document.body.removeChild(link);
      URL.revokeObjectURL(url);
      setRecentlyDownloadedId(doc.id);
      showToast(`Saved ${doc.filename}`, 'success');
      window.setTimeout(() => setRecentlyDownloadedId((cur) => (cur === doc.id ? null : cur)), 3500);
    });
  }

  function resetDemo() {
    resetMockSequence();
    setMessages([]);
    setDrafts(INITIAL_DRAFTS);
    setTypingCount(0);
    setToast(null);
  }

  const offline = connection === 'offline';

  return (
    <div className="min-h-screen pb-[112px]">
      <div className="mx-auto max-w-[760px] space-y-3 px-3 pt-3 sm:px-5 sm:pt-5">
        <AppHeader role={role} onRoleChange={setRole} />

        {/* CHAT tab (kept mounted so typed text is not lost when switching tabs) */}
        <div className={tab === 'chat' ? 'space-y-3' : 'hidden'}>
          <BookkeeperChatBox
            messages={messages}
            drafts={drafts}
            role={role}
            typingLabel={typingCount > 0 ? typingLabel : null}
            connection={connection}
            onSubmitText={(text) => processInput({ kind: 'text', text })}
            onFast={handleFast}
            onOpenCamera={() => setCameraOpen(true)}
            onRetry={handleRetry}
            onChatAction={handleChatAction}
            draftHandlers={draftHandlers}
          />

          <StatusStrips
            status={dataStatus}
            offline={offline}
            deadlines={deadlines}
            waitingCount={waiting.length}
            documentCount={documents.length}
            approveEnabled={role === 'owner'}
            onRetry={() => setReloadKey((k) => k + 1)}
            onExplain={handleExplain}
            onOpenApprove={() => changeTab('approve')}
            onOpenFiles={() => changeTab('files')}
          />

          <TestControls
            connection={connection}
            onConnectionChange={setConnection}
            taxRegime={taxRegime}
            onTaxRegimeChange={setTaxRegime}
            onClearChat={resetDemo}
          />
        </div>

        {/* APPROVE tab — owner only; staff never sees it (server enforces regardless) */}
        {role === 'owner' && (
          <div className={tab === 'approve' ? '' : 'hidden'}>
            <ApprovalsView
              role={role}
              status={dataStatus}
              offline={offline}
              waiting={waiting}
              approved={approved}
              onRetry={() => setReloadKey((k) => k + 1)}
              onBackToChat={() => changeTab('chat')}
              draftHandlers={draftHandlers}
            />
          </div>
        )}

        {/* FILES tab */}
        <div className={tab === 'files' ? '' : 'hidden'}>
          <FilesView
            status={dataStatus}
            offline={offline}
            documents={documents}
            recentlyDownloadedId={recentlyDownloadedId}
            onRetry={() => setReloadKey((k) => k + 1)}
            onPreview={(doc) => setPreviewDoc(doc)}
            onDownload={handleDownload}
            onBackToChat={() => changeTab('chat')}
          />
        </div>
      </div>

      <BottomTabs
        role={role}
        tab={tab}
        onChange={changeTab}
        approveCount={waiting.length}
        filesCount={documents.length}
      />

      <EditDraftModal draft={editingDraft} onClose={() => setEditingDraft(null)} onSave={handleSaveEdit} />
      <ReceiptCameraModal open={cameraOpen} onClose={() => setCameraOpen(false)} onRead={handleReceiptRead} />
      <DocumentPreviewModal
        document={previewDoc}
        onClose={() => setPreviewDoc(null)}
        onDownload={handleDownload}
      />

      {toast && (
        <div
          role="status"
          aria-live="polite"
          className="fixed inset-x-3 bottom-[84px] z-40 mx-auto max-w-lg border-2 border-[#072642] bg-[#072642] px-3.5 py-3 text-white shadow-xl"
        >
          <div className="flex items-start gap-2.5">
            {toast.tone === 'success' ? (
              <CheckCircle2 className="mt-0.5 h-5 w-5 shrink-0 text-[#4ADE80]" aria-hidden="true" />
            ) : toast.tone === 'warning' ? (
              <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0 text-[#FBBF24]" aria-hidden="true" />
            ) : (
              <Info className="mt-0.5 h-5 w-5 shrink-0 text-[#7DD3FC]" aria-hidden="true" />
            )}
            <p className="min-w-0 flex-1 text-sm font-semibold leading-snug">{toast.message}</p>
            <button
              type="button"
              onClick={() => setToast(null)}
              aria-label="Dismiss"
              className="inline-flex h-11 w-11 shrink-0 items-center justify-center text-white/80 hover:bg-white/10 hover:text-white"
            >
              <X className="h-4 w-4" />
            </button>
          </div>
          {(toast.onUndo || toast.onAction) && (
            <div className="mt-2 flex gap-2">
              {toast.onUndo && (
                <button
                  type="button"
                  onClick={() => {
                    toast.onUndo?.();
                    setToast(null);
                  }}
                  className="inline-flex min-h-[44px] flex-1 items-center justify-center gap-1.5 border border-[#FBBF24] bg-[#FBBF24] px-3 text-sm font-bold text-[#072642] transition hover:bg-[#F59E0B]"
                >
                  <RotateCcw className="h-4 w-4" aria-hidden="true" />
                  {toast.undoLabel}
                </button>
              )}
              {toast.onAction && (
                <button
                  type="button"
                  onClick={() => {
                    toast.onAction?.();
                    setToast(null);
                  }}
                  className="inline-flex min-h-[44px] flex-1 items-center justify-center border border-[#7DD3FC] bg-[#0F4C81] px-3 text-sm font-bold text-white transition hover:bg-[#1D6FD8]"
                >
                  {toast.actionLabel}
                </button>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
}

export default App;

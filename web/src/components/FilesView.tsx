import { CheckCircle2, Download, Eye, FileText, FolderOpen } from 'lucide-react';
import type { DownloadableDocument } from '../data/mockBookkeepingData';
import { EmptyBlock, ErrorBlock, LoadingBlock, OfflineNote } from './StateBlocks';
import type { DataStatus } from './StatusStrips';

interface FilesViewProps {
  status: DataStatus;
  offline: boolean;
  documents: DownloadableDocument[];
  recentlyDownloadedId: string | null;
  onRetry: () => void;
  onPreview: (doc: DownloadableDocument) => void;
  onDownload: (doc: DownloadableDocument) => void;
  onBackToChat: () => void;
}

export function FilesView({
  status,
  offline,
  documents,
  recentlyDownloadedId,
  onRetry,
  onPreview,
  onDownload,
  onBackToChat,
}: FilesViewProps) {
  return (
    <section id="section-documents" aria-labelledby="files-heading" className="arch-sheet arch-corners bg-white">
      <div className="flex items-center justify-between gap-2 bg-[#0F4C81] px-3.5 py-2.5 text-white">
        <div className="flex items-center gap-2.5">
          <FolderOpen className="h-5 w-5 text-[#9ED4FA]" aria-hidden="true" />
          <div>
            <p className="font-mono-tech text-[11px] font-bold uppercase tracking-widest text-[#9ED4FA]">
              04 · Files
            </p>
            <h2 id="files-heading" className="font-display text-lg font-bold leading-tight">
              Documents Ready
            </h2>
          </div>
        </div>
        <span className="border border-white/40 bg-white/10 px-2 py-1 font-mono-tech text-xs font-bold">
          {documents.length}
        </span>
      </div>

      {offline && status === 'ready' && (
        <OfflineNote text="You are offline. You can look at a file, but downloading needs a connection." />
      )}

      {status === 'loading' && <LoadingBlock label="Loading documents…" rows={3} />}
      {status === 'error' && (
        <ErrorBlock
          title="Could not load your documents"
          body="Something went wrong on our side. Nothing was lost."
          onRetry={onRetry}
        />
      )}

      {status === 'ready' && documents.length === 0 && (
        <EmptyBlock
          icon={<FileText className="h-6 w-6" aria-hidden="true" />}
          title="No documents yet"
          body="When a report is ready, it shows up here."
        />
      )}

      {status === 'ready' && documents.length > 0 && (
        <ul className="divide-y-2 divide-[#D4E2EF]">
          {documents.map((doc) => {
            const saved = recentlyDownloadedId === doc.id;
            return (
              <li key={doc.id} className="p-3.5">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="border border-[#0F4C81]/50 bg-[#EDF4FB] px-2 py-0.5 font-mono-tech text-[11px] font-bold uppercase tracking-wider text-[#0F4C81]">
                    {doc.fileFormat} · {doc.fileSize}
                  </span>
                  {doc.formCode && (
                    <span className="border border-[#0F4C81] bg-white px-2 py-0.5 font-mono-tech text-[11px] font-bold uppercase tracking-wider text-[#0F4C81]">
                      Form {doc.formCode}
                    </span>
                  )}
                </div>
                <h3 className="mt-1.5 font-display text-base font-bold leading-snug text-[#072642]">{doc.title}</h3>
                <p className="text-sm font-medium leading-snug text-[#435A70]">{doc.plainEnglishSubtitle}</p>
                <p className="mt-0.5 font-mono-tech text-xs font-semibold text-[#435A70]">{doc.period}</p>

                <div className="mt-3 grid grid-cols-2 gap-2">
                  <button
                    type="button"
                    onClick={() => onPreview(doc)}
                    className="inline-flex min-h-[52px] items-center justify-center gap-1.5 border-2 border-[#0F4C81] bg-white px-3 text-base font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB] active:translate-y-[1px]"
                  >
                    <Eye className="h-4 w-4 stroke-[2.3]" aria-hidden="true" />
                    Preview
                  </button>
                  <button
                    type="button"
                    data-action="download"
                    onClick={() => onDownload(doc)}
                    className={`inline-flex min-h-[52px] items-center justify-center gap-1.5 border-2 px-3 text-base font-bold text-white transition active:translate-y-[1px] ${
                      saved
                        ? 'border-[#0E7A4D] bg-[#0E7A4D]'
                        : 'border-[#0F4C81] bg-[#0F4C81] shadow-[0_2px_0_#072642] hover:bg-[#0A3861]'
                    }`}
                  >
                    {saved ? (
                      <>
                        <CheckCircle2 className="h-4 w-4 stroke-[2.4]" aria-hidden="true" />
                        Saved
                      </>
                    ) : (
                      <>
                        <Download className="h-4 w-4 stroke-[2.4]" aria-hidden="true" />
                        Download
                      </>
                    )}
                  </button>
                </div>
              </li>
            );
          })}
        </ul>
      )}

      {status === 'ready' && (
        <div className="border-t-2 border-[#D4E2EF] p-3">
          <button
            type="button"
            onClick={onBackToChat}
            className="min-h-[52px] w-full border-2 border-[#0F4C81] bg-white px-4 text-base font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB]"
          >
            Back to chat
          </button>
        </div>
      )}
    </section>
  );
}

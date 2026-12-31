import React, { useEffect } from 'react';
import { Download, FileSpreadsheet, X } from 'lucide-react';
import { DownloadableDocument, SHOP_INFO } from '../data/mockBookkeepingData';

interface DocumentPreviewModalProps {
  document: DownloadableDocument | null;
  onClose: () => void;
  onDownload: (doc: DownloadableDocument) => void;
}

export const DocumentPreviewModal: React.FC<DocumentPreviewModalProps> = ({
  document: doc,
  onClose,
  onDownload,
}) => {
  useEffect(() => {
    if (!doc) return;
    const handleKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', handleKey);
    return () => window.removeEventListener('keydown', handleKey);
  }, [doc, onClose]);

  if (!doc) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-end justify-center bg-[#072642]/70 p-0 backdrop-blur-[2px] sm:items-center sm:p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="doc-preview-title"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="arch-sheet arch-corners flex max-h-[90vh] w-full max-w-2xl flex-col bg-white">
        <div className="flex items-center justify-between border-b-2 border-[#0F4C81] bg-[#0F4C81] px-4 py-3 text-white">
          <div className="flex items-center gap-2.5">
            <FileSpreadsheet className="h-5 w-5 text-[#9ED4FA]" aria-hidden="true" />
            <div>
              <p className="font-mono-tech text-[10px] font-bold uppercase tracking-widest text-[#9ED4FA]">
                {SHOP_INFO.shortName} · {doc.fileFormat} · {doc.period}
              </p>
              <h2 id="doc-preview-title" className="font-display text-lg font-bold">
                {doc.title}
              </h2>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close document preview"
            className="inline-flex h-11 w-11 items-center justify-center border border-white/40 bg-white/10 text-white transition hover:bg-white/20"
          >
            <X className="h-6 w-6" />
          </button>
        </div>

        <div className="overflow-y-auto p-4 space-y-4">
          <p className="text-sm font-medium text-[#072642]">{doc.plainEnglishSubtitle}</p>

          {/* Phone: one small card per row, so no column is hidden off-screen */}
          <ul className="space-y-2 sm:hidden" aria-label="Rows in this file">
            {doc.previewRows.map((row, rowIdx) => (
              <li key={rowIdx} className="border-2 border-[#0F4C81]/30 bg-white">
                <dl className="divide-y divide-[#E4EDF5]">
                  {row.map((cell, cellIdx) => (
                    <div key={cellIdx} className="flex items-start justify-between gap-3 px-3 py-2">
                      <dt className="font-mono-tech text-[11px] font-semibold uppercase tracking-wider text-[#435A70]">
                        {doc.previewColumns[cellIdx]}
                      </dt>
                      <dd className="text-right text-sm font-semibold text-[#072642]">{cell}</dd>
                    </div>
                  ))}
                </dl>
              </li>
            ))}
          </ul>

          {/* Wider screens: the full table */}
          <div className="hidden overflow-x-auto border-2 border-[#0F4C81]/30 sm:block">
            <table className="w-full border-collapse text-left text-xs sm:text-sm">
              <thead>
                <tr className="border-b-2 border-[#0F4C81] bg-[#EDF4FB] font-mono-tech text-[11px] font-bold uppercase text-[#0F4C81]">
                  {doc.previewColumns.map((col) => (
                    <th key={col} className="px-3 py-2.5 whitespace-nowrap">
                      {col}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody className="divide-y divide-[#D4E2EF]">
                {doc.previewRows.map((row, rowIdx) => (
                  <tr key={rowIdx} className="odd:bg-white even:bg-[#F8FBFD]">
                    {row.map((cell, cellIdx) => (
                      <td
                        key={cellIdx}
                        className={`px-3 py-2.5 font-medium text-[#072642] ${
                          cell.includes('₱') || cell.includes('#') ? 'peso-num whitespace-nowrap' : ''
                        }`}
                      >
                        {cell}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          <div className="border-l-4 border-[#0E7A4D] bg-[#E6F6EE] px-3.5 py-2.5 text-sm text-[#072642]">
            <span className="font-bold text-[#095937]">Tip: </span>
            {doc.plainEnglishTip}
          </div>
        </div>

        <div className="grid grid-cols-1 gap-2.5 border-t-2 border-[#D4E2EF] bg-[#F7FAFD] p-4 sm:grid-cols-2">
          <button
            type="button"
            onClick={onClose}
            className="min-h-[50px] w-full border-2 border-[#0F4C81] bg-white px-4 text-base font-bold text-[#0F4C81] transition hover:bg-[#EDF4FB]"
          >
            Close preview
          </button>
          <button
            type="button"
            onClick={() => onDownload(doc)}
            className="inline-flex min-h-[50px] w-full items-center justify-center gap-2 border-2 border-[#0F4C81] bg-[#0F4C81] px-4 text-base font-bold text-white shadow-[0_2px_0_#072642] transition hover:bg-[#0A3861]"
          >
            <Download className="h-5 w-5" aria-hidden="true" />
            Download {doc.fileFormat === 'CSV' ? 'CSV' : 'Sheet'}
          </button>
        </div>
      </div>
    </div>
  );
};

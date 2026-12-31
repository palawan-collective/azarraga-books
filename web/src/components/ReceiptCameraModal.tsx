import { useEffect, useRef, useState } from 'react';
import { Camera, Check, ScanLine, Upload, X } from 'lucide-react';
import { formatPeso, MOCK_RECEIPTS, MockReceipt } from '../data/mockBookkeepingData';

interface ReceiptCameraModalProps {
  open: boolean;
  onClose: () => void;
  onRead: (receipt: MockReceipt, imageDataUrl?: string) => void;
}

export function ReceiptCameraModal({ open, onClose, onRead }: ReceiptCameraModalProps) {
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [selected, setSelected] = useState<MockReceipt>(MOCK_RECEIPTS[0]);
  const [photoUrl, setPhotoUrl] = useState<string | null>(null);
  const [photoName, setPhotoName] = useState<string | null>(null);

  useEffect(() => {
    if (!open) {
      setPhotoUrl(null);
      setPhotoName(null);
    }
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, onClose]);

  if (!open) return null;

  const handleFile = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    setPhotoName(file.name);
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') setPhotoUrl(reader.result);
    };
    reader.readAsDataURL(file);
  };

  const blurry = selected.quality === 'blurry';

  return (
    <div
      className="fixed inset-0 z-50 flex items-end justify-center bg-[#072642]/75 backdrop-blur-[2px] sm:items-center sm:p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="camera-modal-title"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="arch-sheet arch-corners flex max-h-[94vh] w-full max-w-lg flex-col bg-white">
        <div className="flex items-center justify-between gap-3 border-b-2 border-[#0F4C81] bg-[#0F4C81] px-4 py-3 text-white">
          <div className="flex items-center gap-2.5">
            <Camera className="h-5 w-5 text-[#9ED4FA]" aria-hidden="true" />
            <div>
              <p className="font-mono-tech text-[11px] font-bold uppercase tracking-widest text-[#9ED4FA]">
                Receipt photo
              </p>
              <h2 id="camera-modal-title" className="font-display text-lg font-bold leading-tight">
                Scan a receipt
              </h2>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close"
            className="inline-flex h-12 w-12 shrink-0 items-center justify-center border border-white/40 bg-white/10 transition hover:bg-white/20"
          >
            <X className="h-6 w-6" />
          </button>
        </div>

        <div className="space-y-4 overflow-y-auto p-4">
          <input ref={fileInputRef} type="file" accept="image/*" capture="environment" onChange={handleFile} className="hidden" />
          <button
            type="button"
            onClick={() => fileInputRef.current?.click()}
            className="flex min-h-[60px] w-full items-center justify-center gap-2.5 border-2 border-dashed border-[#0F4C81] bg-[#F2F7FC] px-4 py-3 text-base font-bold text-[#0F4C81] transition hover:bg-[#E4EFFA]"
          >
            <Upload className="h-5 w-5 shrink-0" aria-hidden="true" />
            <span className="text-left">
              {photoName ? `Photo chosen: ${photoName}` : 'Take a photo or choose one from your phone'}
            </span>
          </button>

          {/* Viewfinder */}
          <div className="relative border-2 border-[#0F4C81] bg-[#092036] p-4">
            <div className="pointer-events-none absolute left-2 top-2 h-4 w-4 border-l-2 border-t-2 border-[#67C6F5]" />
            <div className="pointer-events-none absolute right-2 top-2 h-4 w-4 border-r-2 border-t-2 border-[#67C6F5]" />
            <div className="pointer-events-none absolute bottom-2 left-2 h-4 w-4 border-b-2 border-l-2 border-[#67C6F5]" />
            <div className="pointer-events-none absolute bottom-2 right-2 h-4 w-4 border-b-2 border-r-2 border-[#67C6F5]" />

            {photoUrl ? (
              <div className="flex flex-col items-center">
                <img
                  src={photoUrl}
                  alt="Your receipt photo"
                  className={`max-h-48 w-auto border border-white/20 object-contain ${blurry ? 'blur-[1.5px]' : ''}`}
                />
              </div>
            ) : (
              <div
                className={`mx-auto max-w-sm border border-[#CBD5E1] bg-[#FFFDF7] px-4 py-3 text-[#072642] shadow-md ${
                  blurry ? 'blur-[1.6px]' : ''
                }`}
                aria-label={`Sample receipt from ${selected.supplier}`}
              >
                <div className="border-b border-dashed border-[#94A3B8] pb-2 text-center">
                  <p className="font-mono-tech text-xs font-bold uppercase tracking-wider text-[#0F4C81]">
                    {selected.supplier}
                  </p>
                  <p className="text-[11px] text-[#435A70]">{selected.location}</p>
                  <p className="mt-1 font-mono-tech text-[11px] font-semibold">
                    Receipt {selected.receiptNo} · {selected.date}
                  </p>
                </div>
                <div className="mt-2 space-y-1.5 text-xs">
                  {selected.items.map((item) => (
                    <div key={item.name} className="flex items-start justify-between gap-2">
                      <span className="font-medium leading-tight">
                        {item.name} <span className="text-[#435A70]">({item.qty})</span>
                      </span>
                      <span className="peso-num shrink-0 font-bold">{formatPeso(item.amount)}</span>
                    </div>
                  ))}
                </div>
                <div className="mt-2 space-y-1 border-t border-dashed border-[#94A3B8] pt-2">
                  <div className="flex justify-between text-xs text-[#435A70]">
                    <span>VAT included</span>
                    <span className="peso-num font-semibold">{formatPeso(selected.vatCentavos)}</span>
                  </div>
                  <div className="flex justify-between text-sm font-bold">
                    <span>TOTAL PAID</span>
                    <span className="peso-num text-base">{formatPeso(selected.totalCentavos)}</span>
                  </div>
                </div>
              </div>
            )}

            <p className="mt-2.5 flex items-center gap-1.5 font-mono-tech text-xs text-[#9ED4FA]">
              <ScanLine className="h-3.5 w-3.5" aria-hidden="true" />
              Lay the receipt flat in bright light
            </p>
          </div>

          {/* Mock outcomes */}
          <fieldset>
            <legend className="font-mono-tech text-xs font-bold uppercase tracking-wider text-[#435A70]">
              Test how the reading goes (mock)
            </legend>
            <div className="mt-2 space-y-2">
              {MOCK_RECEIPTS.map((r) => {
                const active = selected.id === r.id;
                return (
                  <button
                    key={r.id}
                    type="button"
                    data-receipt={r.id}
                    aria-pressed={active}
                    onClick={() => setSelected(r)}
                    className={`flex min-h-[60px] w-full items-center justify-between gap-3 border-2 px-3.5 py-2.5 text-left transition ${
                      active
                        ? 'border-[#0F4C81] bg-[#EDF5FC]'
                        : 'border-[#C2D4E6] bg-white hover:bg-[#F6FAFD]'
                    }`}
                  >
                    <span className="min-w-0">
                      <span className="block text-[15px] font-bold text-[#072642]">{r.pickerTitle}</span>
                      <span className="block text-xs font-semibold text-[#435A70]">{r.pickerHint}</span>
                      <span className="block truncate text-xs font-medium text-[#435A70]">
                        {r.supplier} · {formatPeso(r.totalCentavos)}
                      </span>
                    </span>
                    {active && (
                      <span className="inline-flex h-7 w-7 shrink-0 items-center justify-center bg-[#0F4C81] text-white">
                        <Check className="h-4 w-4" aria-hidden="true" />
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          </fieldset>
        </div>

        <div className="border-t-2 border-[#D4E2EF] bg-[#F7FAFD] p-4">
          <button
            type="button"
            data-action="read-receipt"
            onClick={() => onRead(selected, photoUrl || undefined)}
            className="inline-flex min-h-[56px] w-full items-center justify-center gap-2 border-2 border-[#0F4C81] bg-[#0F4C81] px-4 text-base font-bold text-white shadow-[0_2px_0_#072642] transition hover:bg-[#0A3861] active:translate-y-[1px]"
          >
            <ScanLine className="h-5 w-5" aria-hidden="true" />
            Read this receipt
          </button>
        </div>
      </div>
    </div>
  );
}

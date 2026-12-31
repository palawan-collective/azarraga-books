// ─────────────────────────────────────────────────────────────────────────────
// MOCK DATA — Azarraga Glass and Aluminum, Home screen only.
// Everything the screen shows lives in this one file so a real API can replace it.
// All names, TINs, receipts and amounts are obviously fake.
//
// RECONCILED WITH docs/API.md + web/src/types/api.ts (milestone 1a/1b):
//   - Money is WHOLE CENTAVOS (integer i64 on the wire). Every monetary field
//     here is an integer count of centavos and is named *Centavos. Display
//     formatting (formatPeso) converts centavos → ₱ for the screen only.
//   - No "invoice" wording anywhere: documents are quotation / billing
//     statement (contract DocumentKind). This file says "Billing Statement",
//     "Quote", "Sale Draft" only.
//   - Tax regime matches the contract TaxRegime union:
//     'vat' | 'percentage' | 'eight_percent'. The prototype switch only swaps
//     the Q form (2550Q vs 2551Q); the full parameterized TaxProfile
//     (entity_type, employee_count, pay_frequency, offline_quote_required)
//     comes from GET/PUT /tax-profile (owner) when the real API is wired.
//   - Deadlines keep confirmed/unconfirmed status and use valid BIR form
//     codes (plan table + reference corpus: 1601-C, 2550Q, 2551Q, 1701Q,
//     1604-C, 2316, 1701). All demo dates/estimates are UNCONFIRMED sample
//     values — real deadlines come from confirmed rules/ entries only.
//   - Payroll documents (1601-C worksheet, 2316 certificates) are owner-only
//     (ownerOnly flag); staff never sees them. Payroll chat/fast action is
//     owner-only (ROLE_INFO.canSeePayroll; server enforces for real).
//   - Approve is owner-only: the Approve tab is not rendered for staff at all
//     (App.tsx gates it; the server enforces approvals regardless).
//   - Full rename/drop list: docs/API.md §5.
//
// Prototype-only switches (not product fields): ConnectionMode, mock clock.
// ─────────────────────────────────────────────────────────────────────────────

export type Role = 'staff' | 'owner';
export type DraftKind = 'sale' | 'expense' | 'quote';
export type DraftStatus = 'draft' | 'pending_approval' | 'approved' | 'returned' | 'discarded';
export type Confidence = 'high' | 'low';
export type CheckField = 'partyName' | 'date' | 'totalAmountCentavos';
export type ConnectionMode = 'online' | 'slow' | 'offline' | 'error';
export type FormCode = '1601-C' | '1604-C' | '2316' | '2550Q' | '2551Q' | '1701Q' | '1701';
export type FastId = 'quote' | 'sale' | 'due' | 'unpaid' | 'payroll' | 'documents';

/** Contract TaxRegime (docs/API.md §3.4): VAT | percentage tax | 8% option. */
export type TaxRegime = 'vat' | 'percentage' | 'eight_percent';

export interface DuplicateHint {
  matchLabel: string;
  matchDate: string;
  matchCentavos: number;
  resolution?: 'kept_both';
}

export interface DraftEntry {
  id: string;
  kind: DraftKind;
  status: DraftStatus;
  partyName: string;
  partyTin: string;
  date: string;
  itemDescription: string;
  quantity: number;
  unitLabel: string;
  unitPriceCentavos: number;
  netAmountCentavos: number;
  taxLabel: string;
  taxAmountCentavos: number;
  totalAmountCentavos: number;
  paymentMethod: string;
  referenceNo: string;
  birCategory: string;
  plainEnglishNote: string;
  submittedBy: string;
  submittedAt: string;
  receiptPhotoLabel?: string;
  confidence: Confidence;
  confidenceNote?: string;
  uncertainFields: CheckField[];
  checked: boolean;
  duplicate?: DuplicateHint;
}

export type DraftSeed = Omit<DraftEntry, 'id' | 'status' | 'submittedAt' | 'submittedBy'>;

export interface InfoCardRow {
  label: string;
  sub?: string;
  value: string;
  tone?: 'normal' | 'warn';
}

export interface InfoCard {
  title: string;
  subtitle?: string;
  rows: InfoCardRow[];
  footnote?: string;
}

export interface ChatAction {
  id: 'open-approve' | 'open-files';
  label: string;
}

export type ChatInput =
  | { kind: 'text'; text: string }
  | { kind: 'fast'; id: FastId }
  | { kind: 'receipt'; receiptId: string; imageDataUrl?: string }
  | { kind: 'explain'; deadlineId: string };

export interface ChatMessage {
  id: string;
  sender: 'user' | 'assistant';
  text: string;
  timestamp: string;
  input?: ChatInput;
  delivery?: 'sent' | 'failed_offline' | 'failed_error';
  receiptThumb?: { label: string; imageDataUrl?: string };
  draftId?: string;
  infoCard?: InfoCard;
  notAllowed?: { title: string; reason: string };
  actions?: ChatAction[];
}

export interface MockReply {
  text: string;
  draft?: DraftSeed;
  infoCard?: InfoCard;
  notAllowed?: { title: string; reason: string };
  actions?: ChatAction[];
}

export interface BirDeadline {
  id: string;
  formCode: FormCode;
  dueISO: string;
  title: string;
  plain: string;
  estimatedCentavos: number | null;
  status: 'confirmed' | 'unconfirmed';
  explain: string;
}

export interface DownloadableDocument {
  id: string;
  title: string;
  plainEnglishSubtitle: string;
  period: string;
  fileFormat: 'CSV' | 'PRINTABLE SHEET';
  fileSize: string;
  filename: string;
  mimeType: string;
  formCode?: FormCode;
  generatedDate: string;
  previewColumns: string[];
  previewRows: string[][];
  plainEnglishTip: string;
  /** Payroll-related documents: owner only (staff never sees them). */
  ownerOnly?: boolean;
}

export interface MockReceipt {
  id: string;
  quality: 'clear' | 'blurry' | 'duplicate';
  pickerTitle: string;
  pickerHint: string;
  supplier: string;
  location: string;
  receiptNo: string;
  date: string;
  items: { name: string; qty: string; amountCentavos: number }[];
  vatCentavos: number;
  totalCentavos: number;
  seed: DraftSeed;
}

// ─── Shop + roles ────────────────────────────────────────────────────────────

export const SHOP_INFO = {
  name: 'Azarraga Glass and Aluminum',
  shortName: 'AZARRAGA G&A',
  city: 'Puerto Princesa City, Palawan',
  location: 'Puerto Princesa City, Palawan, Philippines',
  sheetCode: 'SHEET H-01 · HOME',
  todayLabel: 'May 18, 2026',
  todayISO: '2026-05-18',
};

export const ROLE_INFO: Record<
  Role,
  { label: string; person: string; canApprove: boolean; canSeePayroll: boolean; blurb: string }
> = {
  staff: {
    label: 'Shop Staff',
    person: 'Ben Sample',
    canApprove: false,
    canSeePayroll: false,
    blurb: 'You make drafts. The owner approves them.',
  },
  owner: {
    label: 'Owner',
    person: 'Owner',
    canApprove: true,
    canSeePayroll: true,
    blurb: 'You can approve drafts.',
  },
};

export const PAYMENT_METHODS = [
  'Cash',
  'GCash',
  'Bank transfer (BDO)',
  'Bank transfer (LandBank)',
  '50% down, balance on install',
  'Supplier terms (15 days)',
];
// Kept so the edit sheet keeps working with its original import name.
export const FAKE_PAYMENT_METHODS = PAYMENT_METHODS;

// ─── Helpers ─────────────────────────────────────────────────────────────────

/**
 * Display-only formatter: centavos (integer) → ₱ string for the screen.
 * The contract value stays whole centavos; this never feeds the API.
 */
export function formatPeso(centavos: number): string {
  const abs = Math.abs(centavos);
  const pesos = Math.floor(abs / 100);
  const cents = abs % 100;
  const formatted = `${pesos.toLocaleString('en-PH')}.${String(cents).padStart(2, '0')}`;
  return centavos < 0 ? `-₱${formatted}` : `₱${formatted}`;
}

/**
 * VAT-inclusive split in whole centavos (integer arithmetic, no float money):
 * gross = net × 1.12  →  net = gross × 25 / 28, tax = gross − net.
 */
function splitVat(grossCentavos: number): { netAmountCentavos: number; taxAmountCentavos: number } {
  const netAmountCentavos = Math.floor((grossCentavos * 25) / 28);
  return { netAmountCentavos, taxAmountCentavos: grossCentavos - netAmountCentavos };
}

export function recalculateDraftAmounts(
  _draft: DraftEntry,
  quantity: number,
  unitPriceCentavos: number
): Pick<
  DraftEntry,
  'quantity' | 'unitPriceCentavos' | 'netAmountCentavos' | 'taxAmountCentavos' | 'totalAmountCentavos'
> {
  const safeQty = Math.max(1, Number.isFinite(quantity) ? Math.trunc(quantity) : 1);
  const safeUnit = Math.max(0, Number.isFinite(unitPriceCentavos) ? Math.trunc(unitPriceCentavos) : 0);
  const totalAmountCentavos = safeQty * safeUnit;
  return {
    quantity: safeQty,
    unitPriceCentavos: safeUnit,
    totalAmountCentavos,
    ...splitVat(totalAmountCentavos),
  };
}

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

export function daysFromToday(iso: string): number {
  const [y, m, d] = iso.split('-').map(Number);
  const [ty, tm, td] = SHOP_INFO.todayISO.split('-').map(Number);
  return Math.round((Date.UTC(y, m - 1, d) - Date.UTC(ty, tm - 1, td)) / 86400000);
}

export function relativeDueLabel(days: number): string {
  if (days === 0) return 'Today';
  if (days === 1) return 'Tomorrow';
  if (days > 0) return `In ${days} days`;
  return `${Math.abs(days)} days late`;
}

export function monthDay(iso: string): { month: string; day: string } {
  const [, m, d] = iso.split('-').map(Number);
  return { month: MONTHS[m - 1], day: String(d) };
}

export const TAX_LABEL: Record<DraftKind, string> = {
  sale: '12% VAT (included)',
  expense: '12% VAT paid (included)',
  quote: 'Est. 12% VAT (included)',
};

/** Book categories offered in the edit sheet. Every seed above uses one of these. */
export const BOOK_CATEGORIES: Record<DraftKind, string[]> = {
  sale: ['Glass & aluminum sales (VAT)', 'Installation & repair labor (VAT)'],
  expense: [
    'Materials & aluminum profiles',
    'Materials & glass supplies',
    'Shop supplies & sealants',
    'Delivery, fuel & trucking',
    'Shop rent, power & water',
  ],
  quote: ['Quote only (not a sale yet)'],
};

type SeedInput = Omit<
  DraftSeed,
  'netAmountCentavos' | 'taxAmountCentavos' | 'taxLabel' | 'confidence' | 'uncertainFields' | 'checked'
> &
  Partial<Pick<DraftSeed, 'confidence' | 'uncertainFields' | 'confidenceNote' | 'duplicate'>>;

function seed(s: SeedInput): DraftSeed {
  return {
    confidence: 'high',
    uncertainFields: [],
    checked: false,
    taxLabel: TAX_LABEL[s.kind],
    ...splitVat(s.totalAmountCentavos),
    ...s,
  };
}

let draftCounter = 41;
let saleCounter = 417;
let quoteCounter = 88;

// Mock clock: every device shows the same times (never the real clock).
const MOCK_CLOCK_START = 9 * 60 + 41; // 9:41 AM on the mock date
let mockMinutes = MOCK_CLOCK_START;

/** Next mock time of day, one minute later each call. */
export function nextMockTime(): string {
  mockMinutes += 1;
  const h24 = Math.floor(mockMinutes / 60) % 24;
  const m = mockMinutes % 60;
  const h12 = ((h24 + 11) % 12) + 1;
  return `${h12}:${String(m).padStart(2, '0')} ${h24 >= 12 ? 'PM' : 'AM'}`;
}

/** Puts the clock and the numbering back to the start (used by "Reset demo"). */
export function resetMockSequence(): void {
  mockMinutes = MOCK_CLOCK_START;
  draftCounter = 41;
  saleCounter = 417;
  quoteCounter = 88;
}

export function nextDraftId(): string {
  draftCounter += 1;
  return `DRF-${String(draftCounter).padStart(3, '0')}`;
}
function nextSaleRef(): string {
  saleCounter += 1;
  return `Sale Draft SD-${String(saleCounter).padStart(4, '0')}`;
}
function nextQuoteRef(): string {
  quoteCounter += 1;
  return `Quote QT-${String(quoteCounter).padStart(3, '0')}`;
}

export type SendBlocker = 'check_values' | 'duplicate';

export function getSendBlockers(d: DraftEntry): SendBlocker[] {
  const out: SendBlocker[] = [];
  if (d.confidence === 'low' && !d.checked) out.push('check_values');
  if (d.duplicate && d.duplicate.resolution !== 'kept_both') out.push('duplicate');
  return out;
}

// ─── Deadlines (plan form codes only; all unconfirmed until the accountant) ──

/** Every deadline the mock knows about. Which three show depends on the tax regime. */
export const ALL_DEADLINES: BirDeadline[] = [
  {
    id: 'dl-1601c',
    formCode: '1601-C',
    dueISO: '2026-06-10',
    title: 'Tax held from staff pay',
    plain: 'Send the tax we held back from staff pay this month.',
    estimatedCentavos: 262000,
    status: 'unconfirmed',
    explain:
      'Form 1601-C is the monthly report of tax we held back from staff pay. It is only a guess until your bookkeeper confirms the date and the amount.',
  },
  {
    id: 'dl-2550q',
    formCode: '2550Q',
    dueISO: '2026-07-25',
    title: 'Quarterly VAT',
    plain: 'Report April to June sales and pay the VAT.',
    estimatedCentavos: 4284000,
    status: 'unconfirmed',
    explain:
      'Form 2550Q is the quarterly VAT report. It adds up the VAT on your sales and takes away the VAT you paid on purchases. The estimate only uses drafts the owner has approved.',
  },
  {
    id: 'dl-2551q',
    formCode: '2551Q',
    dueISO: '2026-07-25',
    title: 'Quarterly percentage tax',
    plain: 'Report April to June sales and pay the percentage tax.',
    estimatedCentavos: 1164000,
    status: 'unconfirmed',
    explain:
      'Form 2551Q is the quarterly percentage tax report. Shops that are not VAT-registered pay a percentage of their sales instead of VAT. The estimate only uses drafts the owner has approved.',
  },
  {
    id: 'dl-1701q',
    formCode: '1701Q',
    dueISO: '2026-08-15',
    title: 'Quarterly income tax',
    plain: 'Pay income tax on what the shop earned April to June.',
    estimatedCentavos: 1960000,
    status: 'unconfirmed',
    explain:
      'Form 1701Q is the quarterly income tax. It looks at sales minus approved expenses so far this year. The more receipts you record, the better the estimate.',
  },
];

/**
 * The next three deadlines for a regime. VAT shows 2550Q; percentage tax and
 * the 8% option show 2551Q until the accountant confirms otherwise (rules
 * gate — nothing here is confirmed yet). Same list, same dates, every device.
 */
export function getDeadlines(regime: TaxRegime): BirDeadline[] {
  const wanted =
    regime === 'vat'
      ? ['dl-1601c', 'dl-2550q', 'dl-1701q']
      : ['dl-1601c', 'dl-2551q', 'dl-1701q'];
  return wanted
    .map((id) => ALL_DEADLINES.find((d) => d.id === id))
    .filter((d): d is BirDeadline => d !== undefined);
}

// ─── Unpaid Billing Statements + payroll + sales (mock numbers, centavos) ────

export const SALES_THIS_MONTH_CENTAVOS = 18640000;

export const UNPAID_STATEMENTS = [
  { ref: 'BS-0409', customer: 'Maria Clara Builders', billedCentavos: 3100000, paidCentavos: 1550000, dueISO: '2026-05-26' },
  { ref: 'BS-0412', customer: 'Cardo Dalisay Construction', billedCentavos: 5800000, paidCentavos: 3325000, dueISO: '2026-04-27' },
  { ref: 'BS-0414', customer: 'Ana Santos', billedCentavos: 3700000, paidCentavos: 2250000, dueISO: '2026-05-23' },
];

export const PAYROLL = {
  period: 'May 1 – 15, 2026',
  staff: [
    { name: 'Ben Sample', grossCentavos: 1400000, taxHeldCentavos: 31000 },
    { name: 'Lito Placeholder', grossCentavos: 1300000, taxHeldCentavos: 28000 },
    { name: 'Rey Example', grossCentavos: 1250000, taxHeldCentavos: 41000 },
    { name: 'Nena Sample', grossCentavos: 1250000, taxHeldCentavos: 31000 },
  ],
};

const sumOf = (nums: number[]) => nums.reduce((a, b) => a + b, 0);

// ─── Draft seeds used by the fast buttons ────────────────────────────────────

function saleDoorSeed(): DraftSeed {
  return seed({
    kind: 'sale',
    partyName: 'Juan Dela Cruz',
    partyTin: 'Not given yet',
    date: SHOP_INFO.todayLabel,
    itemDescription: '12mm tempered glass sliding door with aluminum track (supply and install)',
    quantity: 1,
    unitLabel: 'set',
    unitPriceCentavos: 2850000,
    totalAmountCentavos: 2850000,
    paymentMethod: 'GCash',
    referenceNo: nextSaleRef(),
    birCategory: 'Glass & aluminum sales (VAT)',
    plainEnglishNote:
      'Counts as a sale once the owner approves. If the customer pays later, make a Billing Statement.',
  });
}

function quoteStorefrontSeed(): DraftSeed {
  return seed({
    kind: 'quote',
    partyName: 'Maria Clara Builders',
    partyTin: 'Not given yet',
    date: SHOP_INFO.todayLabel,
    itemDescription:
      'Dark bronze aluminum storefront frame with 8mm clear tempered glass panels (3.6m × 2.7m)',
    quantity: 1,
    unitLabel: 'job',
    unitPriceCentavos: 4500000,
    totalAmountCentavos: 4500000,
    paymentMethod: '50% down, balance on install',
    referenceNo: nextQuoteRef(),
    birCategory: 'Quote only (not a sale yet)',
    plainEnglishNote: 'A quote is not a sale yet. No tax is counted until the customer says yes.',
  });
}

// ─── Receipt photos (mock readings: clear, blurry, already recorded) ─────────

export const MOCK_RECEIPTS: MockReceipt[] = [
  {
    id: 'receipt-clear',
    quality: 'clear',
    pickerTitle: 'Clear photo',
    pickerHint: 'Everything is easy to read',
    supplier: 'Biringan Glass & Aluminum Supply',
    location: 'Rizal Ave., Puerto Princesa City',
    receiptNo: '7741',
    date: 'May 18, 2026',
    items: [
      { name: '6mm clear tempered glass (48" × 84")', qty: '2 pcs', amountCentavos: 840000 },
      { name: 'Stainless patch fittings & floor hinge set', qty: '1 set', amountCentavos: 280000 },
    ],
    vatCentavos: 120000,
    totalCentavos: 1120000,
    seed: seed({
      kind: 'expense',
      partyName: 'Biringan Glass & Aluminum Supply',
      partyTin: '312-904-771-000 (sample)',
      date: 'May 18, 2026',
      itemDescription:
        '2 pcs 6mm clear tempered glass (48" × 84") and 1 set stainless patch fittings & floor hinge',
      quantity: 1,
      unitLabel: 'receipt',
      unitPriceCentavos: 1120000,
      totalAmountCentavos: 1120000,
      paymentMethod: 'Cash',
      referenceNo: 'Supplier receipt 7741',
      birCategory: 'Materials & glass supplies',
      plainEnglishNote: 'Read from your photo. The VAT paid on this can lower the VAT we owe.',
      receiptPhotoLabel: 'IMG_RECEIPT_7741.jpg',
    }),
  },
  {
    id: 'receipt-blurry',
    quality: 'blurry',
    pickerTitle: 'Blurry photo',
    pickerHint: 'Total and date are hard to read',
    supplier: 'Nena Cruz Glass & Sealant Depot',
    location: 'San Pedro, Puerto Princesa City',
    receiptNo: '2190',
    date: 'May 17, 2026',
    items: [
      { name: 'Structural black silicone sealant', qty: '18 tubes', amountCentavos: 360000 },
      { name: 'EPDM glazing rubber gasket', qty: '3 rolls', amountCentavos: 105000 },
    ],
    vatCentavos: 49821,
    totalCentavos: 465000,
    seed: seed({
      kind: 'expense',
      partyName: 'Nena Cruz Glass & Sealant Depot',
      partyTin: '509-332-118-000 (sample)',
      date: 'May 17, 2026',
      itemDescription: '18 tubes structural black silicone sealant and 3 rolls EPDM glazing rubber gasket',
      quantity: 1,
      unitLabel: 'receipt',
      unitPriceCentavos: 465000,
      totalAmountCentavos: 465000,
      paymentMethod: 'GCash',
      referenceNo: 'Supplier receipt 2190',
      birCategory: 'Shop supplies & sealants',
      plainEnglishNote: 'The photo was blurry. Check the yellow values against the paper receipt.',
      receiptPhotoLabel: 'IMG_RECEIPT_2190.jpg',
      confidence: 'low',
      uncertainFields: ['totalAmountCentavos', 'date'],
      confidenceNote:
        'The photo is blurry. I read the total as ₱4,650.00, but it could be ₱4,850.00. I am also not sure about the date.',
    }),
  },
  {
    id: 'receipt-duplicate',
    quality: 'duplicate',
    pickerTitle: 'Receipt we may already have',
    pickerHint: 'Same supplier, number and total as before',
    supplier: 'Pedro Penduko Hardware',
    location: 'Malvar St., Puerto Princesa City',
    receiptNo: '3319',
    date: 'May 16, 2026',
    items: [
      { name: '6m silver aluminum bars', qty: '6 pcs', amountCentavos: 432000 },
      { name: 'Weatherproof clear silicone sealant', qty: '12 tubes', amountCentavos: 210000 },
    ],
    vatCentavos: 68786,
    totalCentavos: 642000,
    seed: seed({
      kind: 'expense',
      partyName: 'Pedro Penduko Hardware',
      partyTin: '445-889-012-000 (sample)',
      date: 'May 16, 2026',
      itemDescription: '6 pcs 6m silver aluminum bars and 12 tubes weatherproof clear silicone sealant',
      quantity: 1,
      unitLabel: 'receipt',
      unitPriceCentavos: 642000,
      totalAmountCentavos: 642000,
      paymentMethod: 'Cash',
      referenceNo: 'Supplier receipt 3319',
      birCategory: 'Materials & glass supplies',
      plainEnglishNote: 'We may have recorded this receipt already. Check before you send it.',
      receiptPhotoLabel: 'IMG_RECEIPT_3319.jpg',
      duplicate: {
        matchLabel: 'Pedro Penduko Hardware, receipt 3319',
        matchDate: 'May 16, 2026',
        matchCentavos: 642000,
      },
    }),
  },
];

// ─── Drafts already waiting for the owner ────────────────────────────────────

export const INITIAL_DRAFTS: DraftEntry[] = [
  {
    ...seed({
      kind: 'expense',
      partyName: 'Pedro Penduko Aluminum Trading',
      partyTin: '445-889-012-000 (sample)',
      date: 'May 18, 2026',
      itemDescription: '8 lengths of 6m powder-coated white aluminum profile (Job 204)',
      quantity: 8,
      unitLabel: 'lengths',
      unitPriceCentavos: 185000,
      totalAmountCentavos: 1480000,
      paymentMethod: 'Bank transfer (LandBank)',
      referenceNo: 'Supplier receipt 8814',
      birCategory: 'Materials & aluminum profiles',
      plainEnglishNote: 'Needs the owner to say OK before we record this supplier payment.',
    }),
    id: 'DRF-038',
    status: 'pending_approval',
    submittedBy: 'Ben Sample',
    submittedAt: 'Today, 9:15 AM',
  },
  {
    ...seed({
      kind: 'sale',
      partyName: 'Lorna Placeholder',
      partyTin: 'Not given yet',
      date: 'May 17, 2026',
      itemDescription: '1 aluminum-framed mirror cabinet with 5mm mirror (supply and install)',
      quantity: 1,
      unitLabel: 'set',
      unitPriceCentavos: 860000,
      totalAmountCentavos: 860000,
      paymentMethod: 'Cash',
      referenceNo: 'Sale Draft SD-0416',
      birCategory: 'Glass & aluminum sales (VAT)',
      plainEnglishNote: 'Paid in cash at the shop. Please confirm the amount.',
    }),
    id: 'DRF-039',
    status: 'pending_approval',
    submittedBy: 'Lito Placeholder',
    submittedAt: 'Yesterday, 4:40 PM',
  },
];

// ─── Documents ready to download ─────────────────────────────────────────────

const q1Sales = [
  { ref: 'SD-0211', date: 'Feb 03, 2026', customer: 'Juan Dela Cruz', totalCentavos: 2850000 },
  { ref: 'SD-0245', date: 'Feb 20, 2026', customer: 'Cardo Dalisay Construction', totalCentavos: 5800000 },
  { ref: 'SD-0283', date: 'Mar 11, 2026', customer: 'Maria Clara Builders', totalCentavos: 3650000 },
  { ref: 'SD-0301', date: 'Mar 27, 2026', customer: 'Ana Santos', totalCentavos: 3700000 },
];

export const DOWNLOADABLE_DOCUMENTS: DownloadableDocument[] = [
  {
    id: 'doc-q1-sales',
    title: 'Q1 2026 Sales Summary',
    plainEnglishSubtitle: 'All sales from January to March, ready to check for form 2550Q',
    period: 'Jan 1 – Mar 31, 2026',
    fileFormat: 'CSV',
    fileSize: '18 KB',
    filename: 'Azarraga_Q1_2026_Sales_Summary.csv',
    mimeType: 'text/csv;charset=utf-8;',
    formCode: '2550Q',
    generatedDate: 'May 16, 2026',
    previewColumns: ['Ref', 'Date', 'Customer (sample)', 'Net sales', '12% VAT', 'Total'],
    previewRows: q1Sales.map((s) => {
      const v = splitVat(s.totalCentavos);
      return [s.ref, s.date, s.customer, formatPeso(v.netAmountCentavos), formatPeso(v.taxAmountCentavos), formatPeso(s.totalCentavos)];
    }),
    plainEnglishTip: 'Open this in Excel or Google Sheets, or send it to your bookkeeper.',
  },
  {
    id: 'doc-1601c',
    title: '1601-C Worksheet (draft)',
    plainEnglishSubtitle: 'Tax held from staff pay so far this month',
    period: PAYROLL.period,
    fileFormat: 'PRINTABLE SHEET',
    fileSize: '9 KB',
    filename: 'Azarraga_1601C_Worksheet_May_2026.txt',
    mimeType: 'text/plain;charset=utf-8;',
    formCode: '1601-C',
    generatedDate: 'May 16, 2026',
    previewColumns: ['Staff (sample)', 'Gross pay', 'Tax held', 'Pay after tax'],
    previewRows: PAYROLL.staff.map((p) => [
      p.name,
      formatPeso(p.grossCentavos),
      formatPeso(p.taxHeldCentavos),
      formatPeso(p.grossCentavos - p.taxHeldCentavos),
    ]),
    plainEnglishTip: 'This is a worksheet, not the BIR form. Your bookkeeper fills in the real form.',
    ownerOnly: true,
  },
  {
    id: 'doc-unpaid',
    title: 'Unpaid Billing Statements',
    plainEnglishSubtitle: 'Who still owes the shop money, as of May 18',
    period: 'As of May 18, 2026',
    fileFormat: 'CSV',
    fileSize: '6 KB',
    filename: 'Azarraga_Unpaid_Billing_Statements.csv',
    mimeType: 'text/csv;charset=utf-8;',
    generatedDate: 'May 18, 2026',
    previewColumns: ['Billing Statement', 'Customer (sample)', 'Billed', 'Paid so far', 'Balance', 'When due'],
    previewRows: UNPAID_STATEMENTS.map((u) => [
      u.ref,
      u.customer,
      formatPeso(u.billedCentavos),
      formatPeso(u.paidCentavos),
      formatPeso(u.billedCentavos - u.paidCentavos),
      relativeDueLabel(daysFromToday(u.dueISO)),
    ]),
    plainEnglishTip: 'Use this list when you call or message customers about what they still owe.',
  },
  {
    id: 'doc-2316',
    title: '2316 Pay Certificates · 2025',
    plainEnglishSubtitle: 'One paper per staff member: yearly pay and tax held',
    period: 'Jan 1 – Dec 31, 2025',
    fileFormat: 'PRINTABLE SHEET',
    fileSize: '24 KB',
    filename: 'Azarraga_2316_Certificates_2025.txt',
    mimeType: 'text/plain;charset=utf-8;',
    formCode: '2316',
    generatedDate: 'Jan 20, 2026',
    previewColumns: ['Staff (sample)', '2025 pay', '2025 tax held', 'Status'],
    previewRows: [
      ['Ben Sample', formatPeso(16800000), formatPeso(372000), 'Ready to print'],
      ['Lito Placeholder', formatPeso(15600000), formatPeso(336000), 'Ready to print'],
      ['Rey Example', formatPeso(15000000), formatPeso(492000), 'Ready to print'],
      ['Nena Sample', formatPeso(15000000), formatPeso(372000), 'Ready to print'],
    ],
    plainEnglishTip: 'Print one copy for each staff member and keep one copy in the shop.',
    ownerOnly: true,
  },
];

/**
 * The documents for a regime and role. Only the Q1 sales file changes
 * (2550Q for VAT, 2551Q for percentage tax / 8% option). Payroll documents
 * are owner-only — staff never sees them.
 */
export function getDocuments(regime: TaxRegime, role: Role): DownloadableDocument[] {
  const base =
    regime === 'vat'
      ? DOWNLOADABLE_DOCUMENTS
      : DOWNLOADABLE_DOCUMENTS.map((doc) =>
          doc.id !== 'doc-q1-sales'
            ? doc
            : {
                ...doc,
                plainEnglishSubtitle: 'All sales from January to March, ready to check for form 2551Q',
                formCode: '2551Q' as FormCode,
                previewColumns: ['Ref', 'Date', 'Customer (sample)', 'Total sales'],
                previewRows: q1Sales.map((s) => [s.ref, s.date, s.customer, formatPeso(s.totalCentavos)]),
              }
        );
  return role === 'owner' ? base : base.filter((doc) => !doc.ownerOnly);
}

export function buildDocumentFileContent(doc: DownloadableDocument): string {
  if (doc.fileFormat === 'CSV') {
    const esc = (c: string) => `"${c.replace(/"/g, '""')}"`;
    const header = doc.previewColumns.map(esc).join(',');
    const body = doc.previewRows.map((row) => row.map(esc).join(',')).join('\n');
    return `# ${SHOP_INFO.name} — ${doc.title} (${doc.period})\n# ${SHOP_INFO.location} | Sample data only\n${header}\n${body}\n`;
  }
  const divider = '='.repeat(64);
  return [
    divider,
    SHOP_INFO.name.toUpperCase(),
    SHOP_INFO.location,
    `${doc.title} (${doc.period})`,
    `Made: ${doc.generatedDate} · Sample data only`,
    divider,
    '',
    doc.previewColumns.join(' | '),
    '-'.repeat(64),
    ...doc.previewRows.map((r) => r.join(' | ')),
    '',
    divider,
    `Note: ${doc.plainEnglishTip}`,
  ].join('\n');
}

// ─── Chat: what each input says, and the simulated reply ─────────────────────

const FAST_PROMPTS: Record<FastId, string> = {
  quote: 'New quote',
  sale: 'Record a sale',
  due: "What's due?",
  unpaid: 'Sales and unpaid',
  payroll: 'Payroll',
  documents: 'Show my documents',
};

export function describeInput(input: ChatInput): string {
  switch (input.kind) {
    case 'text':
      return input.text;
    case 'fast':
      return FAST_PROMPTS[input.id];
    case 'receipt':
      return 'Here is a photo of a receipt.';
    case 'explain': {
      const d = ALL_DEADLINES.find((x) => x.id === input.deadlineId);
      return `Explain form ${d ? d.formCode : ''} to me.`;
    }
  }
}

export interface ReplyContext {
  role: Role;
  pendingCount: number;
  documentCount: number;
  deadlines: BirDeadline[];
}

const OWNER_ONLY_PAYROLL = {
  title: 'Payroll is for the owner only',
  reason: 'Payroll shows what each person is paid. Please ask the owner if you need something from it.',
};

function dueReply(deadlines: BirDeadline[]): MockReply {
  return {
    text: 'These are the next three BIR deadlines. None of the dates are confirmed yet.',
    infoCard: {
      title: 'Next 3 deadlines',
      subtitle: 'UNCONFIRMED · estimates only',
      rows: deadlines.map((d) => {
        const { month, day } = monthDay(d.dueISO);
        return {
          label: `${month} ${day} · ${d.formCode}`,
          sub: d.plain,
          value: d.estimatedCentavos === null ? '—' : formatPeso(d.estimatedCentavos),
        };
      }),
      footnote: 'Your bookkeeper will confirm each date before you rely on it.',
    },
  };
}

function unpaidReply(): MockReply {
  const unpaidTotal = sumOf(UNPAID_STATEMENTS.map((u) => u.billedCentavos - u.paidCentavos));
  return {
    text: `Sales are ${formatPeso(SALES_THIS_MONTH_CENTAVOS)} this month. ${UNPAID_STATEMENTS.length} Billing Statements are still unpaid.`,
    infoCard: {
      title: 'Sales & unpaid',
      subtitle: 'May 1 – 18, 2026',
      rows: [
        { label: 'Sales this month', value: formatPeso(SALES_THIS_MONTH_CENTAVOS) },
        { label: `Still unpaid (${UNPAID_STATEMENTS.length} Billing Statements)`, value: formatPeso(unpaidTotal), tone: 'warn' },
        ...UNPAID_STATEMENTS.map((u) => {
          const days = daysFromToday(u.dueISO);
          return {
            label: `${u.ref} · ${u.customer}`,
            sub: days < 0 ? `${Math.abs(days)} days late` : `Due in ${days} days`,
            value: formatPeso(u.billedCentavos - u.paidCentavos),
            tone: (days < 0 ? 'warn' : 'normal') as 'warn' | 'normal',
          };
        }),
      ],
      footnote: 'Sample numbers only.',
    },
  };
}

function payrollReply(): MockReply {
  const gross = sumOf(PAYROLL.staff.map((p) => p.grossCentavos));
  const tax = sumOf(PAYROLL.staff.map((p) => p.taxHeldCentavos));
  return {
    text: `Here is the last payroll, ${PAYROLL.period}. It feeds the tax held on form 1601-C.`,
    infoCard: {
      title: 'Payroll',
      subtitle: PAYROLL.period,
      rows: [
        { label: 'People paid', value: String(PAYROLL.staff.length) },
        { label: 'Total pay before tax', value: formatPeso(gross) },
        { label: 'Tax held (goes to 1601-C)', value: formatPeso(tax) },
        { label: 'Pay after tax', value: formatPeso(gross - tax) },
      ],
      footnote: 'Sample numbers only. Not approved.',
    },
  };
}

function helpReply(): MockReply {
  return {
    text:
      'I could not find an amount. Please put the price in pesos, for example: "Sold 1 sliding door to Juan Dela Cruz for ₱28,500 by GCash". You can also tap a button below or take a photo of a receipt.',
  };
}

function capitalize(s: string): string {
  return s.charAt(0).toUpperCase() + s.slice(1);
}

/**
 * Parse a peso amount typed in chat into WHOLE CENTAVOS (integer), by string
 * parts — no floating-point money math. "28,500.5" → 2850050. More than two
 * decimal places are truncated (the edit sheet is the place to fix values).
 */
function parseAmountToCentavos(text: string): number | null {
  const money = text.match(/(?:₱|\bphp\s?|\bp(?=\d))\s?(\d[\d,]*(?:\.\d{1,2})?)/i);
  const bare = text.match(/\b(\d{1,3}(?:,\d{3})+(?:\.\d{1,2})?|\d{4,}(?:\.\d{1,2})?)\b/);
  const raw = money ? money[1] : bare ? bare[1] : null;
  if (!raw) return null;
  const cleaned = raw.replace(/,/g, '');
  const [whole, frac = ''] = cleaned.split('.');
  const pesos = Number(whole);
  if (!Number.isFinite(pesos)) return null;
  const cents = Number(frac.padEnd(2, '0').slice(0, 2));
  const centavos = pesos * 100 + (Number.isFinite(cents) ? cents : 0);
  return centavos >= 100 ? centavos : null;
}

function typedDraftReply(raw: string): MockReply {
  const amountCentavos = parseAmountToCentavos(raw);
  if (amountCentavos === null) return helpReply();

  const lower = raw.toLowerCase();
  let kind: DraftKind = 'sale';
  if (/\b(quote|quotation|estimate)\b/.test(lower)) kind = 'quote';
  else if (/\b(bought|buy|purchase|purchased|supplier|expense|receipt|hardware|delivery|fuel|rent|electric)\b/.test(lower))
    kind = 'expense';

  // Look for a quantity in the words only (not in the price). "2 windows" and "2 aluminum windows" both work.
  const withoutMoney = raw
    .replace(/(?:₱|\bphp\s?|\bp(?=\d))\s?\d[\d,]*(?:\.\d{1,2})?/gi, ' ')
    .replace(/\b\d{1,3}(?:,\d{3})+(?:\.\d{1,2})?\b|\b\d{4,}(?:\.\d{1,2})?\b/g, ' ');
  const qtyMatch = withoutMoney.match(
    /\b(\d+)(?:\s*|\s+(?:[A-Za-z-]+\s+){1,2})(pcs|pc|pieces|sets?|units?|windows?|doors?|panels?|lengths?|bars?|tubes?|sheets?)\b/i
  );
  const quantity = qtyMatch ? Math.max(1, parseInt(qtyMatch[1], 10)) : 1;
  const unitLabel = qtyMatch ? qtyMatch[2].toLowerCase() : kind === 'quote' ? 'job' : 'lot';
  const each = /\b(each|per piece|per pc|per set)\b/i.test(raw);
  const totalAmountCentavos = each ? amountCentavos * quantity : amountCentavos;
  const unitPriceCentavos = each ? amountCentavos : Math.round(amountCentavos / quantity);

  const nameMatch = raw.match(/\b(?:to|for|from)\s+((?:[A-Z][A-Za-z.'&-]*)(?:\s+[A-Z][A-Za-z.'&-]*){0,4})/);
  // Drop payment words that were typed right after the name ("... Juan Dela Cruz GCash").
  const cleanName = nameMatch
    ? nameMatch[1]
        .replace(/(\s+(GCash|BDO|LandBank|Cash|Bank))+$/i, '')
        .trim()
    : '';
  const nameFound = cleanName.length > 0;
  const partyName = nameFound ? cleanName : kind === 'expense' ? 'Supplier name needed' : 'Customer name needed';

  let paymentMethod = kind === 'quote' ? '50% down, balance on install' : 'Cash';
  if (lower.includes('gcash')) paymentMethod = 'GCash';
  else if (lower.includes('bdo')) paymentMethod = 'Bank transfer (BDO)';
  else if (lower.includes('landbank') || lower.includes('bank')) paymentMethod = 'Bank transfer (LandBank)';

  // "What" = just the item. Take out the verb, the name, the price and the payment words.
  let cleaned = raw
    .replace(/^(record|log|make|create|draft|add|new)\s+(a\s+|an\s+)?(sale|expense|quote)\s*:?\s*/i, '')
    .replace(/^(sold|bought|purchased|buy)\s+/i, '');
  if (nameMatch) cleaned = cleaned.replace(nameMatch[0], ' ');
  cleaned = cleaned
    .replace(/(?:₱|\bphp\s?|\bp(?=\d))\s?\d[\d,]*(?:\.\d{1,2})?/gi, ' ')
    .replace(/\b\d{1,3}(?:,\d{3})+(?:\.\d{1,2})?\b|\b\d{4,}(?:\.\d{1,2})?\b/g, ' ')
    .replace(/\b(paid\s+)?(via|by|through|using)\s+(gcash|bdo|landbank|bank transfer|bank|cash)\b/gi, ' ')
    .replace(/\b(gcash|bdo|landbank|bank transfer|cash|each)\b/gi, ' ')
    .replace(/\b(for|to|from|at|paid)\s*(?=[.,;:!?]|$)/gi, ' ')
    .replace(/\s+([.,;:!?])/g, '$1')
    .replace(/[\s.,;:!?-]+$/g, '')
    .replace(/^[\s.,;:!?-]+/g, '')
    .replace(/\s{2,}/g, ' ')
    .trim();
  const itemDescription =
    cleaned.length >= 3
      ? capitalize(cleaned)
      : kind === 'sale'
      ? 'Aluminum and tempered glass work (supply and install)'
      : kind === 'expense'
      ? 'Aluminum, glass or shop supplies'
      : 'Supply and install quote';

  const draft = seed({
    kind,
    partyName,
    partyTin: 'Not given yet',
    date: SHOP_INFO.todayLabel,
    itemDescription,
    quantity,
    unitLabel,
    unitPriceCentavos,
    totalAmountCentavos,
    paymentMethod,
    referenceNo:
      kind === 'sale' ? nextSaleRef() : kind === 'quote' ? nextQuoteRef() : 'Add supplier receipt number',
    birCategory:
      kind === 'sale'
        ? 'Glass & aluminum sales (VAT)'
        : kind === 'expense'
        ? 'Materials & glass supplies'
        : 'Quote only (not a sale yet)',
    plainEnglishNote:
      kind === 'quote'
        ? 'A quote is not a sale yet. No tax is counted until the customer says yes.'
        : 'Check every value, then send it for approval.',
    confidence: nameFound ? 'high' : 'low',
    uncertainFields: nameFound ? [] : ['partyName'],
    confidenceNote: nameFound ? undefined : 'I could not find a name in your message. Please check it or add one.',
  });

  const kindWord = kind === 'sale' ? 'Sale' : kind === 'expense' ? 'Expense' : 'Quote';
  return {
    text: `Here is your ${kindWord} Draft for ${nameFound ? partyName : 'this job'} (${formatPeso(totalAmountCentavos)}). Check each value, then send it for approval.`,
    draft,
  };
}

function textReply(raw: string, ctx: ReplyContext): MockReply {
  const lower = raw.toLowerCase();

  if (/payroll|salary|salaries|sahod|wages/.test(lower)) {
    return ctx.role === 'owner'
      ? payrollReply()
      : { text: 'Sorry, I cannot show that to you.', notAllowed: OWNER_ONLY_PAYROLL };
  }
  if (/unpaid|who owes|owes us|\bowe\b|receivable|how much.*(sales|sold)|sales (so far|this month|today)/.test(lower)) {
    return unpaidReply();
  }
  if (/what'?s due|whats due|what is due|what are .*\bdue\b|deadline|due date|due soon|bir due/.test(lower)) {
    return dueReply(ctx.deadlines);
  }
  if (/\b(approve|approval|approvals)\b|waiting for owner/.test(lower)) {
    if (ctx.role === 'staff') {
      return {
        text: 'Sorry, you cannot approve drafts.',
        notAllowed: {
          title: 'Only the owner can approve',
          reason: 'Tap "Send for approval" on your draft. The owner will check it.',
        },
      };
    }
    return {
      text: `${ctx.pendingCount} ${ctx.pendingCount === 1 ? 'draft is' : 'drafts are'} waiting for you.`,
      actions: [{ id: 'open-approve', label: 'Open Approve tab' }],
    };
  }
  if (/\b(documents?|download|files?|reports?)\b/.test(lower)) {
    return {
      text: `${ctx.documentCount} documents are ready to download.`,
      actions: [{ id: 'open-files', label: 'Open Files' }],
    };
  }
  return typedDraftReply(raw);
}

function receiptReply(receiptId: string): MockReply {
  const r = MOCK_RECEIPTS.find((x) => x.id === receiptId) ?? MOCK_RECEIPTS[0];
  if (r.quality === 'blurry') {
    return {
      text: `The photo is blurry. I filled in what I could for ${r.supplier}. Please check the yellow values.`,
      draft: r.seed,
    };
  }
  if (r.quality === 'duplicate') {
    return {
      text: `I read the receipt from ${r.supplier}, but it looks like one we already recorded. Please check before you send it.`,
      draft: r.seed,
    };
  }
  return {
    text: `I read your receipt from ${r.supplier}. Check each value, then send it for approval.`,
    draft: r.seed,
  };
}

export function buildReply(input: ChatInput, ctx: ReplyContext): MockReply {
  switch (input.kind) {
    case 'text':
      return textReply(input.text, ctx);
    case 'receipt':
      return receiptReply(input.receiptId);
    case 'explain': {
      const d = ALL_DEADLINES.find((x) => x.id === input.deadlineId);
      return { text: d ? d.explain : 'I do not have a note for that one yet.' };
    }
    case 'fast':
      switch (input.id) {
        case 'sale':
          return {
            text: 'Here is a Sale Draft to start from. Tap Edit to change the customer, item or price.',
            draft: saleDoorSeed(),
          };
        case 'quote':
          return {
            text: 'Here is a Quote Draft to start from. Tap Edit to change anything.',
            draft: quoteStorefrontSeed(),
          };
        case 'due':
          return dueReply(ctx.deadlines);
        case 'unpaid':
          return unpaidReply();
        case 'payroll':
          return ctx.role === 'owner'
            ? payrollReply()
            : { text: 'Sorry, I cannot show that to you.', notAllowed: OWNER_ONLY_PAYROLL };
        case 'documents':
          return {
            text: `${ctx.documentCount} documents are ready to download.`,
            actions: [{ id: 'open-files', label: 'Open Files' }],
          };
      }
  }
}

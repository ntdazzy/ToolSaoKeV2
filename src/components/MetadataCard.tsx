import type { BankMetadata } from "@/types/models";
import { formatVnd, formatDate } from "@/lib/format";

interface Props {
  metadata: BankMetadata;
}

export function MetadataCard({ metadata }: Props) {
  const fields: { label: string; value: string }[] = [
    {
      label: "Ngân hàng",
      value: metadata.bank_name_vi || metadata.bank_name_en || "—",
    },
    { label: "MST", value: metadata.tax_code || "—" },
    { label: "Số tài khoản", value: metadata.account_number || "—" },
    { label: "Tên TK", value: metadata.account_name || "—" },
    {
      label: "Kỳ",
      value: `${formatDate(metadata.from_date)} → ${formatDate(metadata.to_date)}`,
    },
    {
      label: "Số dư đầu",
      value: formatVnd(metadata.opening_balance),
    },
    {
      label: "Số dư cuối",
      value: formatVnd(metadata.closing_balance),
    },
    {
      label: "Tổng nợ",
      value: formatVnd(metadata.total_debits),
    },
    {
      label: "Tổng có",
      value: formatVnd(metadata.total_credits),
    },
    {
      label: "Phí + VAT",
      value: `${formatVnd(metadata.total_fees)} / ${formatVnd(metadata.total_vat)}`,
    },
  ];

  return (
    <div className="rounded-2xl bg-bg-card border border-border shadow-sm p-4">
      <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-5 gap-x-6 gap-y-3">
        {fields.map((f) => (
          <div key={f.label} className="min-w-0">
            <div className="text-[10px] uppercase tracking-wider text-fg-muted font-semibold mb-0.5">
              {f.label}
            </div>
            <div
              className="text-sm font-medium truncate"
              title={f.value}
            >
              {f.value}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

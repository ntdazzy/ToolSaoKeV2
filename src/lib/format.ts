/**
 * Định dạng tiền VND dạng `xxx,xxx,xxx` (dấu phẩy ngăn cách hàng nghìn).
 * Dùng en-US thay vì vi-VN vì user yêu cầu dấu phẩy.
 */
export function formatMoney(value: number | null | undefined): string {
  if (value === null || value === undefined) return "";
  if (Number.isNaN(value)) return "";
  if (value === 0) return "";
  return new Intl.NumberFormat("en-US").format(Math.trunc(value));
}

/** Tương thích cũ: vài nơi vẫn import formatVnd. */
export const formatVnd = formatMoney;

export function formatDate(value: string | null | undefined): string {
  if (!value) return "—";
  const trimmed = value.length > 10 ? value.slice(0, 10) : value;
  const parts = trimmed.split("-");
  if (parts.length === 3) {
    const [y, m, d] = parts;
    return `${d}/${m}/${y}`;
  }
  return trimmed;
}

export function formatScannedAt(value: string): string {
  const dt = new Date(value);
  if (Number.isNaN(dt.getTime())) return value;
  const pad = (n: number) => `${n}`.padStart(2, "0");
  return `${pad(dt.getDate())}/${pad(dt.getMonth() + 1)}/${dt.getFullYear()} ${pad(dt.getHours())}:${pad(dt.getMinutes())}`;
}

export function fileBaseName(path: string): string {
  const idx = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  return idx >= 0 ? path.slice(idx + 1) : path;
}

/**
 * Re-format chuỗi tiền raw ("3615687539") sang `xxx,xxx,xxx`.
 * Trả về nguyên bản nếu không parse được — tránh phá format đã có.
 */
export function reformatMoneyText(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) return "";
  // Đã có dấu phẩy / chấm rồi → tin tưởng
  if (/[,.]/.test(trimmed) && !/^-?\d+$/.test(trimmed.replace(/[,.]/g, ""))) {
    return trimmed;
  }
  const cleaned = trimmed.replace(/[\s.,]/g, "");
  const negative = cleaned.startsWith("-");
  const num = Number(negative ? cleaned.slice(1) : cleaned);
  if (!Number.isFinite(num)) return trimmed;
  const formatted = new Intl.NumberFormat("en-US").format(Math.trunc(num));
  return negative ? `-${formatted}` : formatted;
}

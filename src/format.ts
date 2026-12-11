import type { Lang, UsbDevice } from "./types";

export function formatDate(iso: string | null, lang: Lang): string {
  if (!iso) return "—";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "—";
  return d.toLocaleString(lang === "tr" ? "tr-TR" : "en-GB", {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function relative(iso: string | null, lang: Lang): string {
  if (!iso) return "";
  const diff = (Date.now() - new Date(iso).getTime()) / 1000;
  const rtf = new Intl.RelativeTimeFormat(lang, { numeric: "auto" });
  const steps: [number, Intl.RelativeTimeFormatUnit][] = [
    [60, "second"],
    [3600, "minute"],
    [86400, "hour"],
    [86400 * 30, "day"],
    [86400 * 365, "month"],
  ];
  let unit: Intl.RelativeTimeFormatUnit = "year";
  let value = diff / (86400 * 365);
  let prev = 1;
  for (const [limit, u] of steps) {
    if (Math.abs(diff) < limit) {
      unit = u;
      value = diff / prev;
      break;
    }
    prev = limit;
  }
  return rtf.format(-Math.round(value), unit);
}

export function vidPid(d: UsbDevice): string {
  return d.vendorId && d.productId ? `${d.vendorId}:${d.productId}` : "";
}

/** Local calendar day, YYYY-MM-DD. */
export function dayKey(iso: string): string {
  return new Date(iso).toLocaleDateString("sv-SE");
}

/** 1_204_551_221 -> "1,2 GB" (decimal units, like the size printed on the box). */
export function formatBytes(n: number | null | undefined, lang: Lang): string {
  if (n == null) return "";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let v = n;
  let i = 0;
  while (v >= 1000 && i < units.length - 1) {
    v /= 1000;
    i++;
  }
  const digits = i === 0 || v >= 100 ? 0 : 1;
  return `${v.toLocaleString(lang === "tr" ? "tr-TR" : "en-US", { maximumFractionDigits: digits })} ${units[i]}`;
}

/** 95 -> "1 dk 35 sn" / "1 min 35 s". */
export function formatDuration(sec: number, lang: Lang): string {
  const s = Math.max(0, Math.round(sec));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const r = s % 60;
  const [hu, mu, su] = lang === "tr" ? ["sa", "dk", "sn"] : ["h", "min", "s"];
  if (h) return `${h} ${hu} ${m} ${mu}`;
  if (m) return `${m} ${mu} ${r} ${su}`;
  return `${r} ${su}`;
}

import { useEffect, useRef, useState } from "react";
import type { DiskTestPlan, DiskTestProgress, DiskTestResult, Lang, UsbDevice } from "../types";
import { dict, errorText } from "../i18n";
import * as api from "../api";
import { formatBytes, formatDuration } from "../format";
import { IconGauge, IconShieldAlert, IconShieldCheck, IconX } from "./Icons";

type Mode = "quick" | "full";

export function DiskTestDialog({ lang, device, close }: { lang: Lang; device: UsbDevice; close: () => void }) {
  const t = dict[lang];
  const drive = device.driveLetters[0];
  const [plan, setPlan] = useState<DiskTestPlan | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [mode, setMode] = useState<Mode>("quick");
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<DiskTestProgress | null>(null);
  const [result, setResult] = useState<DiskTestResult | null>(null);
  const runningRef = useRef(false);
  runningRef.current = running;

  useEffect(() => {
    api.diskTestPlan(drive).then(setPlan).catch((e) => setError(errorText(lang, e)));
    const un = api.onDiskTest(setProgress, (r) => {
      setRunning(false);
      setResult(r);
    });
    return () => {
      un.then((f) => f());
      // Leaving the dialog stops a running test (and its files are removed).
      if (runningRef.current) api.cancelDiskTest();
    };
  }, [drive, lang]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && !runningRef.current && close();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [close]);

  const start = async () => {
    setResult(null);
    setProgress(null);
    setError(null);
    try {
      setRunning(true);
      await api.startDiskTest(drive, mode);
    } catch (e) {
      setRunning(false);
      setError(errorText(lang, e));
    }
  };

  const tryClose = () => {
    if (running && !window.confirm(t.testRunningClose)) return;
    close();
  };

  const pct = progress ? Math.min(100, (progress.done / Math.max(1, progress.total)) * 100) : 0;
  const eta = progress && progress.speed > 0 ? (progress.total - progress.done) / 1e6 / progress.speed : null;
  const planned = plan ? (mode === "quick" ? plan.quickBytes : plan.fullBytes) : 0;

  return (
    <div className="modal-bg" onClick={tryClose}>
      <div className="modal disk-test" onClick={(e) => e.stopPropagation()} role="dialog" aria-modal aria-label={t.diskTest}>
        <button className="icon-btn about-close" onClick={tryClose} aria-label={t.close}>
          <IconX />
        </button>
        <h2 style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <IconGauge size={20} /> {t.diskTest}
        </h2>
        <p className="secondary" style={{ margin: "4px 0 0" }}>
          {device.name} · {drive}
        </p>
        <p className="setting-desc" style={{ marginTop: 10 }}>{t.diskTestIntro}</p>

        {!running && !result && (
          <>
            <div className="dt-modes">
              {(["quick", "full"] as Mode[]).map((m) => (
                <button key={m} className={`dt-mode ${mode === m ? "on" : ""}`} onClick={() => setMode(m)}>
                  <b>{m === "quick" ? t.quickTest : t.fullTest}</b>
                  <span>{m === "quick" ? t.quickTestDesc : t.fullTestDesc}</span>
                </button>
              ))}
            </div>
            {plan && (
              <div className="dt-facts">
                <span>{t.freeSpace}: <b>{formatBytes(plan.free, lang)}</b></span>
                <span>{t.willWrite}: <b>{formatBytes(planned, lang)}</b></span>
              </div>
            )}
          </>
        )}

        {running && (
          <div>
            <div className={`dt-bar ${progress?.phase ?? ""}`}>
              <div style={{ width: `${pct}%` }} />
            </div>
            <div className="dt-progress-line">
              <span>
                <b>{progress?.phase === "verify" ? t.phaseVerify : t.phaseWrite}</b>
                {progress && ` · ${formatBytes(progress.done, lang)} / ${formatBytes(progress.total, lang)}`}
              </span>
              <span>
                {progress && `${progress.speed.toFixed(1)} MB/s`}
                {eta != null && ` · ${formatDuration(eta, lang)} ${t.remaining}`}
              </span>
            </div>
          </div>
        )}

        {result && <Result lang={lang} r={result} capacity={device.capacityBytes} />}
        {error && <p className="settings-warn">{error}</p>}

        <div className="modal-actions">
          {running ? (
            <button className="btn danger" onClick={() => api.cancelDiskTest()}>
              {t.cancelTest}
            </button>
          ) : (
            <button className="btn primary" onClick={start} disabled={!plan || planned === 0}>
              <IconGauge size={15} /> {result ? t.testAgain : t.startTest}
            </button>
          )}
          <button className="btn" onClick={tryClose}>
            {t.close}
          </button>
        </div>
      </div>
    </div>
  );
}

function Result({ lang, r, capacity }: { lang: Lang; r: DiskTestResult; capacity: number | null }) {
  const t = dict[lang];
  const ok = r.verdict === "ok";
  const title = { ok: t.verdictOk, bad: t.verdictBad, error: t.verdictError, cancelled: t.verdictCancelled }[r.verdict];
  const desc =
    r.verdict === "ok"
      ? r.mode === "full"
        ? t.verdictOkFull
        : t.verdictOkQuick
      : r.verdict === "bad"
        ? `${t.verdictBadDesc}${
            r.mode === "full" && r.firstBad != null
              ? " " +
                t.realCapacityHint
                  .replace("{x}", formatBytes(r.firstBad, lang))
                  // Space already in use before the test + what came back intact.
                  .replace("{y}", formatBytes((capacity && capacity > r.freeBefore ? capacity - r.freeBefore : 0) + r.firstBad, lang))
              : ""
          }`
        : r.verdict === "error"
          ? (r.error ?? "")
          : "";
  return (
    <>
      <div className={`dt-verdict ${r.verdict}`}>
        {ok ? <IconShieldCheck size={22} /> : <IconShieldAlert size={22} />}
        <div>
          <b>{title}</b>
          {desc && <p>{desc}</p>}
        </div>
      </div>
      {r.verdict !== "cancelled" && (
        <div className="dt-stats">
          <div className="dt-stat"><span>{t.writeSpeed}</span><b>{r.writeSpeed.toFixed(1)} MB/s</b></div>
          <div className="dt-stat"><span>{t.readSpeed}</span><b>{r.readSpeed.toFixed(1)} MB/s</b></div>
          <div className="dt-stat"><span>{t.testedData}</span><b>{formatBytes(r.tested, lang)}</b></div>
          <div className={`dt-stat ${r.badBytes ? "bad" : ""}`}>
            <span>{r.badBytes ? t.badData : t.okData}</span>
            <b>{formatBytes(r.badBytes || r.okBytes, lang)}</b>
          </div>
        </div>
      )}
      {r.seconds > 0 && <p className="secondary" style={{ fontSize: 12, marginTop: 8 }}>{formatDuration(r.seconds, lang)}</p>}
    </>
  );
}

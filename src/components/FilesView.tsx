import { useMemo, useState } from "react";
import type { FileAction, FileEvent, Lang } from "../types";
import { dict } from "../i18n";
import { dayKey, formatBytes } from "../format";
import { IconDownload, IconTrash } from "./Icons";

type Filter = "all" | FileAction;

interface Props {
  lang: Lang;
  events: FileEvent[];
  enabled: boolean;
  query: string;
  onSelect: (instanceId: string) => void;
  onExport: (format: "csv" | "json") => void;
  onClear: () => void;
}

const ACTION_MARK: Record<FileAction, string> = { added: "+", modified: "~", removed: "−", renamed: "→" };

function split(path: string): [string, string] {
  const i = path.lastIndexOf("\\");
  return i < 0 ? ["", path] : [path.slice(0, i + 1), path.slice(i + 1)];
}

export function FilesView({ lang, events, enabled, query, onSelect, onExport, onClear }: Props) {
  const t = dict[lang];
  const [filter, setFilter] = useState<Filter>("all");
  const locale = lang === "tr" ? "tr-TR" : "en-GB";
  const actionText: Record<FileAction, string> = { added: t.fileAdded, modified: t.fileModified, removed: t.fileRemoved, renamed: t.fileRenamed };

  const groups = useMemo(() => {
    const q = query.trim().toLocaleLowerCase(lang);
    const list = events.filter((e) => {
      if (filter !== "all" && e.action !== filter) return false;
      if (!q) return true;
      const hay = [e.path, e.oldPath, e.deviceName, e.drive, e.user].filter(Boolean).join(" ").toLocaleLowerCase(lang);
      return q.split(/\s+/).every((p) => hay.includes(p));
    });
    const map = new Map<string, FileEvent[]>();
    for (const e of list) {
      const k = dayKey(e.at);
      if (!map.has(k)) map.set(k, []);
      map.get(k)!.push(e);
    }
    return [...map.entries()];
  }, [events, filter, query, lang]);

  const count = (a: FileAction) => events.filter((e) => e.action === a).length;
  const filters: { key: Filter; label: string; count: number }[] = [
    { key: "all", label: t.all, count: events.length },
    { key: "added", label: t.fileAdded, count: count("added") },
    { key: "modified", label: t.fileModified, count: count("modified") },
    { key: "removed", label: t.fileRemoved, count: count("removed") },
    { key: "renamed", label: t.fileRenamed, count: count("renamed") },
  ];

  return (
    <>
      <div className="events-bar">
        <div className="segmented small">
          {filters.map((f) => (
            <button key={f.key} className={filter === f.key ? "on" : ""} onClick={() => setFilter(f.key)}>
              {f.label}
              <span className="seg-count">{f.count}</span>
            </button>
          ))}
        </div>
        <span className="grow" />
        <button className="btn" onClick={() => onExport("csv")} disabled={!events.length}>
          <IconDownload size={15} /> CSV
        </button>
        <button className="btn" onClick={() => onExport("json")} disabled={!events.length}>
          <IconDownload size={15} /> JSON
        </button>
        <button className="btn danger" onClick={onClear} disabled={!events.length}>
          <IconTrash size={15} /> {t.clearLog}
        </button>
      </div>

      <div className="events-note muted-note">{enabled ? t.fileLogNote : t.fileLogOff}</div>
      {groups.length === 0 ? (
        <div className="empty small">{events.length ? t.noDevices : t.noFileEvents}</div>
      ) : (
        groups.map(([day, evs]) => (
          <section key={day} className="tl-day">
            <h3>
              {new Date(day + "T12:00:00").toLocaleDateString(locale, { weekday: "long", day: "numeric", month: "long", year: "numeric" })}
            </h3>
            <ol className="ev-list">
              {evs.map((e, i) => {
                const [dir, name] = split(e.path);
                return (
                  <li key={i} className="ev-row file-row" onClick={() => e.instanceId && onSelect(e.instanceId)}>
                    <time>{new Date(e.at).toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit", second: "2-digit" })}</time>
                    <span className={`file-action fa-${e.action}`} title={actionText[e.action]}>
                      {ACTION_MARK[e.action]}
                    </span>
                    <div className="grow ev-main">
                      <div className="file-path" title={e.path}>
                        <span className="secondary">{dir}</span>
                        <b>{name}</b>
                        {e.isDir && <span className="secondary"> ({t.fileFolder})</span>}
                      </div>
                      <div className="secondary file-meta">
                        {actionText[e.action]}
                        {e.oldPath && ` · ${split(e.oldPath)[1]} → ${name}`}
                        {e.size != null && ` · ${formatBytes(e.size, lang)}`}
                        {` · ${e.deviceName || e.drive}`}
                      </div>
                    </div>
                    {e.user && <span className="ev-user secondary">{e.user}</span>}
                  </li>
                );
              })}
            </ol>
          </section>
        ))
      )}
    </>
  );
}

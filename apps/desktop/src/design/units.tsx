import { useEffect, useState } from "react";

/** Reads "3200", "3200mm", "320cm", "3.2m" or "3.2 m" as whole millimetres. Null if it can't be read. */
export function parseMm(text: string): number | null {
  const t = text.trim().toLowerCase().replace(/,/g, "").replace(/\s+/g, "");
  if (!t) return null;
  const m = /^(\d+(?:\.\d+)?|\.\d+)(mm|cm|m)?$/.exec(t);
  if (!m) return null;
  const v = Number(m[1]);
  const unit = m[2] ?? "mm";
  const mm = unit === "m" ? v * 1000 : unit === "cm" ? v * 10 : v;
  return Math.round(mm);
}

/** 3200 → "3200 mm"; 3205.4 → "3205 mm". */
export const mmText = (mm: number) => `${Math.round(mm).toLocaleString("en-GB")} mm`;

/** 3200 → "3.20 m". */
export const mText = (mm: number) => `${(mm / 1000).toFixed(2)} m`;

/**
 * A length box. Typing is free; the value is read when the box is left or Enter is pressed.
 * Accepts millimetres by default, or a unit ("3.2m", "320cm").
 */
export function LengthInput({ value, onCommit, label, hint, autoFocus, id, width = 110, invalidText }: {
  value: number | null;
  onCommit: (mm: number | null) => void;
  label?: string;
  hint?: string;
  autoFocus?: boolean;
  id?: string;
  width?: number;
  invalidText?: string;
}) {
  const [text, setText] = useState(value == null || value === 0 ? "" : String(Math.round(value)));
  const [bad, setBad] = useState(false);
  useEffect(() => { setText(value == null || value === 0 ? "" : String(Math.round(value))); setBad(false); }, [value]);
  function commit() {
    if (text.trim() === "") { setBad(false); onCommit(null); return; }
    const v = parseMm(text);
    if (v == null) { setBad(true); return; }
    setBad(false);
    setText(String(v));
    onCommit(v);
  }
  const box = (
    <span className={`len-input ${bad ? "bad" : ""}`}>
      <input id={id} className="input" inputMode="decimal" value={text} autoFocus={autoFocus} style={{ width }}
        onChange={(e) => setText(e.target.value)} onBlur={commit}
        onKeyDown={(e) => { if (e.key === "Enter") { (e.target as HTMLInputElement).blur(); } }}
        aria-invalid={bad} />
      <span className="unit">mm</span>
    </span>
  );
  if (!label) return box;
  return (
    <label className="len-field">
      <span className="len-label">{label}</span>
      {box}
      {bad ? <span className="error small">{invalidText ?? "Type a number of millimetres, e.g. 3200 (or 3.2m)."}</span>
        : hint ? <span className="muted small">{hint}</span> : null}
    </label>
  );
}

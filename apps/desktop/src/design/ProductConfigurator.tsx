import { useEffect, useState } from "react";
import { designApi, errorText, ProductConfig, ProductOptions, SceneView, TapChoice } from "../api";
import { Modal } from "../components/Modal";
import { APPLIANCE_FINISHES, FRONTS, HANDLE_FINISHES, kindInfo, needsVariant, Option, REAL_WORKTOPS, SANITARY, worktopOptions, WORKTOPS } from "./products";
import { swatchImage } from "./finishes";
import { ProductPreview3D } from "./ProductPreview3D";
import { LengthInput } from "./units";

function Swatches({ items, value, onPick }: { items: Option[]; value: string; onPick: (k: string) => void }) {
  return (
    <div className="opt-swatches">
      {items.map((o) => (
        <button key={o.key} className={`opt-swatch ${value === o.key ? "on" : ""}`} onClick={() => onPick(o.key)} aria-pressed={value === o.key} title={o.name}>
          <span style={{ background: o.swatch }} />
          <small>{o.name}</small>
        </button>
      ))}
    </div>
  );
}

/**
 * A real tap from the catalogue for this sink, basin or bath: drawn on it in the room and added to
 * the basket with it. Taps that don't fit (wrong kind, wrong number of tap holes) are listed
 * greyed out with the reason.
 */
function RealTap({ c, set }: { c: ProductConfig; set: (p: Partial<ProductConfig>) => void }) {
  const [list, setList] = useState<TapChoice[] | null>(null);
  const holes = c.options?.tapHoles ?? "";
  useEffect(() => {
    let alive = true;
    designApi.tapChoices(c).then((l) => alive && setList(l)).catch(() => alive && setList([]));
    return () => { alive = false; };
    // The list depends on the kind, fitting and tap holes, not on every change.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [c.kind, c.style, holes]);
  const key = c.options?.tapKey ?? "";
  const chosen = list?.find((t) => t.key === key);
  const pick = (k: string) => {
    const options = { ...(c.options ?? {}) };
    if (k) options.tapKey = k; else delete options.tapKey;
    set({ options, ...(k ? { tap: c.tap && c.tap !== "none" ? c.tap : "mixer" } : {}) });
  };
  if (!list || list.length === 0) return null;
  return (
    <div className="real-tap">
      <label className="small">Real tap from the catalogue
        <select value={key} onChange={(e) => pick(e.target.value)}>
          <option value="">None chosen (a plain tap is shown)</option>
          {list.map((t) => (
            <option key={t.key} value={t.key} disabled={!t.ok}>
              {t.retailer}: {t.name}{t.pricePence ? ` (£${(t.pricePence / 100).toFixed(2)})` : ""}{t.ok ? "" : ` — ${t.note}`}
            </option>
          ))}
        </select>
      </label>
      {chosen && <p className="small muted">Drawn from its stated type, finish, height and spout reach, and added to the basket with this {c.kind === "sink" ? "sink" : c.kind === "bath" ? "bath" : "basin"}.{chosen.note ? ` ${chosen.note}` : ""}</p>}
      {holes && <p className="small muted">This product has {holes === "0" ? "no tap hole" : `${holes} tap hole${holes === "1" ? "" : "s"}`}, as its name states.</p>}
    </div>
  );
}

/**
 * A real built-in appliance from the catalogue for this housing: an oven or microwave is drawn in
 * it with its own front; a dishwasher, washing machine or fridge sits behind the housing's door
 * (which changes to suit). It is added to the basket with the housing.
 */
function RealAppliance({ c, set, slot, label }: { c: ProductConfig; set: (p: Partial<ProductConfig>) => void; slot: "main" | "second"; label: string }) {
  const [list, setList] = useState<TapChoice[] | null>(null);
  const opt = slot === "main" ? "applianceKey" : "appliance2Key";
  const ovens = c.options?.ovens ?? "";
  useEffect(() => {
    let alive = true;
    designApi.applianceChoices(c, slot).then((l) => alive && setList(l)).catch(() => alive && setList([]));
    return () => { alive = false; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [c.kind, c.widthMm, c.heightMm, ovens, slot]);
  const key = c.options?.[opt] ?? "";
  const chosen = list?.find((t) => t.key === key);
  const pick = (k: string) => {
    const options = { ...(c.options ?? {}) };
    if (k) options[opt] = k; else delete options[opt];
    set({ options });
  };
  if (!list || list.length === 0) return null;
  return (
    <div className="real-tap">
      <label className="small">{label}
        <select value={key} onChange={(e) => pick(e.target.value)}>
          <option value="">None chosen{c.kind === "baseCabinet" ? " (an ordinary cupboard)" : " (a plain one is shown)"}</option>
          {list.map((t) => (
            <option key={t.key} value={t.key} disabled={!t.ok}>
              {t.retailer}: {t.name}{t.pricePence ? ` (£${(t.pricePence / 100).toFixed(2)})` : ""}{t.ok ? "" : ` — ${t.note}`}
            </option>
          ))}
        </select>
      </label>
      {chosen && <p className="small muted">Added to the basket with this unit.{chosen.note ? ` ${chosen.note}` : ""}</p>}
      {key && !chosen && <p className="small error">The chosen appliance doesn't fit this unit any more; choose another.</p>}
    </div>
  );
}

/** Real shower glass (on a tray) or a bath screen (on a bath) from the catalogue. */
function RealGlass({ c, set }: { c: ProductConfig; set: (p: Partial<ProductConfig>) => void }) {
  const [list, setList] = useState<TapChoice[] | null>(null);
  useEffect(() => {
    let alive = true;
    designApi.glassChoices(c).then((l) => alive && setList(l)).catch(() => alive && setList([]));
    return () => { alive = false; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [c.kind, c.widthMm, c.depthMm]);
  const key = c.options?.glassKey ?? "";
  if (!list || list.length === 0) return null;
  const pick = (k: string) => {
    const options = { ...(c.options ?? {}) };
    if (k) {
      options.glassKey = k;
      // The type follows the glass chosen.
      delete options.enclosure; delete options.screen; delete options.glass;
    } else delete options.glassKey;
    set({ options });
  };
  return (
    <section>
      <h4>{c.kind === "bath" ? "Real bath screen" : "Real shower glass"}</h4>
      <label className="small">From the catalogue
        <select value={key} onChange={(e) => pick(e.target.value)}>
          <option value="">None chosen (choose a type below)</option>
          {list.map((t) => <option key={t.key} value={t.key} disabled={!t.ok}>{t.retailer}: {t.name}{t.pricePence ? ` (£${(t.pricePence / 100).toFixed(2)})` : ""}{t.ok ? "" : ` — ${t.note}`}</option>)}
        </select>
      </label>
      {key && <p className="small muted">Drawn as its type at this {c.kind === "bath" ? "bath" : "tray"}'s size, and added to the basket with it.</p>}
    </section>
  );
}

/** A real shower kit from the catalogue for a shower tray or over a bath, drawn in its type and finish. */
function RealShower({ c, set }: { c: ProductConfig; set: (p: Partial<ProductConfig>) => void }) {
  const [list, setList] = useState<TapChoice[] | null>(null);
  useEffect(() => {
    let alive = true;
    designApi.showerChoices(c).then((l) => alive && setList(l)).catch(() => alive && setList([]));
    return () => { alive = false; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [c.kind]);
  const key = c.options?.showerKey ?? "";
  if (!list || list.length === 0) return null;
  const pick = (k: string) => {
    const options = { ...(c.options ?? {}) };
    if (k) {
      options.showerKey = k;
      if (c.kind === "bath") options.bathShower = "riser";
      else delete options.shower;
    } else delete options.showerKey;
    set({ options });
  };
  return (
    <section>
      <h4>Real shower</h4>
      <label className="small">Shower from the catalogue
        <select value={key} onChange={(e) => pick(e.target.value)}>
          <option value="">None chosen (choose a type below)</option>
          {list.map((t) => <option key={t.key} value={t.key} disabled={!t.ok}>{t.retailer}: {t.name}{t.pricePence ? ` (£${(t.pricePence / 100).toFixed(2)})` : ""}{t.ok ? "" : ` — ${t.note}`}</option>)}
        </select>
      </label>
      {key && <p className="small muted">Drawn as its type in its finish, and added to the basket with this {c.kind === "bath" ? "bath" : "tray"}.</p>}
    </section>
  );
}

function Seg<T extends string | number>({ value, options, onPick, label }: { value: T; options: [T, string][]; onPick: (v: T) => void; label: string }) {
  return (
    <div className="seg sm" role="radiogroup" aria-label={label}>
      {options.map(([v, text]) => (
        <button key={String(v)} role="radio" aria-checked={value === v} className={value === v ? "on" : ""} onClick={() => onPick(v)}>{text}</button>
      ))}
    </div>
  );
}

/**
 * Choices worked out by the app from the rest of the configuration (e.g. which shower enclosures
 * suit this tray). Choices that don't suit are greyed out, with the reason in plain words.
 */
function OptionGroups({ opts, c, set }: { opts: ProductOptions; c: ProductConfig; set: (p: Partial<ProductConfig>) => void }) {
  const pick = (key: string, value: string) => set({ options: { ...(c.options ?? {}), [key]: value } });
  const val = (k: string) => opts.groups.find((g) => g.key === k)?.value;
  // Products whose metal parts take the shared finish (frames, fittings, screens, accessories).
  const hasMetal = opts.groups.some((g) => (g.key === "enclosure" || g.key === "shower") && g.value !== "none")
    || c.kind === "accessory" || (c.kind === "mirror" && val("frame") === "metal") || (c.kind === "bath" && !!val("screen") && val("screen") !== "none");
  return (
    <>
      {opts.groups.map((g) => {
        const blocked = g.choices.filter((ch) => !ch.available);
        return (
          <section key={g.key} className="opt-group">
            <h4>{g.label}</h4>
            {g.help && <p className="muted small">{g.help}</p>}
            <div className="seg sm wrap" role="radiogroup" aria-label={g.label}>
              {g.choices.map((ch) => (
                <button key={ch.value} role="radio" aria-checked={g.value === ch.value} disabled={!ch.available}
                  className={`${g.value === ch.value ? "on" : ""} ${ch.available ? "" : "unavailable"}`}
                  title={ch.available ? ch.label : `${ch.label}: ${ch.reason}`} onClick={() => pick(g.key, ch.value)}>{ch.label}</button>
              ))}
            </div>
            {g.changed && <p className="opt-changed small">{g.changed}</p>}
            {blocked.length > 0 && (
              <details className="opt-why small">
                <summary>Why {blocked.length === 1 ? "one choice isn't" : `${blocked.length} choices aren't`} available</summary>
                <ul>{blocked.map((ch) => <li key={ch.value}><b>{ch.label}:</b> {ch.reason}.</li>)}</ul>
              </details>
            )}
          </section>
        );
      })}
      {hasMetal && (
        <section>
          <h4>{c.kind === "accessory" ? "Finish" : c.kind === "mirror" ? "Frame finish" : "Frame and fittings finish"}</h4>
          <Swatches items={HANDLE_FINISHES} value={c.handleFinish} onPick={(k) => set({ handleFinish: k })} />
        </section>
      )}
      {opts.components.length > 0 && (
        <section className="opt-components">
          <h4>{c.kind === "showerTray" ? "What this shower is made of" : "In the quote as"}</h4>
          <ul className="small">{opts.components.map((x) => <li key={x}>{x}</li>)}</ul>
          <p className="muted small">{c.source
            ? "Drawn from this product's sizes. The details are typical, not the maker's exact design: check against the real item before ordering."
            : "Generic parts drawn to typical UK sizes, not one retailer's product. Check sizes against the real items before ordering."}</p>
        </section>
      )}
    </>
  );
}

const HANDLE_PICS: Record<string, string> = {
  bar: "M30 20v60M24 26h6M24 74h6",
  knob: "M50 50m-10 0a10 10 0 1 0 20 0a10 10 0 1 0-20 0",
  cup: "M30 44h40v12H30z",
  bow: "M26 50q24 -22 48 0",
  jpull: "M16 30h68M16 38h68",
  none: "M20 80L80 20",
};

/**
 * Choose a product's options with a live 3D preview. Clicking a product never places it: the
 * product is only added when "Add to Room" is pressed (then you click in the room to put it down).
 * The same panel changes a product that is already in the room.
 */
export function ProductConfigurator({ initial, editing, onAdd, onSave, onClose }: {
  initial: ProductConfig;
  editing?: boolean;
  onAdd?: (c: ProductConfig) => void;
  onSave?: (c: ProductConfig) => void;
  onClose: () => void;
}) {
  const [c, setC] = useState<ProductConfig>(initial);
  const [scene, setScene] = useState<SceneView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [opts, setOpts] = useState<ProductOptions | null>(null);
  const info = kindInfo(c.kind);
  const set = (p: Partial<ProductConfig>) => setC((x) => ({ ...x, ...p }));
  // The preview shows the chosen colour, or plain white until one is chosen.
  useEffect(() => {
    let alive = true;
    const t = setTimeout(() => {
      const shown = { ...c, front: c.front || "front.white-matt", applianceFinish: c.applianceFinish || "appliance.steel" };
      designApi.productPreview(shown, true)
        .then((s) => { if (alive) { setScene(s); setError(null); } })
        .catch((e) => alive && setError(errorText(e)));
      designApi.productOptions(shown)
        .then((o) => alive && setOpts(o.groups.length ? o : null))
        .catch(() => alive && setOpts(null));
    }, 150);
    return () => { alive = false; clearTimeout(t); };
  }, [JSON.stringify(c)]); // eslint-disable-line react-hooks/exhaustive-deps

  const missing = needsVariant(c);
  const go = () => (editing ? onSave?.(c) : onAdd?.(c));

  return (
    <Modal title={editing ? `Change the ${info.name.toLowerCase()}` : info.name} onClose={onClose} huge>
      <div className="configurator">
        <div className="cfg-preview">
          <ProductPreview3D scene={scene} height={380} />
          <p className="muted small center">Drag to turn it round.</p>
          {error && <p className="problem">{error}</p>}
        </div>
        <div className="cfg-options">
          {c.source && (
            <section className="cfg-source">
              <p><strong>{c.source.name}</strong></p>
              <p className="muted small">{c.source.retailer} · code {c.source.code}. Shown at the sizes saved in My Catalogue. Change the colour or handles to match the real product as closely as you can; the room shows a simple model, not the retailer's own picture.</p>
              {(c.widthMm !== initial.widthMm || c.depthMm !== initial.depthMm || c.heightMm !== initial.heightMm) && (
                <p className="notice small">You've changed its size, so it no longer matches the real product's sizes.</p>
              )}
            </section>
          )}
          <section>
            <h4>Size</h4>
            <div className="width-chips">
              {info.widths.map((w) => (
                <button key={w} className={`chip ${c.widthMm === w ? "on" : ""}`} onClick={() => set({ widthMm: w })}>{w}</button>
              ))}
            </div>
            <div className="grid3">
              <LengthInput label={c.kind === "worktop" ? "Length" : "Width"} value={c.widthMm} width={80} onCommit={(v) => v && set({ widthMm: v })} />
              <LengthInput label={c.kind === "worktop" ? "Thickness" : "Height"} value={c.heightMm} width={80} onCommit={(v) => v && set({ heightMm: v })} />
              <LengthInput label="Depth" value={c.depthMm} width={80} onCommit={(v) => v && set({ depthMm: v })} />
            </div>
            {(info.wallMounted || c.mounting === "wall" || c.style === "wallHung" || c.style === "semiPedestal" || c.style === "countertop") && (
              <LengthInput label="Height of the bottom above the floor" value={c.elevationMm} width={80} hint="Usually 1450 mm (about 540 mm above a worktop)"
                onCommit={(v) => v != null && set({ elevationMm: v })} />
            )}
          </section>
          {info.styles && (
            <section>
              <h4>Type</h4>
              <Seg label="Type" value={c.style ?? ""} options={info.styles} onPick={(v) => set({
                style: v,
                elevationMm: c.kind === "toilet" ? (v === "wallHung" ? Math.max(0, 430 - c.heightMm) : 0)
                  : c.kind === "basin" ? (v === "pedestal" ? 0 : v === "countertop" ? 720 : Math.max(0, 850 - c.heightMm)) : c.elevationMm,
                mounting: c.kind === "toilet" || c.kind === "basin" ? (v === "wallHung" || v === "semiPedestal" ? "wall" : "floor") : c.mounting,
                ...(c.kind === "wardrobe" && v === "sliding" ? { doors: Math.max(2, c.doors), drawers: 0, widthMm: Math.max(900, c.widthMm) } : {}),
              })} />
              {c.kind === "wardrobe" && c.style === "sliding" && <p className="small muted">Doors slide past each other on two tracks, with a finger grip instead of a handle. Any drawers sit behind the doors, so they aren't shown.</p>}
            </section>
          )}
          {c.kind === "basin" && c.style === "countertop" && (
            <section>
              <h4>Bowl shape</h4>
              <Seg label="Bowl shape" value={c.basin || "round"} options={[["round", "Round"], ["oval", "Oval"], ["square", "Soft square"]]} onPick={(v) => set({ basin: v })} />
            </section>
          )}
          {info.mountings && (
            <section>
              <h4>Stands on</h4>
              <Seg label="Mounting" value={c.mounting || "floor"} options={[["floor", "The floor"], ["wall", "Hangs on the wall"]]}
                onPick={(v) => set({ mounting: v, elevationMm: v === "wall" ? Math.max(0, 850 - c.heightMm) : 0 })} />
            </section>
          )}
          {info.basins && (
            <section>
              <h4>Basin</h4>
              <Seg label="Basin" value={c.basin || "inset"} options={[["inset", "Basin forms the top"], ["countertop", "Bowl on a top"], ["none", "No basin"]]} onPick={(v) => set({ basin: v })} />
            </section>
          )}
          {info.taps && (
            <section>
              <h4>Tap {c.tapIncluded ? <span className="muted small">(comes with this product)</span> : <span className="muted small">(an extra, not included)</span>}</h4>
              {!c.options?.tapKey && <Seg label="Tap" value={c.tap || "none"} options={c.kind === "bath" ? [["none", "None"], ["pillars", "Pillar taps"], ["mixer", "Mixer"]] : [["none", "None"], ["mixer", "Mixer tap"], ["pillars", "Pillar taps"]]}
                onPick={(v) => set({ tap: v, tapIncluded: c.tapIncluded && v === "mixer" })} />}
              {!c.tapIncluded && <RealTap c={c} set={set} />}
            </section>
          )}
          {info.wastes && c.style !== "quadrant" && !c.source && (
            <section>
              <h4>Waste position</h4>
              <Seg label="Waste position" value={c.waste || "centre"} options={[["centre", "Centre"], ["end", "End"], ["corner", "Corner"]]} onPick={(v) => set({ waste: v })} />
            </section>
          )}
          {info.wastes && c.source && !opts?.groups.some((g) => g.key === "wastePos") && (
            <p className="muted small">Waste: {c.waste === "end" ? "at one end" : c.waste === "corner" ? "in the corner" : c.waste ? "in the centre" : "where the retailer doesn't say; shown in the centre"}. It's moulded into this tray, so it can't be moved.</p>
          )}
          {opts && <OptionGroups opts={opts} c={c} set={set} />}
          {(c.kind === "ovenCabinet" || c.kind === "tallCabinet" || c.kind === "baseCabinet") && (
            <section>
              <h4>Built-in appliance</h4>
              <RealAppliance c={c} set={set} slot="main" label={c.kind === "baseCabinet" ? "Integrated appliance behind the door" : c.kind === "tallCabinet" && !(c.options?.ovens && c.options.ovens !== "none") ? "Integrated fridge or freezer behind the doors" : "Oven"} />
              {c.kind === "tallCabinet" && c.options?.ovens === "singleCompact" && <RealAppliance c={c} set={set} slot="second" label="Compact oven or microwave above" />}
            </section>
          )}
          {(c.kind === "showerTray" || c.kind === "bath") && <RealShower c={c} set={set} />}
          {(c.kind === "showerTray" || c.kind === "bath") && <RealGlass c={c} set={set} />}
          {c.kind === "sink" && (
            <section>
              <h4>Real tap</h4>
              <RealTap c={c} set={set} />
            </section>
          )}
          {info.sanitary && (
            <section className={missing && !info.hasFront ? "needs" : ""}>
              <h4>{c.kind === "vanityUnit" ? "Basin colour" : "Colour"}</h4>
              <Swatches items={SANITARY} value={c.sanitary ?? ""} onPick={(k) => set({ sanitary: k })} />
            </section>
          )}
          {info.hasFront && (
            <>
              {c.kind !== "mirrorCabinet" && <section>
                <h4>Door style</h4>
                <Seg label="Door style" value={c.doorStyle} options={[["shaker", "Shaker (framed)"], ["slab", "Flat (slab)"]]} onPick={(v) => set({ doorStyle: v })} />
              </section>}
              <section className={missing ? "needs" : ""}>
                <h4>Colour {missing && <span className="needs-tag">Please choose</span>}</h4>
                <Swatches items={FRONTS} value={c.front} onPick={(k) => set({ front: k })} />
              </section>
            </>
          )}
          {(info.hasDoors || info.hasDrawers) && (
            <section className="grid2">
              {info.hasDoors && !(c.kind === "vanityUnit" && c.drawers > 0) && (
                <div><h4>Doors</h4><Seg label="Doors" value={c.doors}
                  options={Array.from({ length: info.maxDoors ?? 2 }, (_, i) => [i + 1, ["One", "Two", "Three", "Four"][i]] as [number, string])
                    .filter(([n]) => !(c.kind === "wardrobe" && c.style === "sliding") || n >= 2)}
                  onPick={(v) => set({ doors: v })} /></div>
              )}
              {info.hasDrawers && !(c.kind === "wardrobe" && c.style === "sliding") && (
                <div><h4>Drawers</h4>
                  <Seg label="Drawers" value={c.drawers}
                    options={(info.drawerChoices
                      ? info.drawerChoices.map((n) => [n, n === 0 ? (c.kind === "vanityUnit" ? "None (doors)" : "None") : String(n)])
                      : c.kind === "drawerCabinet" ? [[2, "2"], [3, "3"], [4, "4"]] : [[0, "None"], [1, "One on top"]]) as [number, string][]}
                    onPick={(v) => set({ drawers: v, doors: c.kind === "vanityUnit" && v === 0 && c.doors === 0 ? 2 : c.doors })} />
                </div>
              )}
            </section>
          )}
          {info.hasFront && c.kind !== "mirrorCabinet" && (
            <section>
              <h4>Handles</h4>
              <div className="handle-row">
                {(["bar", "bow", "knob", "cup", "jpull", "none", "separate"] as const).map((h) => (
                  <button key={h} className={`type-tile sm ${c.handle === h ? "on" : ""}`} onClick={() => set({ handle: h })}
                    title={h === "separate" ? "No handles: they're sold separately (e.g. IKEA PAX doors)" : h === "none" ? "Handleless: a finger grip along the edge" : undefined}>
                    <svg viewBox="0 0 100 100" aria-hidden="true"><path d={HANDLE_PICS[h === "separate" ? "none" : h]} /></svg>
                    <span>{h === "bar" ? "Bar" : h === "bow" ? "Bow" : h === "knob" ? "Knob" : h === "cup" ? "Cup" : h === "jpull" ? "J-pull" : h === "none" ? "Finger grip" : "Sold separately"}</span>
                  </button>
                ))}
              </div>
              {c.handle !== "none" && c.handle !== "separate" && <Swatches items={HANDLE_FINISHES} value={c.handleFinish} onPick={(k) => set({ handleFinish: k })} />}
              {(c.handle === "bar" || c.handle === "cup") && (c.doors ?? 0) > 0 && (
                <Seg label="Door handles" value={c.options?.handleOrientation ?? "vertical"} options={[["vertical", "Upright on doors"], ["horizontal", "Across the doors"]]}
                  onPick={(v) => set({ options: { ...(c.options ?? {}), handleOrientation: v } })} />
              )}
              {(c.handle === "bar" || c.handle === "bow") && (
                <Seg label="Handle size" value={c.options?.handleLength ?? "auto"} options={[["auto", "Size: to suit each front"], ["128", "128 mm"], ["160", "160 mm"], ["224", "224 mm"], ["320", "320 mm"]]}
                  onPick={(v) => { const o = { ...(c.options ?? {}) }; if (v === "auto") delete o.handleLength; else o.handleLength = v; set({ options: o }); }} />
              )}
            </section>
          )}
          {info.hasShelves && (
            <section>
              <h4>Shelves inside</h4>
              <Seg label="Shelves" value={c.shelves} options={[[0, "None"], [1, "1"], [2, "2"], [3, "3"], [4, "4"]]} onPick={(v) => set({ shelves: v })} />
            </section>
          )}
          {(info.hasWorktop || c.kind === "worktop") && (
            <section>
              <h4>Worktop</h4>
              {info.hasWorktop && (
                <label className="check"><input type="checkbox" checked={c.worktop} onChange={(e) => set({ worktop: e.target.checked })} /> Include a worktop on top</label>
              )}
              {(c.worktop || c.kind === "worktop") && <Swatches items={WORKTOPS} value={c.worktopFinish} onPick={(k) => set({ worktopFinish: k, options: Object.fromEntries(Object.entries(c.options ?? {}).filter(([o]) => !o.startsWith("worktop"))) })} />}
              {c.worktop && c.kind !== "worktop" && REAL_WORKTOPS.length > 0 && (
                <>
                  <p className="muted small">Or a retailer's worktop (its own thickness, depth, front edge and pattern):</p>
                  <div className="opt-swatches">
                    {REAL_WORKTOPS.map((w) => {
                      const on = c.worktopFinish === w.config.worktopFinish;
                      const img = swatchImage(w.config.worktopFinish);
                      return (
                        <button key={w.key} className={`opt-swatch ${on ? "on" : ""}`} aria-pressed={on} title={`${w.name} (${w.retailer} ${w.code})`}
                          onClick={() => set({ worktopFinish: w.config.worktopFinish, options: { ...Object.fromEntries(Object.entries(c.options ?? {}).filter(([o]) => !o.startsWith("worktop"))), ...worktopOptions(w.config) } })}>
                          <span style={img ? { backgroundImage: `url(${img})`, backgroundSize: "cover" } : { background: "#ccc" }} />
                          <small>{w.name.replace(/^(GoodHome|Howdens|Wickes)\s+/, "").slice(0, 42)}</small>
                        </button>
                      );
                    })}
                  </div>
                </>
              )}
              {c.worktop && c.kind !== "worktop" && (
                <>
                  <p className="muted small">
                    {c.options?.worktopT ? `${c.options.worktopT} mm thick, ` : "38 mm thick, "}
                    {({ square: "square front edge", bullnose: "bullnose front edge", postformed: "post-formed (rounded) front edge" } as Record<string, string>)[c.options?.worktopEdge ?? ""] ?? "rounded front edge"}.
                    {" "}Where two lengths meet in a corner they are joined as this worktop calls for: mitred (square edges), mason's mitre (rounded edges) or butt-jointed (solid wood).
                  </p>
                  <Seg label="Corner joint" value={c.options?.worktopJoin ?? "auto"} options={[["auto", "Corner joint: automatic"], ["mitre", "Mitre"], ["masons", "Mason's mitre"], ["butt", "Butt joint"]]}
                    onPick={(v) => set({ options: { ...(c.options ?? {}), worktopJoin: v } })} />
                  {editing && <p className="muted small">A kitchen has one worktop: saving puts it on every base unit in the room (one step to undo).</p>}
                </>
              )}
            </section>
          )}
          {info.appliance && !info.hasFront && (
            <section className={missing ? "needs" : ""}>
              <h4>Finish {missing && <span className="needs-tag">Please choose</span>}</h4>
              <Swatches items={c.kind === "hob" ? APPLIANCE_FINISHES.filter((o) => o.key.includes("black")) : APPLIANCE_FINISHES} value={c.applianceFinish} onPick={(k) => set({ applianceFinish: k })} />
            </section>
          )}
          {info.hasFront && info.room === "kitchen" && !["wallCabinet", "worktop"].includes(c.kind) && (
            <label className="check"><input type="checkbox" checked={c.plinth} onChange={(e) => set({ plinth: e.target.checked })} /> Plinth along the bottom</label>
          )}
        </div>
      </div>
      <footer className="modal-foot pad">
        {missing && <span className="muted small">Choose a {info.hasFront ? "colour" : "finish"} to continue.</span>}
        <span className="spacer" />
        <button className="btn" onClick={onClose}>Cancel</button>
        <button className="btn primary" disabled={missing || !!error} onClick={go}>
          {editing ? "Save changes" : "Add to Room"}
        </button>
      </footer>
    </Modal>
  );
}

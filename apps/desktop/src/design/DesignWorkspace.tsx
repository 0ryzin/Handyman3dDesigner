import { PanelAreaEditor, sheetOf } from "./PanelAreaEditor";
import { SmoothnessReadout, smoothnessOn } from "./Smoothness";
import { ProposalDialog } from "./Proposal";
import { useCallback, useEffect, useRef, useState } from "react";
import { api, Basket, BASKET_CHANGED, LibraryProduct, money, designApi, DesignView, Edit, errorText, ItemView, OpeningSpec, OpeningView, Outline, ProductConfig, Project, RoomView, SceneView } from "../api";
import { ProductLibrary } from "./ProductLibrary";
import { ProductConfigurator } from "./ProductConfigurator";
import { PanelPlacer, spansAgainstWalls } from "./PanelPlacer";
import { FRONTS, kindInfo, needsVariant, optionName, remember, rememberedConfig, Snap, worktopName, worktopOptions } from "./products";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { Modal } from "../components/Modal";
import { ShopBrowser } from "../components/ShopBrowser";
import { productFinishKey } from "./finishes";
import { Icon } from "../components/Icon";
import { useToast } from "../components/Toast";
import { findLayout } from "./layouts";
import { FinishPicker } from "./FinishPicker";
import { WallBandPicker } from "./WallBandPicker";
import { OpeningForm } from "./OpeningForm";
import { PlanPreview } from "./PlanPreview";
import { PlanEditor } from "./PlanEditor";
import { RoomWizard } from "./RoomWizard";
import { LengthInput, mmText } from "./units";
import { NavMode, OpeningDrag, Picked, Placing, Quality, RenderView, Viewport3D, ViewportHandle, WallMode } from "./Viewport3D";
import { OpeningPanel } from "./OpeningPanel";
import { addPlacedToBasket } from "../components/BasketPanel";
import { MaterialsPanel } from "./MaterialsPanel";

function savedText(at: number): string {
  if (!at) return "";
  const d = new Date(at * 1000);
  const secs = (Date.now() - d.getTime()) / 1000;
  if (secs < 60) return "Saved just now";
  return `Saved at ${d.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" })}`;
}

type Dialog =
  | { kind: "opening"; existing?: OpeningSpec; wall?: number; type?: OpeningSpec["kind"] }
  | { kind: "configure"; config: ProductConfig; editing?: ItemView }
  | { kind: "shop" }
  | { kind: "render" }
  | { kind: "proposal" }
  | { kind: "surface"; product: LibraryProduct }
  | { kind: "variant"; config: ProductConfig; snap: Snap }
  | { kind: "removeItem"; item: ItemView }
  | { kind: "remove"; opening: OpeningView }
  | { kind: "restart" }
  | null;

/** The room designer for one project: guided creation first, then the 3D room with its side panel. */
/** Ceiling finishes offered straight away: smooth white by default, textured, and a few colours. */
const CEILINGS: [string, string][] = [
  ["paint.ceiling-white", "Smooth white"],
  ["ceiling.stipple-white", "Textured (stippled) white"],
  ["paint.warm-white", "Warm white"],
  ["paint.dove-grey", "Dove grey"],
  ["paint.duck-egg", "Duck egg blue"],
];

export function DesignWorkspace({ project, pending, onPendingUsed }: {
  project: Project;
  /** A product chosen in Shop to add to this room. */
  pending?: ProductConfig | null;
  onPendingUsed?: () => void;
}) {
  const [view, setView] = useState<DesignView | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [stage, setStage] = useState<"design" | "openings" | "restart">("design");
  const [selected, setSelected] = useState<Picked>(null);
  const [wallMode, setWallMode] = useState<WallMode>("auto");
  const [navMode, setNavMode] = useState<NavMode>("turn");
  const [viewKind, setViewKind] = useState<"3d" | "plan">("3d");
  const [quality, setQualityState] = useState<Quality>(() => {
    try { return localStorage.getItem("h3d.quality") === "high" ? "high" : "standard"; } catch { return "standard"; }
  });
  const setQuality = (q: Quality) => { setQualityState(q); try { localStorage.setItem("h3d.quality", q); } catch { /* not kept */ } };
  // High quality also draws models with finer curves and rounder edges: rebuild the room's models.
  useEffect(() => {
    let alive = true;
    designApi.setDetail(quality === "high" ? 2 : 1)
      .then(() => designApi.get(project.id))
      .then((v) => { if (alive && v.room) setView(v); })
      .catch(() => undefined);
    return () => { alive = false; };
  }, [quality, project.id]);
  /**
   * The final picture: the room's models are rebuilt with the finest curves and edges (a level used
   * only here, so the everyday view stays light), pictured, then put back as they were.
   */
  async function finalRender(w: number, h: number, n: number, p: (f: number) => void, cancelled: () => boolean, v: RenderView): Promise<string | null> {
    if (!vp.current) return null;
    let fine = false;
    try {
      await designApi.setDetail(3);
      const fv = await designApi.get(project.id);
      if (fv.room) { setView(fv); fine = true; }
      // Let the 3D view take the finer models before the picture is taken.
      await new Promise((res) => requestAnimationFrame(() => setTimeout(res, 120)));
    } catch { /* drawn at the current detail */ }
    try {
      return vp.current ? await vp.current.finalRender(w, h, n, p, cancelled, v) : null;
    } finally {
      try {
        await designApi.setDetail(quality === "high" ? 2 : 1);
        if (fine) { const back = await designApi.get(project.id); if (back.room) setView(back); }
      } catch { /* the next change redraws it */ }
    }
  }
  const drag = useRef<{ busy: boolean; next: { spec: OpeningSpec; done: boolean } | null; base: OpeningSpec | null }>({ busy: false, next: null, base: null });
  const [dialog, setDialog] = useState<Dialog>(null);
  // The basket, to show whether a selected product is in it (the room and basket are separate).
  const [basket, setBasket] = useState<Basket | null>(null);
  useEffect(() => {
    let alive = true;
    const f = () => api.getBasket(project.id).then((b) => alive && setBasket(b)).catch(() => undefined);
    void f();
    window.addEventListener(BASKET_CHANGED, f);
    return () => { alive = false; window.removeEventListener(BASKET_CHANGED, f); };
  }, [project.id]);
  const [busy, setBusy] = useState(false);
  const [resetKey, setResetKey] = useState(0);
  const [, tick] = useState(0);
  const vp = useRef<ViewportHandle>(null);
  const [panelTab, setPanelTab] = useState<"room" | "products">("room");
  const [libVersion, setLibVersion] = useState(0);
  // A product sent from Shop opens its options as soon as the room is ready.
  useEffect(() => {
    if (!pending || !view?.room) return;
    setPanelTab("products");
    setDialog({ kind: "configure", config: pending });
    onPendingUsed?.();
  }, [pending, view?.room]); // eslint-disable-line react-hooks/exhaustive-deps
  // Placing wall panels: each click on a wall in 3D puts one panel of this product there.
  const [panelPlacing, setPanelPlacing] = useState<LibraryProduct | null>(null);
  const [panelProducts, setPanelProducts] = useState<LibraryProduct[]>([]);
  const selectNewPanel = useRef(false);
  const [lightProducts, setLightProducts] = useState<LibraryProduct[]>([]);
  const [productNames, setProductNames] = useState<Record<string, string>>({});
  useEffect(() => {
    api.productLibrary().then((l) => {
      setPanelProducts(l.filter((p) => p.category === "Wall panels"));
      setLightProducts(l.filter((p) => p.kind === "ceilingLight"));
      setProductNames(Object.fromEntries(l.filter((p) => p.shopKey).map((p) => [`shop:${p.shopKey}`, p.name])));
    }).catch(() => setPanelProducts([]));
  }, []);
  useEffect(() => {
    if (!panelPlacing) return;
    const k = (e: KeyboardEvent) => { if (e.key === "Escape") setPanelPlacing(null); };
    window.addEventListener("keydown", k);
    return () => window.removeEventListener("keydown", k);
  }, [panelPlacing]);
  // A panel just placed is selected, so it can be sized straight away.
  useEffect(() => {
    if (!selectNewPanel.current || !view?.room) return;
    selectNewPanel.current = false;
    const ids = (view.room.panelAreas ?? []).map((a) => Number(a.id.slice(1)) || 0);
    if (ids.length) { setSelected({ kind: "panel", id: `W${Math.max(...ids)}` }); setPanelTab("room"); }
  }, [view]); // eslint-disable-line react-hooks/exhaustive-deps
  const [defaults, setDefaults] = useState<ProductConfig[]>([]);
  const [placing, setPlacing] = useState<(Placing & { fromDrag: boolean }) | null>(null);
  const [itemPreview, setItemPreview] = useState<SceneView | null>(null);
  const toast = useToast();

  useEffect(() => {
    designApi.get(project.id).then(setView).catch((e) => setLoadError(errorText(e)));
  }, [project.id]);
  useEffect(() => { const t = setInterval(() => tick((x) => x + 1), 30_000); return () => clearInterval(t); }, []);
  useEffect(() => { designApi.productDefaults().then(setDefaults).catch(() => undefined); }, []);
  // The selected product's own geometry, used as the ghost while dragging it.
  const selItemConfig = selected?.kind === "item" ? view?.items.find((i) => i.id === selected.id)?.config : undefined;
  useEffect(() => {
    if (!selItemConfig) { setItemPreview(null); return; }
    let alive = true;
    designApi.productPreview(selItemConfig).then((p) => alive && setItemPreview(p)).catch(() => undefined);
    return () => { alive = false; };
  }, [JSON.stringify(selItemConfig)]); // eslint-disable-line react-hooks/exhaustive-deps

  const run = useCallback(async (f: () => Promise<DesignView>, done?: string) => {
    setBusy(true);
    try {
      const v = await f();
      setView(v);
      if (done) toast(done);
      return true;
    } catch (e) {
      toast(errorText(e), "error");
      setResetKey((k) => k + 1); // put the typed value back
      return false;
    } finally { setBusy(false); }
  }, [toast]);
  const apply = useCallback((edit: Edit, done?: string) => run(() => designApi.apply(project.id, edit), done), [run, project.id]);
  const undo = useCallback(() => view?.undo && run(() => designApi.undo(project.id), `Undid ${view.undo}`), [run, view, project.id]);
  const redo = useCallback(() => view?.redo && run(() => designApi.redo(project.id), `Redid ${view.redo}`), [run, view, project.id]);

  /**
   * A door/window is being dragged in 3D. While dragging, each position is shown with a preview that
   * isn't saved (at most one request at a time; the latest position wins). Letting go saves it as one
   * undo step.
   */
  const onDragOpening = useCallback((label: string, change: OpeningDrag, done: boolean) => {
    const d = drag.current;
    const room = view?.room;
    if (!d.base || d.base.label !== label) {
      const o = room?.openings.find((x) => x.label === label);
      if (!o) return;
      d.base = { label: o.label, kind: o.kind, wall: o.wall, from: o.from, distanceMm: o.distanceMm, widthMm: o.widthMm, heightMm: o.heightMm, sillMm: o.sillMm, hinge: o.hinge, swing: o.swing, style: o.style ?? "", options: o.options ?? {} };
    }
    const base = d.base;
    const len = room?.walls[base.wall]?.lengthMm ?? 0;
    let spec: OpeningSpec;
    if (change.kind === "along") {
      spec = base.from === "left"
        ? { ...base, distanceMm: Math.round(len - change.fromRightMm - base.widthMm) }
        : { ...base, from: "right", distanceMm: change.fromRightMm };
    } else {
      spec = { ...base, sillMm: change.sillMm };
    }
    d.next = { spec, done };
    const pump = async () => {
      if (d.busy || !d.next) return;
      const job = d.next;
      d.next = null;
      d.busy = true;
      try {
        const edit: Edit = { edit: "setOpening", opening: job.spec };
        const v = job.done ? await designApi.apply(project.id, edit) : await designApi.tryEdit(project.id, edit);
        setView(v);
      } catch (e) {
        if (job.done) { toast(errorText(e), "error"); designApi.get(project.id).then(setView).catch(() => undefined); }
      } finally {
        d.busy = false;
        if (job.done) d.base = null;
        void pump();
      }
    };
    void pump();
  }, [view, project.id, toast]);

  /** Starts putting a product into the room: a ghost follows the pointer until a click. */
  const startPlacing = useCallback(async (config: ProductConfig, fromDrag: boolean) => {
    const shown = { ...config, front: config.front || "front.white-matt", applianceFinish: config.applianceFinish || "appliance.steel" };
    try {
      const preview = await designApi.productPreview(shown);
      setSelected(null);
      setPlacing({ config, preview, rot: 0, fromDrag });
    } catch (e) { toast(errorText(e), "error"); }
  }, [toast]);
  const addAt = useCallback(async (config: ProductConfig, snap: Snap) => {
    try {
      const before = new Set(view?.items.map((i) => i.id) ?? []);
      const placed = snap.patch ? { ...config, ...snap.patch } : config;
      const v = await designApi.apply(project.id, { edit: "addItem", item: { id: "", config: placed, xMm: Math.round(snap.x), yMm: Math.round(snap.y), rotationDeg: snap.rot } });
      setView(v);
      setPlacing(null);
      remember(config);
      const added = v.items.find((i) => !before.has(i.id));
      if (added) setSelected({ kind: "item", id: added.id });
      toast(`Added the ${kindInfo(config.kind).name.toLowerCase()}${snap.note ? `, ${snap.note}` : ""}. Drag it to move it.`);
    } catch (e) { toast(errorText(e), "error"); }
  }, [view, project.id, toast]);
  const onPlace = useCallback((snap: Snap) => {
    if (!placing) return;
    // Dragged in without a colour chosen: ask, rather than picking one.
    if (needsVariant(placing.config)) { setDialog({ kind: "variant", config: placing.config, snap }); return; }
    void addAt(placing.config, snap);
  }, [placing, addAt]);
  const updateItem = useCallback((it: ItemView, patch: Partial<ItemView>, done?: string) => {
    const item = { id: it.id, config: patch.config ?? it.config, xMm: Math.round(patch.xMm ?? it.xMm), yMm: Math.round(patch.yMm ?? it.yMm), rotationDeg: patch.rotationDeg ?? it.rotationDeg };
    return apply({ edit: "updateItem", item }, done);
  }, [apply]);
  const onMoveItem = useCallback((id: string, s: Snap) => {
    const it = view?.items.find((i) => i.id === id);
    if (it) void updateItem(it, { xMm: s.x, yMm: s.y, rotationDeg: s.rot, config: s.patch ? { ...it.config, ...s.patch } : undefined });
  }, [view, updateItem]);
  const onTurnItem = useCallback((id: string, by: number) => {
    const it = view?.items.find((i) => i.id === id);
    if (it) void updateItem(it, { rotationDeg: ((it.rotationDeg + by) % 360 + 360) % 360 });
  }, [view, updateItem]);
  const turnPlacing = useCallback(() => setPlacing((p) => (p ? { ...p, rot: (p.rot + 90) % 360 } : p)), []);
  const cancelPlacing = useCallback(() => setPlacing(null), []);

  useEffect(() => {
    const k = (e: KeyboardEvent) => {
      const typing = (e.target as HTMLElement)?.closest?.("input, textarea, select");
      if (typing || !(e.ctrlKey || e.metaKey)) return;
      const key = e.key.toLowerCase();
      if (key === "z" && !e.shiftKey) { e.preventDefault(); void undo(); }
      if (key === "y" || (key === "z" && e.shiftKey)) { e.preventDefault(); void redo(); }
    };
    window.addEventListener("keydown", k);
    return () => window.removeEventListener("keydown", k);
  }, [undo, redo]);

  if (loadError) return <div className="pad"><p className="problem">{loadError}</p></div>;
  if (!view) return <div className="pad muted">Opening the room…</div>;

  if (!view.room || stage === "restart") {
    return (
      <RoomWizard project={project}
        onCancel={stage === "restart" ? () => setStage("design") : undefined}
        onCreated={(v) => { setView(v); setSelected(null); setStage("openings"); }} />
    );
  }
  const room = view.room;

  if (stage === "openings") {
    return (
      <div className="wizard">
        <div className="wizard-head">
          <h2>Add the doors and windows</h2>
          <p className="muted">Add them now, or carry on and add them later. Click a wall on the plan to put a door or window on it.</p>
        </div>
        <div className="wizard-body">
          <div className="wizard-form">
            <OpeningList room={room} onEdit={(o) => setDialog({ kind: "opening", existing: o })} onRemove={(o) => setDialog({ kind: "remove", opening: o })} />
            <div className="wbw-actions">
              <button className="btn" onClick={() => setDialog({ kind: "opening", type: "door" })}><Icon name="plus" size={15} /> Add a door</button>
              <button className="btn" onClick={() => setDialog({ kind: "opening", type: "window" })}><Icon name="plus" size={15} /> Add a window</button>
            </div>
          </div>
          <div className="wizard-preview">
            <PlanPreview room={room} height={340} onWallClick={(i) => setDialog({ kind: "opening", wall: i, type: "door" })} />
          </div>
        </div>
        <div className="wizard-foot">
          <span className="spacer" />
          <button className="btn primary" onClick={() => setStage("design")}>
            {room.openings.length ? "Continue to the 3D room" : "Skip for now and see the 3D room"} <Icon name="open" size={16} />
          </button>
        </div>
        {dialogs()}
      </div>
    );
  }

  function dialogs() {
    if (!dialog || !view?.room) return null;
    if (dialog.kind === "configure") {
      const ed = dialog.editing;
      return (
        <ProductConfigurator initial={dialog.config} editing={!!ed} onClose={() => setDialog(null)}
          onAdd={(c) => { setDialog(null); remember(c); void startPlacing(c, false); }}
          onSave={async (c) => {
            if (!ed) return;
            // A changed worktop goes on every base unit in the room (a kitchen has one worktop).
            const before = ed.config;
            const worktopChanged = c.worktop && (c.worktopFinish !== before.worktopFinish || JSON.stringify(worktopOptions(c)) !== JSON.stringify(worktopOptions(before)));
            if (await updateItem(ed, { config: c }, "Saved")) {
              if (worktopChanged && (view?.items ?? []).some((o) => o.id !== ed.id && o.config.worktop && o.config.kind !== "worktop")) {
                await apply({ edit: "setWorktop", finish: c.worktopFinish, options: worktopOptions(c) }, `Worktop: ${worktopName(c)} on every base unit`);
              }
              remember(c);
              setDialog(null);
            }
          }} />
      );
    }
    if (dialog.kind === "render") {
      return <FinalRender name={project.name} onClose={() => setDialog(null)} render={finalRender} />;
    }
    if (dialog.kind === "proposal" && view?.room) {
      return <ProposalDialog project={project} view={view} render={finalRender} onClose={() => setDialog(null)} />;
    }
    if (dialog.kind === "shop") {
      return (
        <Modal title="Real products" onClose={() => { setDialog(null); setLibVersion((v) => v + 1); }} huge>
          <ShopBrowser inRoom basketProjectId={project.id} startRoom={project.roomType} onAddToRoom={(c) => { setLibVersion((v) => v + 1); setDialog({ kind: "configure", config: c }); }} />
        </Modal>
      );
    }
    if (dialog.kind === "surface") {
      const p = dialog.product;
      const key = productFinishKey(p.shopKey);
      const uses = p.spec?.uses ?? ["floor"];
      const done = (ok: boolean) => { if (ok) setDialog(null); };
      // Wall panels are placed as the physical sheets, on the walls (or parts of walls) chosen.
      if (p.category === "Wall panels" && view) {
        return (
          <Modal title={`Where should ${p.name} go?`} onClose={() => setDialog(null)}>
            <PanelPlacer product={p} view={view} apply={apply} onDone={() => setDialog(null)} />
          </Modal>
        );
      }
      return (
        <Modal title={`Where should ${p.name} go?`} onClose={() => setDialog(null)}>
          <div className="form">
            {p.spec?.options?.coverageM2PerL
              ? <p className="small muted">{p.retailer} · code {p.code} · {p.spec.options.paintColour || p.colour}{p.spec.options.paintFinish ? `, ${p.spec.options.paintFinish.toLowerCase()}` : ""} · {p.spec.options.tinLitres} L tin · covers {p.spec.options.coverageM2PerL} m² per litre per coat ({p.retailer}'s figure). Smart Paint works out the tins in the Room tab.</p>
              : <p className="small muted">{p.retailer} · code {p.code} · {p.widthMm} × {p.depthMm} mm. The pattern is drawn at its real size, in colours taken from the product photo.</p>}
            <div className="wbw-actions">
              {uses.includes("floor") && <button className="btn primary" onClick={async () => done(await apply({ edit: "setFinish", target: "floor", key }, `Floor: ${p.name}`))}>The floor</button>}
              {uses.includes("wall") && <button className="btn" onClick={async () => done(await apply({ edit: "setFinish", target: "walls", key }, `Walls: ${p.name}`))}>All walls</button>}
              {(uses as string[]).includes("ceiling") && <button className="btn" onClick={async () => done(await apply({ edit: "setFinish", target: "ceiling", key }, `Ceiling: ${p.name}`))}>The ceiling</button>}
              {uses.includes("wall") && view.room?.walls.map((w) => (
                <button key={w.index} className="btn sm" onClick={async () => done(await apply({ edit: "setFinish", target: `wall:${w.index}`, key }, `Wall ${w.label}: ${p.name}`))}>Wall {w.label}</button>
              ))}
            </div>
            {uses.includes("wall") && <>
              <p className="small muted">Or as a band on the lower part of the walls, with the wall finish above:</p>
              <div className="wbw-actions">
                {[900, 1200, 2000].filter((h) => h < (view.room?.ceilingMm ?? 2400)).map((h) => (
                  <button key={h} className="btn sm" onClick={async () => done(await apply({ edit: "setWallBand", target: "walls", key, heightMm: h }, `Tiled band: ${p.name}`))}>All walls up to {mmText(h)}</button>
                ))}
              </div>
              <p className="muted small">Any other height, or a band on one wall only: Room tab, Tiled band (or click a wall).</p>
            </>}
          </div>
        </Modal>
      );
    }
    if (dialog.kind === "variant") {
      return (
        <ProductConfigurator initial={dialog.config} onClose={() => { setDialog(null); setPlacing(null); }}
          onAdd={(c) => { setDialog(null); void addAt(c, dialog.snap); }} />
      );
    }
    if (dialog.kind === "removeItem") {
      const it = dialog.item;
      return (
        <ConfirmDialog title={`Remove the ${it.name.toLowerCase()}?`} confirmLabel="Remove" danger onCancel={() => setDialog(null)}
          onConfirm={async () => { setDialog(null); if (await apply({ edit: "removeItem", id: it.id }, `Removed the ${it.name.toLowerCase()}. You can undo this.`)) setSelected(null); }}>
          <p>The {it.name.toLowerCase()} ({it.config.widthMm} mm wide) will be taken out of the room.</p>
          <p className="muted small">You can bring it back with Undo.</p>
        </ConfirmDialog>
      );
    }
    if (dialog.kind === "opening") {
      return (
        <OpeningForm projectId={project.id} room={view.room} existing={dialog.existing} wall={dialog.wall} kind={dialog.type}
          onClose={() => setDialog(null)}
          onSaved={(v) => {
            const before = new Set(view?.room?.openings.map((o) => o.label) ?? []);
            setView(v);
            setDialog(null);
            const added = v.room?.openings.find((o) => !before.has(o.label));
            if (added && stage === "design") setSelected({ kind: "opening", label: added.label });
            toast(dialog.existing ? `Saved ${dialog.existing.label}` : added ? `Added ${added.label}. Drag it in the 3D room to move it.` : "Saved");
          }} />
      );
    }
    if (dialog.kind === "remove") {
      const o = dialog.opening;
      return (
        <ConfirmDialog title={`Remove ${o.label}?`} confirmLabel="Remove" danger
          onCancel={() => setDialog(null)}
          onConfirm={async () => {
            setDialog(null);
            if (await apply({ edit: "removeOpening", label: o.label }, `Removed ${o.label}. You can undo this.`)) setSelected(null);
          }}>
          <p>{o.name} {o.label} on wall {room.walls[o.wall]?.label ?? "?"} will be removed.</p>
          <p className="muted small">You can bring it back with Undo.</p>
        </ConfirmDialog>
      );
    }
    return (
      <ConfirmDialog title="Start again with a different shape?" confirmLabel="Start again"
        onCancel={() => setDialog(null)}
        onConfirm={() => { setDialog(null); setStage("restart"); }}>
        <p>You'll describe the room again from the beginning. Doors, windows and colours are not kept.</p>
        <p className="muted small">If you change your mind afterwards, Undo brings the current room back.</p>
      </ConfirmDialog>
    );
  }

  /** A click on wall `wallIx` at `along` mm while placing panels: one panel there, snapped to the
   * corner or the panels beside it, standing on a bath or shower tray in front of it if there is one. */
  async function placePanel(wallIx: number, along: number) {
    const p = panelPlacing;
    const r = view?.room;
    if (!p || !r) return;
    const w = r.walls[wallIx];
    const [sw, sh] = sheetOf(p);
    const key = productFinishKey(p.shopKey);
    const others = (r.panelAreas ?? []).filter((a) => a.wall === wallIx);
    const inside = others.find((a) => along >= a.fromMm && along <= a.toMm);
    if (inside) { setSelected({ kind: "panel", id: inside.id }); return; }
    // On a bath or shower tray standing against this wall here, the panels start on its rim.
    let bottom = 0;
    for (const it of view.items.filter((i) => ["bath", "showerTray", "showerBath"].includes(i.config.kind))) {
      for (const [wi, a, b] of spansAgainstWalls(r, it)) {
        if (wi === wallIx && along >= a - 50 && along <= b + 50) bottom = Math.max(bottom, (it.config.elevationMm || 0) + it.config.heightMm);
      }
    }
    let from = along - sw / 2;
    if (from < 150) from = 0;
    for (const a of others) {
      if (Math.abs(from - a.toMm) < 150) from = a.toMm;
      if (Math.abs(from + sw - a.fromMm) < 150) from = a.fromMm - sw;
    }
    from = Math.max(0, Math.min(from, w.lengthMm - Math.min(sw, w.lengthMm)));
    let to = Math.min(w.lengthMm, from + sw);
    const next = others.filter((a) => a.fromMm >= from).sort((a, b) => a.fromMm - b.fromMm)[0];
    if (next && to > next.fromMm) to = next.fromMm;
    if (to - from < 50) return;
    const top = Math.min(r.ceilingMm, bottom + sh);
    selectNewPanel.current = true;
    await apply({ edit: "setPanels", area: { id: "", wall: wallIx, key, fromMm: Math.round(from), toMm: Math.round(to), bottomMm: Math.round(bottom), topMm: Math.round(top) } }, `${p.name}: wall ${w.label}`);
  }

  const sel = selected;
  const selPanel = sel?.kind === "panel" ? (room.panelAreas ?? []).find((a) => a.id === sel.id) ?? null : null;
  const selWall = sel?.kind === "wall" ? room.walls[sel.index] : null;
  const selOpening = sel?.kind === "opening" ? room.openings.find((o) => o.label === sel.label) ?? null : null;
  const selItem = sel?.kind === "item" ? view.items.find((i) => i.id === sel.id) ?? null : null;

  return (
    <div className="designer">
      <div className="d-toolbar">
        <button className="tbtn" onClick={() => void undo()} disabled={!view.undo || busy} title={view.undo ? `Undo ${view.undo} (Ctrl+Z)` : "Nothing to undo"}>
          <Icon name="undo" size={18} /><span>Undo</span>
        </button>
        <button className="tbtn" onClick={() => void redo()} disabled={!view.redo || busy} title={view.redo ? `Redo ${view.redo} (Ctrl+Y)` : "Nothing to redo"}>
          <Icon name="redo" size={18} /><span>Redo</span>
        </button>
        <span className="saved" title="Every change is saved automatically"><Icon name="check" size={14} /> {savedText(view.savedAt)}</span>
        <span className="tsep" />
        <div className="seg sm" role="radiogroup" aria-label="View">
          <button role="radio" aria-checked={viewKind === "3d"} className={viewKind === "3d" ? "on" : ""} onClick={() => setViewKind("3d")} title="The room in 3D">3D</button>
          <button role="radio" aria-checked={viewKind === "plan"} className={viewKind === "plan" ? "on" : ""} onClick={() => setViewKind("plan")} title="The floor plan: type lengths, drag corners, move doors and windows">Plan</button>
        </div>
        <span className="tsep" />
        <button className="tbtn" onClick={() => vp.current?.fit()} title="Show the whole room"><Icon name="fit" size={18} /><span>Whole room</span></button>
        <button className="tbtn" onClick={() => vp.current?.top()} title="Look straight down from above"><Icon name="top" size={18} /><span>From above</span></button>
        <button className="tbtn" onClick={() => vp.current?.turn(-1)} title="Walk round the room to the left"><Icon name="turnLeft" size={18} /><span>Turn</span></button>
        <button className="tbtn" onClick={() => vp.current?.turn(1)} title="Walk round the room to the right"><Icon name="turnRight" size={18} /><span>Turn</span></button>
        <div className="seg sm" role="radiogroup" aria-label="What dragging does">
          <button role="radio" aria-checked={navMode === "turn"} className={navMode === "turn" ? "on" : ""} onClick={() => setNavMode("turn")} title="Dragging turns the view round the room">Drag turns</button>
          <button role="radio" aria-checked={navMode === "slide"} className={navMode === "slide" ? "on" : ""} onClick={() => setNavMode("slide")} title="Dragging slides the view sideways (handy on a laptop trackpad)">Drag slides</button>
        </div>
        <span className="tsep" />
        <div className="seg sm" role="radiogroup" aria-label="Picture quality">
          <button role="radio" aria-checked={quality === "standard"} className={quality === "standard" ? "on" : ""} onClick={() => setQuality("standard")} title="Smooth on any laptop">Standard</button>
          <button role="radio" aria-checked={quality === "high"} className={quality === "high" ? "on" : ""} onClick={() => setQuality("high")} title="Softer shading and sharper shadows. Use it if the room still moves smoothly.">High quality</button>
        </div>
        <button className="btn sm" disabled={viewKind !== "3d"} onClick={() => setDialog({ kind: "render" })} title="A finished picture of this view, up to 4K, for the customer">Final render…</button>
        <button className="btn sm" disabled={viewKind !== "3d" || !view?.room} onClick={() => setDialog({ kind: "proposal" })} title="Pictures, plan, elevations, products and prices for the customer, to print or save as a PDF">Customer proposal…</button>
        <div className="seg sm" role="radiogroup" aria-label="Walls">
          {([["auto", "Walls cut away", "Walls between you and the room fade so you can see in"], ["up", "All walls", "Show every wall"], ["see-through", "See-through", "Make every wall see-through"]] as const).map(([id, label, tip]) => (
            <button key={id} role="radio" aria-checked={wallMode === id} className={wallMode === id ? "on" : ""} title={tip} onClick={() => setWallMode(id)}>{label}</button>
          ))}
        </div>
      </div>
      <div className="d-body">
        <aside className="d-panel">
          <div className="panel-tabs" role="tablist">
            <button role="tab" aria-selected={panelTab === "room"} className={panelTab === "room" ? "on" : ""} onClick={() => setPanelTab("room")}>Room</button>
            <button role="tab" aria-selected={panelTab === "products"} className={panelTab === "products" ? "on" : ""} onClick={() => setPanelTab("products")}>Add to Room</button>
          </div>
          {selItem && (
            <section className="d-card sel-card">
              <button className="icon-btn close-sel" onClick={() => setSelected(null)} aria-label="Close"><Icon name="close" size={16} /></button>
              <h3>{selItem.name} <span className="muted small">{selItem.id}</span></h3>
              <p className="muted small">
                {selItem.config.widthMm} × {selItem.config.heightMm} × {selItem.config.depthMm} mm
                {selItem.config.front && ` · ${optionName(FRONTS, selItem.config.front)}`}
                {selItem.config.worktop && ` · ${worktopName(selItem.config)} worktop`}
              </p>
              {selItem.problem && <p className="problem">{selItem.problem}</p>}
              {(selItem.joins ?? []).map((j) => <p key={j} className="muted small">{j}</p>)}
              {selItem.config.source && (
                <div className="item-source">
                  <p className="small"><strong>{selItem.config.source.name}</strong><br /><span className="muted">{selItem.config.source.retailer} · code {selItem.config.source.code}</span></p>
                  <div className="wbw-actions">
                    {selItem.config.source.url && <button className="btn sm" onClick={() => api.openUrl(selItem.config.source!.url).catch(() => undefined)}><Icon name="link" size={14} /> View product</button>}
{(() => {
                      const src = selItem.config.source!;
                      const notIn = basket?.placedOnly.find((p) => (src.catalogueId > 0 && p.catalogueId === src.catalogueId) || (!!src.shopKey && p.shopKey === src.shopKey));
                      const line = basket?.items.find((i) => src.catalogueId > 0 && i.productId === src.catalogueId);
                      if (!basket) return null;
                      if (notIn) {
                        return (
                          <button className="btn sm primary" title="Adds it to this project's basket and total (as many as are placed in the room)" onClick={async () => {
                            try { await addPlacedToBasket(project.id, notIn); setLibVersion((v) => v + 1); toast(`Added ${src.name} to the basket`); }
                            catch (e) { toast(errorText(e)); }
                          }}><Icon name="cart" size={14} /> Add to Basket{notIn.count > 1 ? ` (${notIn.count})` : ""}</button>
                        );
                      }
                      return <span className="badge ok" title="It is in this project's basket, so it's in the project total"><Icon name="check" size={12} /> In the basket{line ? ` (${line.quantity})` : ""}</span>;
                    })()}
                  </div>
                </div>
              )}
              <p className="muted small">Drag it in the 3D room to move it. It snaps against walls and next to other units.</p>
              <div className="wbw-actions">
                <button className="btn sm" onClick={() => setDialog({ kind: "configure", config: selItem.config, editing: selItem })}><Icon name="edit" size={14} /> Size and colour…</button>
                <button className="btn sm" onClick={() => onTurnItem(selItem.id, 90)} title="Turn a quarter to the left">↺ Turn</button>
                <button className="btn sm" onClick={() => onTurnItem(selItem.id, -90)} title="Turn a quarter to the right">↻ Turn</button>
              </div>
              <div className="wbw-actions">
                <button className="btn sm" onClick={() => void startPlacing(selItem.config, false)}>Add another like this</button>
                <button className="btn sm danger" onClick={() => setDialog({ kind: "removeItem", item: selItem })}><Icon name="trash" size={14} /> Remove</button>
              </div>
            </section>
          )}
          {panelTab === "products" && (
            <section className="d-card">
              <ProductLibrary defaults={defaults} roomType={project.roomType} version={libVersion}
                onShop={() => setDialog({ kind: "shop" })}
                onSurface={(p) => {
                  if (p.category === "Wall panels") { setViewKind("3d"); setPanelPlacing(p); }
                  else setDialog({ kind: "surface", product: p });
                }}
                onOpen={(c) => setDialog({ kind: "configure", config: c.source ? c : rememberedConfig(c) })}
                onDragStart={(c) => void startPlacing(rememberedConfig(c), true)}
                onDragEnd={() => setPlacing((p) => (p?.fromDrag ? null : p))} />
            </section>
          )}
          {panelTab === "room" && <>
          {selPanel && view && (
            <PanelAreaEditor projectId={project.id} view={view} area={selPanel} product={panelProducts.find((p) => productFinishKey(p.shopKey) === selPanel.key)}
              apply={apply} onClose={() => setSelected(null)}
              onRemove={async () => { if (await apply({ edit: "removePanels", id: selPanel.id }, "Removed wall panels")) setSelected(null); }} />
          )}
          {selOpening && (
            <OpeningPanel projectId={project.id} room={room} opening={selOpening} apply={apply} onView={setView}
              onRemove={() => setDialog({ kind: "remove", opening: selOpening })} onClose={() => setSelected(null)} />
          )}
          {selWall && (
            <section className="d-card sel-card">
              <button className="icon-btn close-sel" onClick={() => setSelected(null)} aria-label="Close"><Icon name="close" size={16} /></button>
              {selWall && (
                <>
                  <h3>Wall {selWall.label}</h3>
                  <p className="muted">{mmText(selWall.lengthMm)} long</p>
                  <div className="wbw-actions">
                    <button className="btn sm" onClick={() => setDialog({ kind: "opening", wall: selWall.index, type: "door" })}><Icon name="plus" size={14} /> Door on this wall</button>
                    <button className="btn sm" onClick={() => setDialog({ kind: "opening", wall: selWall.index, type: "window" })}><Icon name="plus" size={14} /> Window on this wall</button>
                  </div>
                  <p className="small muted">Finish of this wall only</p>
                  <FinishPicker surface="wall" roomType={project.roomType} value={selWall.finish}
                    onPick={(k) => apply({ edit: "setFinish", target: `wall:${selWall.index}`, key: k }, `Wall ${selWall.label} changed`)} />
                  <p className="small muted">Band on this wall only</p>
                  <WallBandPicker key={`band-${selWall.index}`} target={`wall:${selWall.index}`} band={selWall.band} ceilingMm={room.ceilingMm} roomType={project.roomType}
                    apply={apply} label={`Wall ${selWall.label}`} />
                </>
              )}
            </section>
          )}

          <section className="d-card">
            <h3>Room size</h3>
            <SizeFields key={`size-${resetKey}`} outline={room.recipe.outline} room={room} onChange={(o) => apply({ edit: "setOutline", outline: o })} />
            <LengthInput key={`ceil-${resetKey}`} label="Ceiling height" value={room.ceilingMm} onCommit={(v) => v && v !== room.ceilingMm && apply({ edit: "setCeiling", mm: v })} />
            <p className="muted small">Floor area {room.areaM2.toFixed(2)} m²</p>
            {room.notes.map((n, i) => <p key={i} className="notice small">{n}</p>)}
            <button className="link small" onClick={() => setDialog({ kind: "restart" })}>Start again with a different shape…</button>
          </section>

          <section className="d-card">
            <h3>Ceiling</h3>
            <p className="muted small">Shown in final pictures and proposals. A real paint can be chosen from Add to Room → Paint; Smart Paint then works out how much.</p>
            <div className="chips">
              {CEILINGS.map(([k, label]) => (
                <button key={k} className={`chip ${(room.ceilingFinish || "paint.ceiling-white") === k ? "on" : ""}`} onClick={() => void apply({ edit: "setFinish", target: "ceiling", key: k }, `Ceiling: ${label}`)}>{label}</button>
              ))}
              {room.ceilingFinish?.startsWith("shop:") && <span className="chip on">{productNames[room.ceilingFinish] ?? "A real paint"}</span>}
            </div>
            <label className="small ceil-light">Ceiling lights
              <select className="input" value={room.ceilingLight?.key ?? ""} onChange={(e) => void apply({ edit: "setCeilingLight", key: e.target.value, count: room.ceilingLight?.count ?? 1 }, e.target.value ? "Ceiling light chosen" : "Plain downlights")}>
                <option value="">Plain recessed downlights (not a product)</option>
                {(project.roomType === "bathroom" ? [...lightProducts].sort((a, b) => Number(!/IP4[4-9]|IP[56]/.test(a.spec?.options?.lightIp ?? "")) - Number(!/IP4[4-9]|IP[56]/.test(b.spec?.options?.lightIp ?? ""))) : lightProducts).map((p) => (
                  <option key={p.shopKey} value={`shop:${p.shopKey}`}>{p.name} · {p.retailer} · {p.pricePence ? money(p.pricePence) : "no price"}{p.spec?.options?.lightIp === "IP44" ? " · IP44" : ""}</option>
                ))}
              </select>
            </label>
            {room.ceilingLight && (
              <div className="ceil-light-row">
                <label className="small">How many
                  <select className="input sm" value={room.ceilingLight.count} onChange={(e) => void apply({ edit: "setCeilingLight", key: room.ceilingLight!.key, count: Number(e.target.value) }, `${e.target.value} ceiling light(s)`)}>
                    {[1, 2, 3, 4, 6].map((n) => <option key={n} value={n}>{n}</option>)}
                  </select>
                </label>
                <span className="muted small">{room.ceilingLight.widthMm ? `${room.ceilingLight.widthMm} mm across, ` : "Size not given by the retailer, "}{room.ceilingLight.heightMm} mm deep · spread evenly over the ceiling · in the materials list.</span>
                {!room.ceilingLight.bathroomOk && project.roomType === "bathroom" && <span className="warn-text small">Not rated for bathrooms: choose an IP44 light.</span>}
              </div>
            )}
          </section>
          <section className="d-card">
            <h3>Materials and quantities</h3>
            <MaterialsPanel projectId={project.id} version={view?.savedAt} coats={room.paintCoats || 2} onCoats={(n) => void apply({ edit: "setPaintCoats", coats: n }, `${n} coat${n === 1 ? "" : "s"} of paint`)} />
          </section>

          <section className="d-card">
            <h3>Doors and windows</h3>
            <OpeningList room={room} selected={selOpening?.label} onSelect={(o) => setSelected({ kind: "opening", label: o.label })}
              onEdit={(o) => setSelected({ kind: "opening", label: o.label })} onRemove={(o) => setDialog({ kind: "remove", opening: o })} />
            <div className="wbw-actions">
              <button className="btn sm" onClick={() => setDialog({ kind: "opening", type: "door" })}><Icon name="plus" size={14} /> Door</button>
              <button className="btn sm" onClick={() => setDialog({ kind: "opening", type: "window" })}><Icon name="plus" size={14} /> Window</button>
            </div>
          </section>

          <section className="d-card">
            <h3>Floor</h3>
            <FinishPicker surface="floor" roomType={project.roomType} value={room.floorFinish}
              onPick={(k) => apply({ edit: "setFinish", target: "floor", key: k }, "Floor changed")} />
          </section>
          <section className="d-card">
            <h3>Walls</h3>
            <p className="muted small">For every wall. To change one wall, click it in the 3D room.</p>
            <FinishPicker surface="wall" roomType={project.roomType} value={room.wallFinish}
              onPick={(k) => apply({ edit: "setFinish", target: "walls", key: k }, "Walls changed")} />
          </section>
          <section className="d-card">
            <h3>Tiled band</h3>
            <p className="muted small">For every wall. To change one wall, click it in the 3D room.</p>
            <WallBandPicker target="walls" band={room.wallBand} ceilingMm={room.ceilingMm} roomType={project.roomType} apply={apply} label="Walls" />
          </section>

          <section className="d-card">
            <h3>Plan</h3>
            <PlanPreview room={room} items={view.items} height={180} showLengths={false}
              selectedWall={selWall?.index ?? null} selectedOpening={selOpening?.label ?? null}
              onWallClick={(i) => setSelected({ kind: "wall", index: i })} />
            <p className="muted small">Click a wall here or in the 3D view to select it. To change the shape (type lengths, drag corners, add or remove corners), choose <strong>Plan</strong> at the top.</p>
          </section>
          </>}
        </aside>
        <section className="d-view">
          {panelPlacing && (
            <div className="panel-placing">
              <span><strong>Placing {panelPlacing.name}.</strong> Click a wall where a panel should go: each click adds one panel, next to the corner or the panels already there.</span>
              <button className="btn sm" onClick={() => setDialog({ kind: "surface", product: panelPlacing })}>More ways…</button>
              <button className="btn sm primary" onClick={() => setPanelPlacing(null)}>Done</button>
            </div>
          )}
          {smoothnessOn() && viewKind === "3d" && <SmoothnessReadout />}
          {viewKind === "plan" && room.walls.length >= 3 ? (
            <PlanEditor room={room} items={view.items} selected={selected} onSelect={setSelected} apply={apply} onDragOpening={onDragOpening} onMoveItem={onMoveItem} />
          ) : view.scene ? (
            <Viewport3D ref={vp} scene={view.scene} room={room} wallMode={wallMode} selected={selected} onPick={setSelected}
              navMode={navMode} quality={quality} onDragOpening={onDragOpening}
              items={view.items} itemPreview={itemPreview} placing={placing} onPlace={onPlace}
              onMoveItem={onMoveItem} onTurnItem={onTurnItem} onTurnPlacing={turnPlacing} onCancelPlacing={cancelPlacing}
              panelPlacing={!!panelPlacing} onPlacePanel={(wi, along) => void placePanel(wi, along)} />
          ) : (
            <div className="pad"><p className="problem">{room.problem ?? "The room can't be drawn yet."}</p></div>
          )}
          {viewKind === "3d" && <div className="d-hint muted small">
            {navMode === "turn" ? "Drag to turn the view" : "Drag to slide the view"} · scroll or pinch to zoom · click a wall, door or window to select it
            {selOpening ? " · drag the door or window (or its Move handle) to move it" : ""}
          </div>}
        </section>
      </div>
      {dialogs()}
    </div>
  );
}

function OpeningList({ room, selected, onSelect, onEdit, onRemove }: {
  room: RoomView; selected?: string; onSelect?: (o: OpeningView) => void; onEdit: (o: OpeningView) => void; onRemove: (o: OpeningView) => void;
}) {
  if (room.openings.length === 0) return <p className="muted small">None yet.</p>;
  return (
    <ul className="olist">
      {room.openings.map((o) => (
        <li key={o.label} className={`${selected === o.label ? "on" : ""} ${o.problem ? "bad" : ""}`}>
          <button className="link olabel" onClick={() => (onSelect ? onSelect(o) : onEdit(o))}>
            <strong>{o.label}</strong> {o.name}
            <span className="muted small"> · wall {room.walls[o.wall]?.label ?? "?"} · {mmText(o.widthMm)}</span>
          </button>
          {o.problem && <span className="problem small">{o.problem}</span>}
          <span className="spacer" />
          <button className="icon-btn" onClick={() => onEdit(o)} title="Change" aria-label={`Change ${o.label}`}><Icon name="edit" size={15} /></button>
          <button className="icon-btn" onClick={() => onRemove(o)} title="Remove" aria-label={`Remove ${o.label}`}><Icon name="trash" size={15} /></button>
        </li>
      ))}
    </ul>
  );
}

/** The room's measurements as the user entered them, editable in the same words. */
function SizeFields({ outline, room, onChange }: { outline: Outline; room: RoomView; onChange: (o: Outline) => void }) {
  if (outline.kind === "walls") {
    return (
      <div className="wbw-rows">
        {outline.walls.map((w, i) => (
          <div className="wbw-row" key={i}>
            <span className="wbw-letter">{room.walls[i]?.label ?? i + 1}</span>
            <LengthInput value={w.lengthMm} width={90} onCommit={(v) => {
              if (!v || v === w.lengthMm) return;
              onChange({ kind: "walls", walls: outline.walls.map((x, j) => (j === i ? { ...x, lengthMm: v } : x)) });
            }} />
            <span className="muted small">{w.cornerDeg === 90 ? "square corner" : `${w.cornerDeg}° corner`}</span>
          </div>
        ))}
      </div>
    );
  }
  const layout = findLayout(outline.kind);
  if (!layout) return null;
  const values = outline as unknown as Record<string, number>;
  return (
    <>
      {layout.fields.map((f) => (
        <LengthInput key={f.key} label={f.label} value={values[f.key]} onCommit={(v) => {
          if (!v || v === values[f.key]) return;
          onChange({ ...outline, [f.key]: v } as Outline);
        }} />
      ))}
    </>
  );
}

/** Final render: picks a size, renders the current 3D view at that size with progress and Cancel,
 * then shows the picture and saves it as a PNG. */
function FinalRender({ name, onClose, render }: {
  name: string; onClose: () => void;
  render: (w: number, h: number, samples: number, onProgress: (f: number) => void, cancelled: () => boolean, view: RenderView) => Promise<string | null>;
}) {
  const [size, setSize] = useState<"4k" | "hd">("4k");
  const [view, setView] = useState<RenderView>("eye");
  const [took, setTook] = useState<number | null>(null);
  const [progress, setProgress] = useState<number | null>(null);
  const [img, setImg] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState<string | null>(null);
  const cancel = useRef(false);
  const [w, h] = size === "4k" ? [3840, 2160] : [1920, 1080];
  async function go() {
    cancel.current = false;
    setImg(null); setError(null); setSaved(null); setProgress(0); setTook(null);
    const t0 = performance.now();
    try {
      const url = await render(w, h, 16, setProgress, () => cancel.current, view);
      if (url) { setImg(url); setTook((performance.now() - t0) / 1000); }
    } catch (e) {
      setError(`The picture couldn't be made at this size on this computer (${errorText(e)}). Try Full HD.`);
    } finally { setProgress(null); }
  }
  return (
    <Modal title="Final render" onClose={() => { cancel.current = true; onClose(); }} wide>
      <div className="form">
        <p className="small">Makes a finished picture of the room, drawn at the full size (not enlarged): every wall standing, soft shadows from the daylight and the ceiling light, shading in the corners and under units, real reflections in mirrors, the ceiling with its downlights, and smooth edges from 16 passes. It can take a minute or two; the designer isn't changed.</p>
        <div className="seg" role="radiogroup" aria-label="View">
          {([["eye", "Eye level (best corner)"], ["eye2", "Eye level (other corner)"], ["eye3", "Eye level (third corner)"], ["eye4", "Eye level (fourth corner)"], ["doorway", "From the doorway"], ["overview", "Overview from above"], ["plan", "Plan from above"], ["current", "The view on screen"]] as [RenderView, string][]).map(([v, t]) => (
            <button key={v} role="radio" aria-checked={view === v} className={view === v ? "on" : ""} onClick={() => setView(v)} disabled={progress !== null}>{t}</button>
          ))}
        </div>
        <div className="seg" role="radiogroup" aria-label="Picture size">
          <button role="radio" aria-checked={size === "4k"} className={size === "4k" ? "on" : ""} onClick={() => setSize("4k")} disabled={progress !== null}>4K (3840 × 2160)</button>
          <button role="radio" aria-checked={size === "hd"} className={size === "hd" ? "on" : ""} onClick={() => setSize("hd")} disabled={progress !== null}>Full HD (1920 × 1080)</button>
        </div>
        {progress !== null ? (
          <div className="render-progress">
            <progress value={progress} max={1} />
            <span className="small">{Math.round(progress * 100)}%</span>
            <button className="btn sm" onClick={() => { cancel.current = true; }}>Cancel</button>
          </div>
        ) : <button className="btn primary" onClick={go}>{img ? "Render again" : "Render"}</button>}
        {error && <p className="problem small">{error}</p>}
        {img && (
          <>
            <img src={img} alt="Final render of the room" className="render-result" />
            <div className="wbw-actions">
              <button className="btn primary" onClick={async () => { try { const p = await api.saveRender(img, name); if (p) setSaved(p); } catch (e) { setError(errorText(e)); } }}>Save picture…</button>
              {took != null && <span className="small muted">{w} × {h} · {took < 90 ? `${Math.round(took)} s` : `${(took / 60).toFixed(1)} min`}</span>}
              {saved && <span className="small ok">Saved to {saved}</span>}
            </div>
          </>
        )}
      </div>
    </Modal>
  );
}

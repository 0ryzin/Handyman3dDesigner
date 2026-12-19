import { useCallback, useEffect, useRef, useState } from "react";
import { api, AppInfo, errorText, Project } from "./api";
import { Splash } from "./components/Splash";
import { Tutorial } from "./components/Tutorial";
import { Logo } from "./components/Logo";
import { Icon } from "./components/Icon";
import { ProjectsScreen } from "./screens/Projects";
import { CustomersScreen } from "./screens/Customers";
import { CatalogueScreen } from "./screens/CatalogueScreen";
import { AboutScreen } from "./screens/About";
import { BusinessScreen } from "./screens/BusinessScreen";
import { SettingsScreen } from "./screens/SettingsScreen";
import { SmartCheckStatus } from "./components/SmartCheckStatus";
import { ProjectScreen } from "./screens/ProjectScreen";
import { ToastProvider } from "./components/Toast";
import { ShopScreen } from "./screens/ShopScreen";
import type { ProductConfig } from "./api";
import { productFinishKeys, registerProductFinishes, setUserTexture } from "./design/finishes";
import { setRealWorktops } from "./design/products";

type View = "projects" | "customers" | "shop" | "catalogue" | "business" | "settings" | "about";

const NAV: { id: View; label: string; icon: string }[] = [
  { id: "projects", label: "Projects", icon: "projects" },
  { id: "customers", label: "Customers", icon: "customers" },
  { id: "shop", label: "Shop", icon: "shop" },
  { id: "catalogue", label: "Catalogue", icon: "catalogue" },
  { id: "business", label: "Your business", icon: "business" },
  { id: "settings", label: "Settings", icon: "settings" },
  { id: "about", label: "Help & about", icon: "about" },
];

export default function App() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [bootError, setBootError] = useState<string | null>(null);
  const [splash, setSplash] = useState<"show" | "leaving" | "gone">("show");
  const [view, setView] = useState<View>("projects");
  const [openProject, setOpenProject] = useState<Project | null>(null);
  const [pending, setPending] = useState<ProductConfig | null>(null);

  const skipSplash = useRef<(() => void) | null>(null);
  useEffect(() => {
    const k = () => skipSplash.current?.();
    window.addEventListener("keydown", k);
    return () => window.removeEventListener("keydown", k);
  }, []);
  const [step, setStep] = useState<{ text: string; progress: number }>({ text: "Starting…", progress: 0.05 });
  useEffect(() => {
    let alive = true;
    const started = performance.now();
    const at = (text: string, progress: number) => alive && setStep({ text, progress });
    (async () => {
      try {
        at("Opening your saved work…", 0.2);
        const i = await api.appInfo();
        at("Loading your projects and customers…", 0.45);
        await api.listProjects();
        at("Loading the product library…", 0.7);
        const [, lib] = await Promise.all([api.catalogueFacets(), api.productLibrary()]);
        // Real floor and wall products become finishes the room can use.
        registerProductFinishes(lib.filter((p) => p.spec?.surface).map((p) => ({ ...p, spec: p.spec })));
        // The user's own texture images for products (replacing the drawn pattern).
        try {
          const mine = await api.textureList();
          await Promise.all(mine.map(async (t) => {
            const p = lib.find((x) => x.shopKey === t.productKey);
            if (!p) return;
            const url = await api.productImage(t.file);
            if (url) await setUserTexture(productFinishKeys(p.shopKey, p.retailer, p.code), url, t.widthMm, t.heightMm);
          }));
        } catch { /* drawn patterns are used */ }
        // Retailer worktops can be put on the base units' worktops.
        setRealWorktops(lib.filter((p) => p.kind === "worktop" && p.config && p.config.worktopFinish.startsWith("worktop.p.")).map((p) => ({ key: p.shopKey, name: p.name, retailer: p.retailer, code: p.code, config: p.config! })));
        at("Ready", 1);
        if (!alive) return;
        setInfo(i);
        // Shown for at least 2.5 seconds in all, so it doesn't just flash; never longer than start-up needs beyond that.
        // A click or a key skips the rest of the wait once everything has loaded.
        const wait = Math.max(0, 2500 - (performance.now() - started));
        let left = false;
        const go = () => {
          if (!alive || left) return;
          left = true;
          setSplash("leaving");
          setTimeout(() => alive && setSplash("gone"), 450);
          api.appReady().catch(() => undefined);
        };
        skipSplash.current = go;
        setTimeout(go, wait);
      } catch (e) {
        if (alive) setBootError(`Handyman 3D Designer could not start: ${errorText(e)}`);
      }
    })();
    return () => { alive = false; };
  }, []);

  const open = useCallback(async (p: Project) => {
    try { setOpenProject(await api.openProject(p.id)); } catch { setOpenProject(p); }
  }, []);

  return (
    <ToastProvider>
      {info && (
        <div className="shell">
          <nav className="rail">
            <div className="rail-brand" title="Handyman 3D Designer"><Logo size={36} /></div>
            {NAV.map((n) => (
              <button key={n.id}
                className={`rail-item ${view === n.id && !openProject ? "active" : ""}`}
                onClick={() => { setOpenProject(null); setView(n.id); }}>
                <Icon name={n.icon} size={22} />
                <span>{n.label}</span>
              </button>
            ))}
            <div className="rail-foot" title={`${info.name} ${info.version}`}>
              <span className="build-tag">DEV</span>
            </div>
          </nav>
          <main className="content">
            {!openProject && <SmartCheckStatus />}
            {openProject ? (
              <ProjectScreen project={openProject} onBack={() => setOpenProject(null)} pending={pending} onPendingUsed={() => setPending(null)}
                onChanged={setOpenProject} onDeleted={() => setOpenProject(null)} />
            ) : view === "projects" ? (
              <ProjectsScreen onOpen={open} />
            ) : view === "customers" ? (
              <CustomersScreen onOpenProject={open} />
            ) : view === "shop" ? (
              <ShopScreen onPlace={(p, c) => { setPending(c); void open(p); }} />
            ) : view === "catalogue" ? (
              <CatalogueScreen />
            ) : view === "business" ? (
              <BusinessScreen />
            ) : view === "settings" ? (
              <SettingsScreen />
            ) : (
              <AboutScreen info={info} />
            )}
          </main>
        </div>
      )}
      {splash === "gone" && !bootError && <Tutorial />}
      {splash !== "gone" && <Splash leaving={splash === "leaving"} error={bootError} step={step.text} progress={step.progress} onSkip={() => skipSplash.current?.()} />}
    </ToastProvider>
  );
}

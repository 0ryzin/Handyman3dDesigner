import { useCallback, useEffect, useState } from "react";
import { api, AppInfo, errorText, Project } from "./api";
import { Splash } from "./components/Splash";
import { Logo } from "./components/Logo";
import { Icon } from "./components/Icon";
import { ProjectsScreen } from "./screens/Projects";
import { CustomersScreen } from "./screens/Customers";
import { CatalogueScreen } from "./screens/CatalogueScreen";
import { AboutScreen } from "./screens/About";
import { ProjectScreen } from "./screens/ProjectScreen";
import { ToastProvider } from "./components/Toast";
import { ShopScreen } from "./screens/ShopScreen";
import { CaptureDialog, LinkDialog } from "./components/CaptureDialog";
import { listen } from "@tauri-apps/api/event";
import type { Captured } from "./api";

type View = "projects" | "customers" | "shop" | "catalogue" | "about";

const NAV: { id: View; label: string; icon: string }[] = [
  { id: "projects", label: "Projects", icon: "projects" },
  { id: "customers", label: "Customers", icon: "customers" },
  { id: "shop", label: "Shop", icon: "shop" },
  { id: "catalogue", label: "Catalogue", icon: "catalogue" },
  { id: "about", label: "About", icon: "about" },
];

export default function App() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [bootError, setBootError] = useState<string | null>(null);
  const [splash, setSplash] = useState<"show" | "leaving" | "gone">("show");
  const [view, setView] = useState<View>("projects");
  const [openProject, setOpenProject] = useState<Project | null>(null);
  const [captured, setCaptured] = useState<Captured | null>(null);

  // A page chosen in the Shop window ("Add this product…" or "Use this page for a category").
  useEffect(() => {
    let off: (() => void) | undefined;
    let alive = true;
    listen<Captured>("shop-captured", (e) => setCaptured(e.payload))
      .then((f) => { if (alive) off = f; else f(); })
      .catch(() => undefined);
    return () => { alive = false; off?.(); };
  }, []);

  useEffect(() => {
    let alive = true;
    (async () => {
      try {
        const [i] = await Promise.all([api.appInfo(), api.listProjects(), api.catalogueFacets()]);
        if (!alive) return;
        setInfo(i);
        setSplash("leaving");
        setTimeout(() => alive && setSplash("gone"), 350);
        api.appReady().catch(() => undefined);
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
            {openProject ? (
              <ProjectScreen project={openProject} onBack={() => setOpenProject(null)}
                onChanged={setOpenProject} onDeleted={() => setOpenProject(null)} />
            ) : view === "projects" ? (
              <ProjectsScreen onOpen={open} />
            ) : view === "customers" ? (
              <CustomersScreen onOpenProject={open} />
            ) : view === "shop" ? (
              <ShopScreen onOpenCatalogue={() => setView("catalogue")} />
            ) : view === "catalogue" ? (
              <CatalogueScreen />
            ) : (
              <AboutScreen info={info} />
            )}
          </main>
        </div>
      )}
      {captured && (captured.kind === "link"
        ? <LinkDialog captured={captured} onClose={() => setCaptured(null)} />
        : <CaptureDialog key={captured.url + captured.text.length} captured={captured} onClose={() => setCaptured(null)} />)}
      {splash !== "gone" && <Splash leaving={splash === "leaving"} error={bootError} />}
    </ToastProvider>
  );
}

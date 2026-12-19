import { CatalogueBrowser } from "../components/CatalogueBrowser";

export function CatalogueScreen() {
  return (
    <div className="page page-fill">
      <header className="page-head">
        <div>
          <h1>Catalogue</h1>
          <p className="muted">Products from B&amp;Q, Howdens, IKEA and Wickes, entered or imported by you. Prices are as you recorded them, not live prices.</p>
        </div>
      </header>
      <CatalogueBrowser />
    </div>
  );
}

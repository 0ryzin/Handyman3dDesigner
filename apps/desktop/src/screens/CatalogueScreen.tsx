import { CatalogueBrowser } from "../components/CatalogueBrowser";

export function CatalogueScreen() {
  return (
    <div className="page page-fill">
      <header className="page-head">
        <div>
          <h1>Catalogue</h1>
          <p className="muted">Browse products by retailer and category. This build contains a small set of sample products for testing.</p>
        </div>
      </header>
      <CatalogueBrowser />
    </div>
  );
}

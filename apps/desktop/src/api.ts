import { invoke } from "@tauri-apps/api/core";

export type RoomType = "kitchen" | "bathroom" | "bedroom" | "utility" | "other";

export interface EngineCheck {
  widthMm: number;
  depthMm: number;
  walls: number;
  floorAreaM2: number;
  volumeM3: number;
}

export interface AppInfo {
  name: string;
  version: string;
  buildLabel: string;
  dataPath: string;
  engine: { Ok: EngineCheck } | { Err: string };
}

export interface Customer {
  id: number;
  name: string;
  phone: string;
  email: string;
  address: string;
  notes: string;
  projectCount: number;
  updatedAt: number;
}

export interface CustomerInput {
  id?: number | null;
  name: string;
  phone: string;
  email: string;
  address: string;
  notes: string;
}

/** The handyman business's own details, shown on customer proposals. */
export interface BusinessProfile { tradingName: string; logo: string; contactName: string; address: string; phone: string; email: string; website: string; notes: string }
export const EMPTY_BUSINESS: BusinessProfile = { tradingName: "", logo: "", contactName: "", address: "", phone: "", email: "", website: "", notes: "" };

export interface Project {
  id: number;
  /** null for a one-off job whose contact details belong to the project */
  customerId: number | null;
  isOneOff: boolean;
  customerName: string;
  customerPhone: string;
  customerEmail: string;
  customerAddress: string;
  name: string;
  roomType: RoomType;
  createdAt: number;
  updatedAt: number;
  lastOpenedAt: number | null;
}

export interface ContactInput {
  name: string;
  phone: string;
  email: string;
  address: string;
}

export interface Facet {
  retailer: string;
  category: string;
  /** a room id, or "" for products that suit any room */
  room: string;
  count: number;
}

export type RoomId = "kitchen" | "bathroom" | "bedroom" | "utility" | "flooring" | "general";
export interface RoomInfo { id: RoomId; label: string; categories: string[] }

export interface Supplier {
  name: string;
  hosts: string[];
  aliases: string[];
  kind: "retailer" | "manufacturer" | "other";
  builtin: boolean;
  website: string;
  showPictures: boolean;
}

export interface CategoryLink { retailer: string; room: string; category: string; url: string; addedBy: "builtin" | "user"; addedOn: string }
/** A page the user chose in the Shop window. */
export interface Captured { kind: "product" | "link"; url: string; title: string; jsonLd: string[]; meta: Record<string, string>; text: string }
export interface SourceRef { catalogueId: number; name: string; retailer: string; code: string; url: string; imageUrl: string; shopKey?: string }
export interface Compatibility {
  status: "generated" | "needs-sizes" | "catalogue-only";
  message: string;
  config: ProductConfig | null;
  notes: string[];
}

export interface PricePoint { pricePence: number; recordedOn: string; note: string }

export interface Product {
  id: number;
  retailer: string;
  category: string;
  name: string;
  code: string;
  description: string;
  widthMm: number;
  heightMm: number;
  depthMm: number;
  pricePence: number;
  currency: string;
  imageFile: string;
  productUrl: string;
  colour: string;
  finish: string;
  lastVerified: string;
  modelRef: string;
  roomTypes: RoomId[];
  source: string;
  createdAt: number;
  updatedAt: number;
  material: string;
  verification: "verified" | "needs_checking";
  imageRights: "" | "own" | "licensed";
  sourceNote: string;
  flags: string[];
  priceAgeDays: number | null;
  recheckDue: boolean;
  imageUrl: string;
  availability: string;
  spec: ProductSpec | null;
  shopKey: string;
}

/** What the product form sends. `price` is text as typed (e.g. "129.99"). */
export interface ProductInput {
  id?: number | null;
  retailer: string;
  category: string;
  name: string;
  code: string;
  description: string;
  widthMm: number;
  heightMm: number;
  depthMm: number;
  price: string;
  imageFile: string;
  productUrl: string;
  colour: string;
  finish: string;
  lastVerified: string;
  modelRef: string;
  roomTypes: RoomId[];
  material: string;
  verification: string;
  imageRights: string;
  source: string;
  sourceNote: string;
  currency: string;
  imageUrl?: string;
  availability?: string;
}

export interface ProductQuery {
  retailer: string | null;
  category: string | null;
  query: string;
  sort: string;
  roomType: string | null;
  includeShared: boolean;
  verification: string | null;
}

export type FieldState = "found" | "guessed" | "missing";
export interface DupInfo { kind: "same-code" | "same-link" | "variant"; productId: number | null; name: string; code: string; message: string }
export interface Candidate {
  key: number;
  input: ProductInput;
  fieldStatus: Record<string, FieldState>;
  notes: string[];
  errors: string[];
  duplicate: DupInfo | null;
  row: number | null;
  raw: string;
}
export interface Extracted { candidates: Candidate[]; ignored: string[] }
export interface CommitReport { created: number; updated: number; skippedExisting: number; failed: RowIssue[] }

export interface BasketItem {
  id: number;
  projectId: number;
  productId: number | null;
  retailer: string;
  name: string;
  code: string;
  productUrl: string;
  imageFile: string;
  widthMm: number;
  heightMm: number;
  depthMm: number;
  unitPricePence: number;
  currency: string;
  priceVerified: string;
  quantity: number;
  lineTotalPence: number;
  priceChanged: boolean;
  currentPricePence: number | null;
  /** Marked as already bought or supplied (still part of the project's cost). */
  supplied: boolean;
  /** "checked" on the retailer's page, "entered" by hand, "unconfirmed", or "none" (no price). */
  priceStatus: "checked" | "entered" | "unconfirmed" | "none";
  category: string;
  /** How many of this product are placed in the room. */
  placed: number;
  /** A floor or wall material whose quantity follows the room. */
  followsRoom: boolean;
  /** "product", "labour" or "manual" (typed in by hand). */
  kind: "product" | "labour" | "manual";
}

/** A product placed in the room that isn't in the basket (not in the total). */
export interface PlacedOnly { catalogueId: number; shopKey: string; name: string; retailer: string; code: string; count: number; pricePence: number }

export interface Basket {
  items: BasketItem[];
  itemCount: number;
  totalPence: number;
  toBuyPence: number;
  checkedPence: number;
  enteredPence: number;
  unconfirmedPence: number;
  unpricedLines: number;
  placedOnly: PlacedOnly[];
  labourPence: number;
  materialsPence: number;
}

/** Fired after anything changes a project's basket (or what is placed in its room), so the
 * running total can update straight away wherever the change was made. */
export const BASKET_CHANGED = "h3d-basket-changed";
function changed<T>(p: Promise<T>): Promise<T> {
  return p.then((v) => { window.dispatchEvent(new Event(BASKET_CHANGED)); return v; });
}

export interface ImportField { key: string; label: string; required: boolean }
export interface ImportPreview {
  headers: string[];
  sampleRows: string[][];
  rowCount: number;
  mapping: Record<string, number | null>;
  fields: ImportField[];
}
export interface ImportOptions {
  mapping: Record<string, number | null>;
  defaultRetailer: string;
  unit: "mm" | "cm" | "m";
}
export interface RowIssue { row: number; message: string }
export interface PickedFile { path: string; name: string }

export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
  perfInfo: () => invoke<{ lastBuildMs: number }>("perf_info"),
  smartcheckStatus: () => invoke<RetailerChecks[]>("smartcheck_status"),
  smartcheckManual: (key: string, price: string) => invoke<ShopEntry>("smartcheck_manual", { key, price }),
  smartcheckHistory: (key: string) => invoke<CheckRow[]>("smartcheck_history", { key }),
  smartcheckOverdue: (retailer: string) => invoke<OverdueProduct[]>("smartcheck_overdue", { retailer }),
  smartcheckLastRun: () => invoke<string>("smartcheck_last_run"),
  tradeImportText: (text: string, account: string, includesVat: boolean, vatPercent: number) =>
    invoke<TradeImportReport>("trade_import_text", { text, account, includesVat, vatPercent }),
  tradeImportFile: (path: string, account: string, includesVat: boolean, vatPercent: number) =>
    invoke<TradeImportReport>("trade_import_file", { path, account, includesVat, vatPercent }),
  tradePreviewText: (text: string, account: string) => invoke<TradePreview>("trade_preview_text", { text, account }),
  tradePricesList: () => invoke<TradeRow[]>("trade_prices_list"),
  tradePriceRemove: (key: string, account: string) => invoke<void>("trade_price_remove", { key, account }),
  tradeAccounts: () => invoke<{ accounts: string[]; chosen: string }>("trade_accounts"),
  tradeUseAccount: (account: string, vatPercent: number) => invoke<number>("trade_use_account", { account, vatPercent }),
  howdensOpenWindow: () => invoke<void>("howdens_open_window"),
  tradePriceSet: (code: string, price: string, account: string, includesVat: boolean, vatPercent: number) =>
    invoke<TradeImportReport>("trade_price_set", { code, price, account, includesVat, vatPercent }),
  appReady: () => invoke<void>("app_ready"),
  listCustomers: (query = "") => invoke<Customer[]>("list_customers", { query }),
  saveCustomer: (customer: CustomerInput) => invoke<Customer>("save_customer", { customer }),
  deleteCustomer: (id: number) => invoke<void>("delete_customer", { id }),
  detachCustomerProjects: (customerId: number) =>
    invoke<number>("detach_customer_projects", { customerId }),
  listProjects: (query = "", sort = "recent") => invoke<Project[]>("list_projects", { query, sort }),
  /** Give either `customerId` (saved customer) or `contact` (one-off job). */
  createProject: (
    who: { customerId: number } | { contact: ContactInput },
    name: string,
    roomType: RoomType,
  ) =>
    invoke<Project>("create_project", {
      customerId: "customerId" in who ? who.customerId : null,
      contact: "contact" in who ? who.contact : null,
      name,
      roomType,
    }),
  openProject: (id: number) => invoke<Project>("open_project", { id }),
  renameProject: (id: number, name: string) => invoke<Project>("rename_project", { id, name }),
  deleteProject: (id: number) => invoke<void>("delete_project", { id }),
  /** customerId = null turns the project into a one-off job that keeps the customer's details. */
  reassignProject: (projectId: number, customerId: number | null) =>
    invoke<Project>("reassign_project", { projectId, customerId }),
  saveProjectAsCustomer: (projectId: number) =>
    invoke<Customer>("save_project_as_customer", { projectId }),
  catalogueFacets: () => invoke<Facet[]>("catalogue_facets"),
  listProducts: (query: ProductQuery) => invoke<Product[]>("list_products", { query }),
  saveProduct: (product: ProductInput) => invoke<Product>("save_product", { product }),
  deleteProduct: (id: number) => invoke<void>("delete_product", { id }),
  /** Opens a file chooser; resolves to the stored photo name, or null if cancelled. */
  pickPhoto: () => invoke<string | null>("pick_photo"),
  backupsList: () => invoke<{ name: string; bytes: number; modified: number }[]>("backups_list"),
  backupRestore: (name: string) => invoke<void>("backup_restore", { name }),
  smartcheckRunStatus: () => invoke<RunStatus>("smartcheck_run_status"),
  smartcheckChanges: () => invoke<SmartChange[]>("smartcheck_changes"),
  smartcheckMarkReviewed: (key: string) => invoke<RunStatus>("smartcheck_mark_reviewed", { key }),
  smartcheckSupport: () => invoke<SmartSupport[]>("smartcheck_support"),
  smartcheckCheckNow: () => invoke<void>("smartcheck_check_now"),
  kitchenFinishing: (projectId: number) => invoke<FinishingNeed[]>("kitchen_finishing", { projectId }),
  kitchenFinishingAdd: (projectId: number, key: string, quantity: number) => invoke<Basket>("kitchen_finishing_add", { projectId, key, quantity }),
  textureSet: (key: string, file: string, widthMm: number, heightMm: number, note: string) => invoke<void>("texture_set", { key, file, widthMm, heightMm, note }),
  textureRemove: (key: string) => invoke<void>("texture_remove", { key }),
  textureList: () => invoke<{ productKey: string; file: string; widthMm: number; heightMm: number; note: string; addedAt: string }[]>("texture_list"),
  productImage: (name: string) => invoke<string>("product_image", { name }),
  openUrl: (url: string) => invoke<void>("open_url", { url }),
  pickImportFile: () => invoke<PickedFile | null>("pick_import_file"),
  importPreview: (path: string) => invoke<ImportPreview>("import_preview", { path }),
  importCandidates: (path: string, options: ImportOptions) => invoke<Extracted>("import_candidates", { path, options }),
  extractUrls: (text: string, hint: string) => invoke<Extracted>("extract_urls", { text, hint }),
  extractPages: (text: string, hint: string) => invoke<Extracted>("extract_pages", { text, hint }),
  checkCandidates: (candidates: Candidate[]) => invoke<Candidate[]>("check_candidates", { candidates }),
  commitCandidates: (candidates: Candidate[], mode: "skip" | "update") =>
    invoke<CommitReport>("commit_candidates", { candidates, mode }),
  saveMasterTemplate: (format: "csv" | "xlsx") => invoke<string | null>("save_master_template", { format }),
  saveImportReport: (issues: RowIssue[]) => invoke<string | null>("save_import_report", { issues }),
  taxonomy: () => invoke<RoomInfo[]>("taxonomy"),
  listRetailers: () => invoke<Supplier[]>("list_retailers"),
  saveRetailer: (name: string, hosts: string, aliases: string, kind: string) =>
    invoke<Supplier>("save_retailer", { name, hosts, aliases, kind }),
  deleteRetailer: (name: string) => invoke<void>("delete_retailer", { name }),
  confirmProducts: (ids: number[], newPrice: string | null) => invoke<Product[]>("confirm_products", { ids, newPrice }),
  priceHistory: (productId: number) => invoke<PricePoint[]>("price_history", { productId }),
  recheckList: () => invoke<Product[]>("recheck_list"),
  productLibrary: () => invoke<LibraryProduct[]>("product_library"),
  shopList: () => invoke<ShopEntry[]>("shop_list"),
  shopGet: (key: string) => invoke<ShopEntry>("shop_get", { key }),
  shopAdd: (key: string) => invoke<Product>("shop_add", { key }),
  shopRead: (key: string) => invoke<ShopEntry>("shop_read", { key }),
  captureCandidate: (captured: Captured) => invoke<Candidate>("capture_candidate", { captured }),
  getProduct: (id: number) => invoke<Product>("get_product", { id }),
  catalogueCompat: (productId: number) => invoke<Compatibility>("catalogue_compat", { productId }),
  catalogueCompatAll: () => invoke<[number, Compatibility["status"], string][]>("catalogue_compat_all"),
  retailerLinks: () => invoke<CategoryLink[]>("retailer_links"),
  saveRetailerLink: (retailer: string, room: string, category: string, url: string) =>
    invoke<CategoryLink>("save_retailer_link", { retailer, room, category, url }),
  setRetailerPictures: (name: string, on: boolean) => invoke<void>("set_retailer_pictures", { name, on }),
  catalogueDuplicates: () => invoke<{ kind: string; products: Product[] }[]>("catalogue_duplicates"),
  /** Saves a final render (PNG data URL) where the owner chooses; null if they cancel. */
  saveRender: (dataUrl: string, name: string) => invoke<string | null>("save_render", { dataUrl, name }),
  getBasket: (projectId: number) => invoke<Basket>("get_basket", { projectId }),
  businessGet: () => invoke<BusinessProfile>("business_get"),
  businessSave: (profile: BusinessProfile) => invoke<BusinessProfile>("business_save", { profile }),
  addToBasket: (projectId: number, productId: number, quantity: number) =>
    changed(invoke<Basket>("add_to_basket", { projectId, productId, quantity })),
  setBasketQuantity: (itemId: number, quantity: number) =>
    changed(invoke<Basket>("set_basket_quantity", { itemId, quantity })),
  removeBasketItem: (itemId: number) => changed(invoke<Basket>("remove_basket_item", { itemId })),
  refreshBasketPrice: (itemId: number) => changed(invoke<Basket>("refresh_basket_price", { itemId })),
  clearBasket: (projectId: number) => changed(invoke<Basket>("clear_basket", { projectId })),
  /** Makes sure the basket holds at least `quantity` (never a second line). */
  basketEnsure: (projectId: number, productId: number, quantity: number) =>
    changed(invoke<Basket>("basket_ensure_quantity", { projectId, productId, quantity })),
  /** Adds a floor or wall material with the quantity the room needs; it then follows the room. */
  basketAddMaterial: (projectId: number, productId: number, quantity: number) => changed(invoke<Basket>("basket_add_material", { projectId, productId, quantity })),
  basketAddManual: (projectId: number, kind: "labour" | "manual", name: string, category: string, unitPence: number, quantity: number) =>
    changed(invoke<Basket>("basket_add_manual", { projectId, kind, name, category, unitPence, quantity })),
  setBasketSupplied: (itemId: number, supplied: boolean) => changed(invoke<Basket>("set_basket_supplied", { itemId, supplied })),
  setBasketPrice: (itemId: number, pence: number) => changed(invoke<Basket>("set_basket_price", { itemId, pence })),
  basketCount: (projectId: number) => invoke<number>("basket_count", { projectId }),
};


export const ROOM_TYPES: { id: RoomType; label: string; hint: string }[] = [
  { id: "kitchen", label: "Kitchen", hint: "Units, worktops, sinks, appliances" },
  { id: "bathroom", label: "Bathroom", hint: "Baths, showers, basins, toilets" },
  { id: "bedroom", label: "Bedroom", hint: "Wardrobes, beds, storage" },
  { id: "utility", label: "Utility room", hint: "Laundry, storage, sinks" },
  { id: "other", label: "Other", hint: "Any other room" },
];

export function roomLabel(t: RoomType): string {
  return ROOM_TYPES.find((r) => r.id === t)?.label ?? t;
}

export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "Something went wrong.";
}

export function money(pence: number): string {
  return new Intl.NumberFormat("en-GB", { style: "currency", currency: "GBP" }).format(pence / 100);
}

/** "600 W × 720 H × 560 D mm", leaving out sizes that were not entered. */
export function sizeText(p: { widthMm: number; heightMm: number; depthMm: number }): string {
  const parts = [
    p.widthMm ? `${p.widthMm} W` : "",
    p.heightMm ? `${p.heightMm} H` : "",
    p.depthMm ? `${p.depthMm} D` : "",
  ].filter(Boolean);
  return parts.length ? `${parts.join(" × ")} mm` : "Size not entered";
}

export function dateText(iso: string): string {
  if (!iso) return "not recorded";
  const [y, m, d] = iso.split("-").map(Number);
  return new Date(y, m - 1, d).toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });
}

export function ago(seconds: number | null): string {
  if (!seconds) return "never";
  const d = Date.now() / 1000 - seconds;
  if (d < 60) return "just now";
  if (d < 3600) return `${Math.floor(d / 60)} min ago`;
  if (d < 86400) return `${Math.floor(d / 3600)} h ago`;
  if (d < 86400 * 7) { const n = Math.floor(d / 86400); return `${n} day${n === 1 ? "" : "s"} ago`; }
  return new Date(seconds * 1000).toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });
}

// ---- Room design (see src-tauri/src/design.rs)

export type Outline =
  | { kind: "rectangle"; widthMm: number; depthMm: number }
  | { kind: "square"; sideMm: number }
  | { kind: "angledCorner"; widthMm: number; depthMm: number; cutBackMm: number; cutSideMm: number }
  | { kind: "lShape"; widthMm: number; depthMm: number; cutWidthMm: number; cutDepthMm: number }
  | { kind: "recess"; widthMm: number; depthMm: number; featureWidthMm: number; featureDepthMm: number; offsetMm: number }
  | { kind: "chimneyBreast"; widthMm: number; depthMm: number; featureWidthMm: number; featureDepthMm: number; offsetMm: number }
  | { kind: "walls"; walls: WallEntry[] };

export interface WallEntry { lengthMm: number; cornerDeg: number; cornerMeasured: boolean }

export interface RoomRecipe {
  name: string;
  roomType: string;
  outline: Outline;
  ceilingMm: number;
  wallThicknessMm: number;
}

export interface OpeningSpec {
  label: string;
  kind: "door" | "doubleDoor" | "window" | "fixedWindow" | "opening";
  wall: number;
  from: "centre" | "left" | "right";
  distanceMm: number;
  widthMm: number;
  heightMm: number;
  sillMm: number;
  hinge: "left" | "right";
  swing: "in" | "out";
  /** Door or window type (e.g. "sash", "tiltTurn", "glazed"); empty = the plain type. */
  style?: string;
  /** Panes ("3x2"), frame colour, glass, door colour. */
  options?: Record<string, string>;
}

export type ProductKind = "baseCabinet" | "wallCabinet" | "tallCabinet" | "drawerCabinet" | "sinkCabinet" | "ovenCabinet" | "worktop" | "hob" | "sink" | "fridge" | "hood"
  | "vanityUnit" | "toilet" | "basin" | "bath" | "showerTray" | "wardrobe" | "chestOfDrawers" | "bedsideTable" | "bed" | "shelving"
  | "mirror" | "mirrorCabinet" | "bathroomWallCabinet" | "tallBathroomCabinet" | "towelRail" | "radiator" | "accessory";
export interface ProductConfig {
  kind: ProductKind;
  widthMm: number;
  heightMm: number;
  depthMm: number;
  doorStyle: "shaker" | "slab";
  front: string;
  carcass: string;
  doors: number;
  drawers: number;
  handle: "bar" | "knob" | "cup" | "bow" | "jpull" | "none" | "separate";
  handleFinish: string;
  shelves: number;
  plinth: boolean;
  worktop: boolean;
  worktopFinish: string;
  elevationMm: number;
  applianceFinish: string;
  source?: SourceRef | null;
  /** "floor" or "wall". */
  mounting?: string;
  /** Vanity unit basin: "inset", "countertop" or "none". */
  basin?: string;
  /** Type within a kind (toilet, basin, bath, shower tray, chest). */
  style?: string;
  /** Ceramic or acrylic colour. */
  sanitary?: string;
  /** Tap shown: "", "none", "mixer" or "pillars". */
  tap?: string;
  /** The tap comes with the product (otherwise it's an extra). */
  tapIncluded?: boolean;
  /** Shower tray waste: "centre", "end" or "corner". */
  waste?: string;
  /** Further choices the product type offers (see productOptions), e.g. a shower's enclosure. */
  options?: Record<string, string>;
}

/** One choice in a product option group; `reason` explains why it can't be used here. */
export interface OptionChoice { value: string; label: string; available: boolean; reason: string }
/** A group of choices worked out by the app from the rest of the configuration. */
export interface OptionGroup { key: string; label: string; help: string; value: string; choices: OptionChoice[]; changed: string }
export interface ProductOptions { groups: OptionGroup[]; components: string[] }

/** The details a Shop product is built from, with how sure each one is. */
export interface ProductSpec {
  kind: string; mounting: string; basin: string; style: string; doors: number; drawers: number;
  doorStyle: string; handle: string; front: string; sanitary: string; includesWorktop: boolean;
  tap?: string; waste?: string;
  /** Floor and wall products: surfaces it goes on, and how it's drawn. */
  uses?: string[]; surface?: Record<string, unknown> | null;
  /** The product's own option values (e.g. a light's IP rating, a paint's coverage). */
  options?: Record<string, string>;
  status: Record<string, "verified" | "uncertain" | "missing">;
}
/** One product in the shared library (built-in products and My Catalogue, once each). */
export interface LibraryProduct {
  id: string; shopKey: string; catalogueId: number | null; name: string; retailer: string; code: string;
  room: string; category: string; kind: string; widthMm: number; heightMm: number; depthMm: number;
  pricePence: number; colour: string; imageUrl: string; imageFile: string; url: string;
  fit: Compatibility["status"] | "surface"; fitMessage: string; config: ProductConfig | null;
  spec: ProductSpec | null;
  /** Listed under this within its category (the same as in the Shop). */
  subcategory: string;
  /** Versions of one product share a family; `variantLabel` says what this version is. */
  family: string; variantLabel: string;
  /** When its price was last checked (yyyy-mm-dd), if known. */
  checkedOn: string;
}
/** A real product in the built-in catalogue (Shop). */
export interface ShopEntry {
  key: string; retailer: string; room: string; category: string; name: string; code: string; url: string;
  widthMm: number; heightMm: number; depthMm: number;
  /** Price seen on `checkedOn` (0 = not shown). */
  pricePence: number;
  colour: string; finish: string; material: string; summary: string; spec: ProductSpec; checkedOn: string; note: string;
  imageUrl: string; livePricePence: number; availability: string; readAt: number; readProblem: string;
  catalogueId: number | null;
  fit: Compatibility["status"] | "surface"; fitMessage: string; config: ProductConfig | null; fitNotes: string[];
  /** What comes with it, and what must be bought separately (from what the retailer states). */
  accessories: Accessory[];
  /** Versions of one product share a family; `variantLabel` says what this version is. */
  family: string; variantLabel: string;
  /** Listed under this within its category. */
  subcategory: string;
  priceStatus: PriceStatus;
  /** "verified" (maker's CAD), "specification" (retailer's sizes and options) or "approximation". */
  modelConfidence: "verified" | "specification" | "approximation";
  modelNote: string;
  /** Floors, walls, panels and worktops: "source-matched" (from the user's own image) or "approximate". */
  textureConfidence: "" | "verified" | "source-matched" | "approximate";
  textureNote: string;
}
export interface PriceStatus {
  status: "confirmed" | "outdated" | "unconfirmed"; checkedOn: string; source: string; vat: string; tradeAccount: string;
}
export interface CheckRow {
  productKey: string; retailer: string; checkedAt: string; status: "ok" | "changed" | "unavailable" | "missing" | "failed" | "manual";
  pricePence: number | null; previousPricePence: number | null; availability: string; source: string; method: string; message: string;
}
export interface OverdueProduct { key: string; name: string; code: string; retailer: string; lastChecked: string; url: string; automatic: boolean }
export interface TradeImportReport { matched: [string, string, number][]; unknown: string[]; noPrice: string[]; account: string; usedForQuotes: boolean }
export interface TradePreview { rows: { code: string; name: string; pricePence: number | null; currentPence: number | null }[]; vatHint: "including" | "excluding" | "" }
export interface TradeRow {
  productKey: string; code: string; name: string; account: string; pricePence: number; includesVat: boolean;
  vatPercent: number | null; checkedAt: string; source: string; status: "confirmed" | "outdated"; usedForQuotes: boolean;
}
export interface Accessory { part: string; status: "included" | "separate" | "notStated"; note: string }
export interface PlacedItem { id: string; config: ProductConfig; xMm: number; yMm: number; rotationDeg: number }
export interface ItemView extends PlacedItem { name: string; depthMm: number; corners: [number, number][]; problem: string | null; joins?: string[] }

export type Edit =
  | { edit: "createRoom"; recipe: RoomRecipe }
  | { edit: "setOutline"; outline: Outline }
  | { edit: "reshapeRoom"; points: [number, number][]; wallMap: (number | null)[] }
  | { edit: "setCeiling"; mm: number }
  | { edit: "setOpening"; opening: OpeningSpec }
  | { edit: "removeOpening"; label: string }
  | { edit: "setFinish"; target: string; key: string }
  | { edit: "setPaintCoats"; coats: number }
  | { edit: "setCeilingLight"; key: string; count: number }
  | { edit: "setWallBand"; target: string; key: string; heightMm: number }
  | { edit: "addItem"; item: PlacedItem }
  | { edit: "updateItem"; item: PlacedItem }
  | { edit: "removeItem"; id: string }
  | { edit: "setWorktop"; finish: string; options: Record<string, string> }
  | { edit: "setPanels"; area: PanelArea }
  | { edit: "removePanels"; id: string };
/** Wall panels on part of a wall: from/to along it (from its start corner) and bottom/top heights. */
export interface PanelArea { id: string; wall: number; key: string; fromMm: number; toMm: number; bottomMm: number; topMm: number; trimFinish?: string; fitChoices?: Record<string, string> }
/** Smart Fit: where placed wall panels meet, and the profile chosen for it. */
export interface FitJoin { kind: "straight" | "internalCorner" | "externalCorner" | "edge" | "top"; wall: number; atMm: number; toMm: number; bottomMm: number; topMm: number; areas: string[]; role: string; product: string | null; reason: string; suggested: string | null; alternatives: string[]; alternativeNames: string[]; overridden: boolean }

export interface WallView {
  index: number; label: string; id: number; lengthMm: number; thicknessMm: number;
  start: [number, number]; end: [number, number]; outward: [number, number]; finish: string;
  /** Tiles or panelling from the floor up to a height, with the wall finish above. */
  band: WallBand | null;
}
export interface WallBand { key: string; heightMm: number }
/** How current one retailer's product details are (ground work for Smart Check). */
export interface RetailerChecks {
  retailer: string; products: number; priced: number; current: number; due: number;
  refreshDays: number; oldestCheck: string; newestCheck: string; automatic: boolean; note: string;
}
export interface CeilingLightView {
  key: string; name: string; retailer: string; code: string; widthMm: number; heightMm: number;
  shape: string; style: string; colour: string; pricePence: number; count: number;
  positions: [number, number][]; bathroomOk: boolean;
}
export interface OpeningView extends OpeningSpec {
  id: number | null; name: string; span: [number, number] | null; problem: string | null;
  openDegrees: number; swingNote: string | null; fromLeftMm: number | null; fromRightMm: number | null;
}
export interface RoomView {
  name: string; recipe: RoomRecipe; walls: WallView[]; corners: [number, number][]; openings: OpeningView[];
  areaM2: number; perimeterMm: number; ceilingMm: number; floorFinish: string; wallFinish: string;
  wallBand: WallBand | null; panelAreas?: PanelArea[];
  /** The ceiling's finish (a library colour or texture, or a real paint). */
  ceilingFinish?: string;
  /** Coats of paint Smart Paint allows for. */
  paintCoats?: number;
  /** The real ceiling light chosen and where each goes; null: plain recessed downlights. */
  ceilingLight?: CeilingLightView | null;
  status: "ok" | "unsure" | "problem"; notes: string[]; problem: string | null;
}
export interface MaterialView { key: string; name: string; color: [number, number, number]; roughness: number; metalness: number; transmission: number }
export interface MeshView { id: string; material: number; positions: number[]; normals: number[]; uvs: number[]; indices: number[] }
export interface SceneView { materials: MaterialView[]; meshes: MeshView[]; camera: [[number, number, number], [number, number, number]] | null }
export interface DesignView { room: RoomView | null; items: ItemView[]; scene: SceneView | null; undo: string | null; redo: string | null; savedAt: number }
export interface MaterialPiece { place: string; wMm: number; hMm: number }
export interface MaterialBoard { wMm: number; hMm: number; cuts: [number, number, string][]; leftMm: number; reused: boolean }
export interface MaterialLine {
  key: string; name: string; retailer: string; code: string; kind: "floor" | "panels" | "tiles" | "trims" | "paint" | "lights";
  surfaces: string[]; areaM2: number; fullPieces: number; cutPieces: MaterialPiece[]; piecesToBuy: number;
  packs: number | null; buyQty: number; buyUnit: string; unitPricePence: number; totalPence: number;
  wasteM2: number; allowance: number; notes: string[]; boards: MaterialBoard[];
}
export interface OpeningType { kind: OpeningSpec["kind"]; name: string; widthMm: number; heightMm: number; sillMm: number }

export interface RunStatus { state: "waiting" | "checking" | "complete" | "offline" | "refused"; checked: number; total: number; changes: number; attention: number; message: string; finishedAt: string }
export interface SmartChange {
  productKey: string; name: string; retailer: string; code: string; status: "changed" | "missing" | "unavailable";
  previousPence: number | null; newPence: number | null; checkedAt: string; message: string; account: string; vat: string;
}
export interface SmartSupport { retailer: string; automatic: boolean; how: string }
export interface FinishingMatch { key: string; name: string; retailer: string; pricePence: number; quantity: number; why: string }
export interface FinishingNeed { role: string; label: string; detail: string; lengthMm: number; count: number; matches: FinishingMatch[] }
export interface TapChoice { key: string; name: string; retailer: string; pricePence: number; ok: boolean; note: string }

export const designApi = {
  get: (projectId: number) => invoke<DesignView>("design_get", { projectId }),
  /** Catalogue taps for a sink, basin or bath (those that fit first). */
  tapChoices: (config: ProductConfig) => invoke<TapChoice[]>("tap_choices", { config }),
  /** Catalogue appliances for a housing's space ("main" or "second"). */
  glassChoices: (config: ProductConfig) => invoke<TapChoice[]>("glass_choices", { config }),
  showerChoices: (config: ProductConfig) => invoke<TapChoice[]>("shower_choices", { config }),
  applianceChoices: (config: ProductConfig, slot: "main" | "second") => invoke<TapChoice[]>("appliance_choices", { config, slot }),
  preview: (recipe: RoomRecipe) => invoke<RoomView>("design_preview", { recipe }),
  apply: (projectId: number, edit: Edit) => changed(invoke<DesignView>("design_apply", { projectId, edit })),
  /** What an edit would look like, without saving it (live preview while dragging). */
  tryEdit: (projectId: number, edit: Edit) => invoke<DesignView>("design_try", { projectId, edit }),
  setDoorOpen: (projectId: number, label: string, degrees: number) => invoke<DesignView>("design_door", { projectId, label, degrees }),
  undo: (projectId: number) => changed(invoke<DesignView>("design_undo", { projectId })),
  redo: (projectId: number) => changed(invoke<DesignView>("design_redo", { projectId })),
  openingTypes: () => invoke<OpeningType[]>("opening_types"),
  productDefaults: () => invoke<ProductConfig[]>("product_defaults"),
  /** Floor and wall material quantities for the room (pieces, cuts, packs, cost, Smart Cut). */
  materials: (projectId: number) => invoke<MaterialLine[]>("design_materials", { projectId }),
  smartfitJoins: (projectId: number) => invoke<FitJoin[]>("smartfit_joins", { projectId }),
  smartfitFinishes: (panelKey: string) => invoke<string[]>("smartfit_finishes", { panelKey }),
  setDetail: (level: number) => invoke<void>("set_detail", { level }),
  productOptions: (config: ProductConfig) => invoke<ProductOptions>("product_options", { config }),
  productPreview: (config: ProductConfig, context = false) => invoke<SceneView>("product_preview", { config, context }),
};

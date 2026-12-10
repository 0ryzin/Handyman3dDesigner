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
  count: number;
}

export interface Product {
  id: number;
  retailer: string;
  category: string;
  name: string;
  code: string;
  widthMm: number;
  heightMm: number;
  depthMm: number;
  pricePence: number;
  priceDate: string;
  source: string;
  description: string;
  roomTypes: RoomType[];
}

export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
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
  listProducts: (retailer: string, category: string | null, query: string) =>
    invoke<Product[]>("list_products", { retailer, category, query }),
};

export const RETAILERS = ["B&Q", "Howdens", "IKEA", "Wickes"] as const;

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

export function sizeText(p: Product): string {
  return `${p.widthMm} W × ${p.heightMm} H × ${p.depthMm} D mm`;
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

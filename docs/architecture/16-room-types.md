# 16 · Universal Residential Room Support

> **New in revision 3 (2026-12-09).** **Principle:** Handyman 3D Designer is a general-purpose residential interior design application from the beginning, not a kitchen planner extended later. Every room type uses the **same** room model, geometry engine, measurement tools, 3D workspace, renderers, catalogue, quoting and drawings. Room types differ only in **content and rules**.

## 1. Room-type packs

A room type is a **pack of data and small rule sets** layered on the universal engine:

```mermaid
flowchart TB
  subgraph Engine["Universal engine (shared by every room)"]
    RM[Room model & solver]
    OP[Openings & features]
    WS[3D workspace · 2D workspace]
    PL[Placement & snapping framework]
    FC[SmartFit / SmartClearance framework]
    CAT[Catalogue · matching · pricing]
    REN[Design Mode · Render Mode]
    DOC[Quotes · drawings · printing]
  end
  subgraph Pack["Room-type pack (data + small rule modules)"]
    D1[Defaults: ceiling height, wall finishes,<br/>floor finish, lighting preset]
    D2[Relevant product categories<br/>for the Product Browser]
    D3[Placement behaviours per category<br/>e.g. 'against wall', 'set-out from wall']
    D4[Clearance & fit rule sets]
    D5[Specialist tools<br/>e.g. tile setting-out, wardrobe interiors]
    D6[Specialist drawing views & quote sections]
    D7[Layout templates & SmartLayout rules]
  end
  Pack --> Engine
```

- A room's type can be changed at any time. Mixed rooms work too: a kitchen-diner is a kitchen room with dining categories enabled, or two rooms sharing an open boundary.
- Packs are versioned data (TOML/JSON plus assets), with optional small Rust rule modules implementing a common `RoomTypeRules` trait. A new room type does not require engine changes.

## 2. Room types and what each pack adds

| Room type | Typical product categories | Placement and clearance specifics | Specialist tools and outputs | Pack milestone |
|---|---|---|---|---|
| Kitchen | Cabinets, worktops, sinks, taps, appliances, handles, splashbacks, lighting | Runs, worktops, appliance housings, hob and extractor clearances, door-on-door | Worktop plan, cutting lists, appliance schedule | M1 (representative), M3 (full) |
| Bathroom / en-suite / shower room / cloakroom | Baths, showers, trays, enclosures, WCs, basins, vanity units, taps, radiators, mirrors, panels | Pan set-outs, activity spaces, waste positions, shower zones | Tile setting-out, wet-wall panelling, sanitaryware schedule | M1 (representative), M10 (full) |
| Bedroom | Beds, wardrobes (free-standing and fitted), drawers, bedside tables, lighting | Bed access zones, wardrobe door swings and sliding-door stacks | Fitted wardrobe elevations and interiors | M1 (representative), M10 |
| Dressing room / walk-in wardrobe | Wardrobe systems, shelving, hanging rails, drawers, islands | Aisle widths, rail heights | Interior layout elevations, cut lists (shares the cabinet engine) | M10 |
| Living room | Sofas, chairs, tables, media units, shelving, fireplaces and surrounds, lighting | Seating clearances, fireplace hearth zones | Furniture layout plan | M1 (representative), M10 |
| Dining room | Tables, chairs, sideboards, lighting | Chair pull-back zones around tables | – | M10 |
| Utility room | Base and tall units, worktops, sink, washer and dryer housings, boiler cupboard | Appliance stacking, ventilation | Shares kitchen tools | M3 (via kitchen system) |
| Home office | Desks, storage, shelving, chairs | Desk clearances, cable runs (note) | – | M10 |
| Hallway | Storage benches, coat hooks, cabinets, mirrors, flooring | Walkway widths, door swings | – | M10 |
| Conservatory | Furniture, blinds (later), flooring, heating | Glazed walls and roof, dwarf walls; facets via predefined layouts | Facet-aware drawings | M2 (geometry), M10 (pack) |
| Garage | Storage, workbenches, shelving, garage doors (up-and-over, roller, sectional) | Vehicle bay zone; door mechanism clearance | – | M10 |
| Other / custom | Any category | Generic rules | – | M1 |

## 3. What is universal from Milestone 1

Milestone 1 proves universality with **representative objects from several room categories** on the same engine:

- **Kitchen:** a parametric base unit, a wall unit and a worktop.
- **Bathroom:** a bath, a WC with set-out snapping, a basin on a vanity unit.
- **Bedroom:** a bed and a wardrobe.
- **Living room:** a sofa, a coffee table, a rug.
- **Lighting:** ceiling light, downlights.
- **Architectural:** doors and windows in every room.

Each uses a different placement behaviour (wall-run, set-out from wall, floor-centred, ceiling-mounted), all through the same placement framework, with clearance flags against doors and windows.

Products in M1 come from our own parametric generators and CC0 or licensed generic models, not retailers. They have realistic materials (wood, fabric, ceramic, chrome, glass).

## 4. Why this approach

- **One engine, many packs** keeps the hard parts single: geometry, openings, rendering, drawings, quoting and catalogue. Specialisation where it matters comes from data and rules, and is testable per pack.
- **Packs can grow independently.** The bathroom tile setting-out tool or the wardrobe interior designer can be built later without touching other rooms.
- **No kitchen assumptions in the core:** product placement, quoting and drawing code is written against category behaviours, not kitchen concepts. CI includes non-kitchen fixture projects so that kitchen-only shortcuts are caught.

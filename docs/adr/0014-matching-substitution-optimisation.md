# ADR-0014: Matching, compatibility, substitution and price optimisation are separate, connected, deterministic systems

- **Status:** Proposed
- **Date:** 2026-12-09

## Context

The owner requires the following as **core** features:

- cross-retailer product matching with confidence levels and explanations;
- seamless in-place substitution that recalculates everything;
- whole-project price optimisation that accounts for delivery, collection, minimum orders and availability.

## Decision

Six systems with clear boundaries ([08](../architecture/08-product-catalogue.md)):

1. **Acquisition** (retailer connectors: Retailer Browser capture, imports, manual entry).
2. **Catalogue Core** (products, offers, append-only price and stock observations, interface specifications, finish taxonomy, product families, asset rights).
3. **SmartMatch.** A deterministic, rule-based classifier:
   - *Exact* (same GTIN/manufacturer part number, or all critical and important attributes verified equal with identical finish);
   - *Compatible* (critical attributes within tolerance, differences listed);
   - *Similar* (same function and appearance family, meaningful differences; review required).

   Unknown attributes lower confidence. Explanations are generated from the rule evaluation.
4. **Compatibility Checker:** SmartFit and SmartClearance evaluate the candidate in the actual design slot. Verdict: drop-in, drop-in with adjustment, or requires redesign.
5. **Pricing Service:** VAT-basis normalisation, account discounts, freshness status.
6. **SmartSave:** a mixed-integer optimisation over the whole basket, solved exactly with HiGHS (MIT). It includes fulfilment costs, availability, product-family constraints and user locks.

**Substitution** is an undoable `ReplaceProduct` command (or batch). It uses anchor mapping and applies only approved adjustments; derived data (BOM, SmartCut, quotes, drawings) recomputes automatically. Issued quotes are never altered.

## Why deterministic rules rather than a learned model

- **Explainability:** the owner wants matches explained.
- **Auditability:** an "Exact" match must never be a guess.
- **Small data:** a private catalogue is too small to train a reliable model.
- **Testability:** precision is tracked against a ground-truth set built from the user's accept and reject decisions.

A learned ranking component could be added later *within* the Similar tier, where it can only reorder suggestions, never upgrade confidence.

## Why an exact optimiser

Per-line cheapest choices ignore delivery thresholds, minimum orders, collection costs and family constraints, and can produce a more expensive purchase. Baskets are small, so exact solutions are fast.

## Consequences

- Interface specifications and the finish taxonomy must be authored per category (initially kitchen categories). This is domain work with your dad.
- Savings are labelled with price freshness, and are only as good as the prices captured.

//! Candidates are products on their way into the catalogue: extracted from pasted links or page
//! text, or read from a spreadsheet. They are shown in a review table, corrected by the owner,
//! checked for problems and duplicates, and only then saved, together.

use crate::catalogue::{self, DupIndex, DupInfo, ProductInput};
use crate::retailers;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Candidate {
    /// Identifies the row in the review table (assigned by the creator, kept by the interface).
    pub key: u32,
    pub input: ProductInput,
    /// For each field: `found` (read from a labelled place), `guessed` (inferred) or `missing`.
    pub field_status: HashMap<String, String>,
    /// Plain-words remarks from extraction, e.g. "Several prices found".
    pub notes: Vec<String>,
    /// Problems that stop this row being saved. Recomputed by `check`.
    pub errors: Vec<String>,
    pub duplicate: Option<DupInfo>,
    /// Spreadsheet row number, when it came from a file.
    pub row: Option<usize>,
    /// The pasted line or text it came from (shortened), for reference.
    pub raw: String,
}

impl Candidate {
    pub fn set(&mut self, field: &str, status: &str) {
        self.field_status
            .insert(field.to_string(), status.to_string());
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RowIssue {
    /// Spreadsheet row number, or the position in the review table.
    pub row: usize,
    pub message: String,
}

#[derive(Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CommitReport {
    pub created: usize,
    pub updated: usize,
    pub skipped_existing: usize,
    pub failed: Vec<RowIssue>,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DupMode {
    /// Leave products that are already in the catalogue as they are.
    Skip,
    /// Overwrite them with the new values (empty cells keep what is stored).
    Update,
}

/// Re-validates every row and re-runs the duplicate and variant checks. Call it after the owner
/// edits rows, so the table always shows the current problems.
pub fn check(c: &Connection, mut cands: Vec<Candidate>) -> Result<Vec<Candidate>, String> {
    let list = retailers::list(c)?;
    let mut idx = DupIndex::load(c)?;
    for cand in &mut cands {
        cand.errors.clear();
        cand.duplicate = None;
        if let Err(e) = catalogue::validate_input(&list, &cand.input) {
            cand.errors.push(e);
        }
        let Some(retailer) = retailers::resolve(&list, &cand.input.retailer) else {
            continue;
        };
        let i = &cand.input;
        if !i.code.trim().is_empty() {
            cand.duplicate = idx.check(
                &retailer,
                &i.code,
                &i.product_url,
                &i.name,
                &i.colour,
                &i.finish,
            );
            if let Some(d) = &cand.duplicate {
                if d.product_id.is_none() && d.kind != "variant" {
                    cand.errors
                        .push(format!("{} Untick one of the two rows.", d.message));
                }
            }
            idx.add_batch_row(
                &retailer,
                &i.code,
                &i.product_url,
                &i.name,
                &i.colour,
                &i.finish,
            );
        }
    }
    Ok(cands)
}

/// Fills empty fields of a new record from what is already stored, so updating never erases data.
fn merge_with_existing(old: &catalogue::Product, input: &mut ProductInput) {
    let keep = |new: &mut String, old: &str| {
        if new.trim().is_empty() {
            *new = old.to_string();
        }
    };
    keep(&mut input.category, &old.category);
    keep(&mut input.description, &old.description);
    keep(&mut input.product_url, &old.product_url);
    keep(&mut input.colour, &old.colour);
    keep(&mut input.finish, &old.finish);
    keep(&mut input.material, &old.material);
    keep(&mut input.model_ref, &old.model_ref);
    keep(&mut input.image_url, &old.image_url);
    keep(&mut input.availability, &old.availability);
    if input.price.trim().is_empty() {
        input.price = crate::util::pence_plain(old.price_pence);
    }
    if input.room_types.is_empty() {
        input.room_types = old.room_types.clone();
    }
    if input.width_mm == 0 && input.height_mm == 0 && input.depth_mm == 0 {
        input.width_mm = old.width_mm;
        input.height_mm = old.height_mm;
        input.depth_mm = old.depth_mm;
    }
    if input.image_file.is_empty() {
        input.image_file = old.image_file.clone();
        input.image_rights = old.image_rights.clone();
    }
    input.id = Some(old.id);
}

/// Saves the given rows in one transaction. Rows that fail are reported; the rest are saved.
pub fn commit(
    c: &Connection,
    cands: Vec<Candidate>,
    mode: DupMode,
) -> Result<CommitReport, String> {
    let list = retailers::list(c)?;
    let tx = c.unchecked_transaction().map_err(|e| e.to_string())?;
    let mut report = CommitReport::default();
    for (n, cand) in cands.into_iter().enumerate() {
        let pos = cand.row.unwrap_or(n + 1);
        let mut input = cand.input;
        if input.source.is_empty() {
            input.source = "manual".into();
        }
        let existing = match retailers::resolve(&list, &input.retailer) {
            Some(r) if !input.code.trim().is_empty() => {
                catalogue::find_by_code(&tx, &r, &input.code)?
            }
            _ => None,
        };
        if let Some(old) = &existing {
            match mode {
                DupMode::Skip => {
                    report.skipped_existing += 1;
                    continue;
                }
                DupMode::Update => merge_with_existing(old, &mut input),
            }
        }
        // A savepoint per row so one bad row never undoes the others.
        tx.execute_batch("SAVEPOINT row_save")
            .map_err(|e| e.to_string())?;
        match catalogue::save_product_with(&tx, &list, &input, "manual") {
            Ok(_) => {
                tx.execute_batch("RELEASE row_save")
                    .map_err(|e| e.to_string())?;
                if existing.is_some() {
                    report.updated += 1;
                } else {
                    report.created += 1;
                }
            }
            Err(e) => {
                tx.execute_batch("ROLLBACK TO row_save; RELEASE row_save")
                    .map_err(|e| e.to_string())?;
                report.failed.push(RowIssue {
                    row: pos,
                    message: e,
                });
            }
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{count_products, sample_input, test_conn};

    fn cand(retailer: &str, code: &str) -> Candidate {
        Candidate {
            input: sample_input(retailer, code),
            ..Candidate::default()
        }
    }

    #[test]
    fn check_reports_problems_and_duplicates_per_row() {
        let c = test_conn();
        catalogue::save_product(&c, &sample_input("IKEA", "E1"), "manual").expect("existing");
        let mut bad = cand("IKEA", "N1");
        bad.input.price = "12.345".into();
        let mut dup_in_batch = cand("IKEA", "N2");
        dup_in_batch.input.name = "Another".into();
        let mut same_code_twice = cand("IKEA", "N2");
        same_code_twice.input.name = "Different name".into();
        let out = check(
            &c,
            vec![
                cand("IKEA", "E1"),
                bad,
                dup_in_batch,
                same_code_twice,
                cand("Nowhere", "X"),
            ],
        )
        .expect("check");
        assert_eq!(
            out[0]
                .duplicate
                .as_ref()
                .map(|d| (d.kind.as_str(), d.product_id.is_some())),
            Some(("same-code", true))
        );
        assert!(
            out[0].errors.is_empty(),
            "already in the catalogue is a choice, not an error"
        );
        assert!(out[1].errors[0].contains("decimal places"));
        assert!(out[2].errors.is_empty());
        assert!(
            out[3].errors[0].contains("earlier in this batch"),
            "{:?}",
            out[3].errors
        );
        assert!(out[4].errors[0].contains("not a known supplier"));
    }

    #[test]
    fn commit_saves_good_rows_skips_or_updates_existing_and_reports_failures() {
        let c = test_conn();
        let mut first = sample_input("IKEA", "E1");
        first.colour = "Birch".into();
        let existing = catalogue::save_product(&c, &first, "manual").expect("existing");
        let mut upd = cand("IKEA", "E1");
        upd.input.price = "20".into();
        upd.input.colour = "".into();
        upd.input.name = "New name".into();
        let mut bad = cand("IKEA", "B1");
        bad.input.price = "".into();
        bad.row = Some(7);
        let good = cand("Wickes", "G1");
        let r = commit(
            &c,
            vec![upd.clone(), bad.clone(), good.clone()],
            DupMode::Skip,
        )
        .expect("skip");
        assert_eq!((r.created, r.updated, r.skipped_existing), (1, 0, 1));
        assert_eq!(
            r.failed,
            vec![RowIssue {
                row: 7,
                message: "Please enter a price.".into()
            }]
        );
        assert_eq!(count_products(&c).expect("n"), 2);
        let r = commit(&c, vec![upd], DupMode::Update).expect("update");
        assert_eq!((r.created, r.updated), (0, 1));
        let p = catalogue::get_product(&c, existing.id).expect("p");
        assert_eq!(
            (p.name.as_str(), p.price_pence, p.colour.as_str()),
            ("New name", 2000, "Birch")
        );
        assert_eq!(
            catalogue::price_history(&c, p.id).expect("h").len(),
            2,
            "the price change was recorded"
        );
    }

    #[test]
    fn a_failing_row_does_not_undo_the_others() {
        let c = test_conn();
        let rows: Vec<Candidate> = (0..5)
            .map(|i| {
                let mut k = cand("IKEA", &format!("C{i}"));
                if i == 2 {
                    k.input.name = String::new();
                }
                k
            })
            .collect();
        let r = commit(&c, rows, DupMode::Skip).expect("commit");
        assert_eq!((r.created, r.failed.len()), (4, 1));
        assert_eq!(r.failed[0].row, 3);
        assert_eq!(count_products(&c).expect("n"), 4);
    }
}

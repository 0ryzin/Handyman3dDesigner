//! Product surface textures and how closely they match the real product.
//!
//! The app draws floor, wall and worktop patterns itself, at the product's stated plank, tile or
//! sheet size and in its colours: a close likeness, but not the product's actual print, so it is
//! "approximate". No retailer publishes texture files for these products, and their photos are
//! shown live but not copied, so the app can't take a texture from them. The user can give a
//! product a texture from an image they're allowed to use (their own photo of a sample, or a
//! texture file from the maker): it is stored with the real size it covers and the product's
//! texture is then "source-matched". "Verified" is kept for the maker's own texture files with
//! their stated size, which none of the built-in products has.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UserTexture {
    pub product_key: String,
    pub file: String,
    pub width_mm: f64,
    pub height_mm: f64,
    /// Where the image came from, in the user's words (e.g. "my photo of the sample").
    pub note: String,
    pub added_at: String,
}

pub fn set(c: &Connection, key: &str, file: &str, w: f64, h: f64, note: &str) -> Result<(), String> {
    if !(20.0..=5000.0).contains(&w) || !(20.0..=5000.0).contains(&h) {
        return Err("Please give the size the image covers, between 20 and 5000 mm.".into());
    }
    c.execute(
        "INSERT INTO product_textures (product_key, file, width_mm, height_mm, note, added_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(product_key) DO UPDATE SET file = excluded.file, width_mm = excluded.width_mm, height_mm = excluded.height_mm,
           note = excluded.note, added_at = excluded.added_at",
        params![key, file, w, h, note, crate::smartcheck::now_iso()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn remove(c: &Connection, key: &str) -> Result<(), String> {
    c.execute("DELETE FROM product_textures WHERE product_key = ?1", params![key]).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list(c: &Connection) -> Result<Vec<UserTexture>, String> {
    let mut st = c.prepare("SELECT product_key, file, width_mm, height_mm, note, added_at FROM product_textures ORDER BY product_key").map_err(|e| e.to_string())?;
    let v = st
        .query_map([], |r| Ok(UserTexture { product_key: r.get(0)?, file: r.get(1)?, width_mm: r.get(2)?, height_mm: r.get(3)?, note: r.get(4)?, added_at: r.get(5)? }))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();
    Ok(v)
}

/// Whether a product has a surface the app draws as a texture (floor, wall, worktop, panel).
pub fn has_texture(i: &crate::shop::ShopItem) -> bool {
    i.spec.surface.is_object()
}

/// The texture class of a product ("verified", "source-matched" or "approximate") and why, or
/// None for products without a drawn surface pattern.
pub fn class_for(c: Option<&Connection>, i: &crate::shop::ShopItem) -> Option<(String, String)> {
    if !has_texture(i) {
        return None;
    }
    let mine = c.and_then(|c| {
        c.query_row("SELECT width_mm, height_mm, note FROM product_textures WHERE product_key = ?1", params![i.key], |r| {
            Ok((r.get::<_, f64>(0)?, r.get::<_, f64>(1)?, r.get::<_, String>(2)?))
        })
        .optional()
        .ok()
        .flatten()
    });
    if let Some((w, h, note)) = mine {
        return Some((
            "source-matched".into(),
            format!("From your own image ({}), repeated every {} × {} mm.", if note.is_empty() { "added by you" } else { note.as_str() }, w.round(), h.round()),
        ));
    }
    let kind = i.spec.surface.get("kind").and_then(|k| k.as_str()).unwrap_or("");
    let what = match kind {
        "planks" | "herringbone" | "chevron" => "plank size",
        "tiles" => "tile size",
        "boards" | "staves" => "board width",
        _ => "size",
    };
    Some((
        "approximate".into(),
        format!("A pattern drawn by the app at the product's {what}, in its colours; not the product's actual print. No texture file is published for it; you can add your own image of it."),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_users_image_makes_a_texture_source_matched() {
        let mut c = Connection::open_in_memory().expect("db");
        crate::db::migrate(&mut c, crate::db::MIGRATIONS).expect("migrate");
        let i = crate::shop::items().iter().find(|i| has_texture(i)).expect("a surface product");
        assert_eq!(class_for(Some(&c), i).map(|x| x.0).as_deref(), Some("approximate"));
        set(&c, &i.key, "abcd.jpg", 190.0, 1380.0, "my photo of the sample").expect("set");
        assert_eq!(class_for(Some(&c), i).map(|x| x.0).as_deref(), Some("source-matched"));
        assert!(set(&c, &i.key, "abcd.jpg", 5.0, 1380.0, "").is_err());
        remove(&c, &i.key).expect("remove");
        assert_eq!(list(&c).expect("list").len(), 0);
    }
}

//! leptotes component tests for `ObjectPalette`.

use leptos::prelude::*;
use slp_core::{CatalogItem, FootprintShape, PriceUnit};

use super::ObjectPalette;

fn item(id: &str, name: &str, category: &str, circle: bool) -> CatalogItem {
    let mut c = CatalogItem::new(id.to_string());
    c.name = Some(name.to_string());
    c.category = Some(category.to_string());
    c.unit_price = Some(199.0);
    if circle {
        c.shape = FootprintShape::circle;
    }
    c
}

fn catalog() -> Vec<CatalogItem> {
    vec![
        item("lounge-chair", "Lounge chair", "furniture", false),
        item("dining-table", "Dining table", "furniture", false),
        item("fire-pit", "Fire pit", "fire-pit", true),
    ]
}

#[test]
fn renders_a_tile_per_item_grouped_by_category() {
    let html = leptotes::render(move || {
        view! { <ObjectPalette catalog=catalog() armed=Signal::derive(|| None::<String>) on_pick=Callback::new(|_| {}) /> }
    });
    // One tile per catalog item.
    assert!(html.contains(r#"data-testid="palette-lounge-chair""#));
    assert!(html.contains(r#"data-testid="palette-dining-table""#));
    assert!(html.contains(r#"data-testid="palette-fire-pit""#));
    let dom = leptotes::Dom::parse(&html);
    assert_eq!(
        dom.texts(".palette-group-label"),
        ["Furniture", "Fire pit"],
        "two category groups with humanized labels\n{dom}"
    );
    // Names + prices show on the tiles.
    assert!(html.contains("Lounge chair"));
    assert!(html.contains("$199"));
}

#[test]
fn area_materials_are_not_placeable_tiles() {
    // Mulch (per yd³) and pavers (per ft²) belong to drawn areas, not the
    // object palette — only the per-item chair is a tile.
    let mut mulch = CatalogItem::new("mulch".to_string());
    mulch.name = Some("Mulch".to_string());
    mulch.category = Some("mulch-bed".to_string());
    mulch.price_unit = PriceUnit::per_cubic_yard;
    let mut paver = CatalogItem::new("paver".to_string());
    paver.name = Some("Pavers".to_string());
    paver.category = Some("paver".to_string());
    paver.price_unit = PriceUnit::per_square_foot;
    let catalog = vec![
        item("lounge-chair", "Lounge chair", "furniture", false),
        mulch,
        paver,
    ];
    let dom = leptotes::dom(move || {
        view! { <ObjectPalette catalog=catalog armed=Signal::derive(|| None::<String>) on_pick=Callback::new(|_| {}) /> }
    });

    assert_eq!(
        dom.attrs(".palette-tile", "data-testid"),
        [Some("palette-lounge-chair")],
        "the chair is the only tile, no mulch or paver\n{dom}"
    );
    assert_eq!(
        dom.count(".palette-group"),
        1,
        "only the furniture group\n{dom}"
    );
}

#[test]
fn the_armed_item_is_flagged() {
    let dom = leptotes::dom(move || {
        view! {
            <ObjectPalette
                catalog=catalog()
                armed=Signal::derive(|| Some("fire-pit".to_string()))
                on_pick=Callback::new(|_| {})
            />
        }
    });

    assert_eq!(
        dom.attrs(".armed", "data-testid"),
        [Some("palette-fire-pit")],
        "the fire pit is the one armed tile\n{dom}"
    );
}

#[test]
fn nothing_is_flagged_when_nothing_is_armed() {
    let dom = leptotes::dom(move || {
        view! { <ObjectPalette catalog=catalog() armed=Signal::derive(|| None::<String>) on_pick=Callback::new(|_| {}) /> }
    });

    assert_eq!(dom.count(".armed"), 0, "no armed tile\n{dom}");
}

#[test]
fn an_item_with_no_category_falls_back_to_the_other_group() {
    let mut c = CatalogItem::new("mystery".to_string());
    c.name = Some("Mystery".to_string());
    let html = leptotes::render(move || {
        view! { <ObjectPalette catalog=vec![c] armed=Signal::derive(|| None::<String>) on_pick=Callback::new(|_| {}) /> }
    });
    assert!(
        html.contains("Other"),
        "no-category item groups under \"Other\""
    );
    assert!(html.contains(r#"data-testid="palette-mystery""#));
}

#[test]
fn an_empty_category_string_humanizes_to_an_empty_label() {
    let mut c = CatalogItem::new("blank".to_string());
    c.name = Some("Blank".to_string());
    c.category = Some(String::new());
    let html = leptotes::render(move || {
        view! { <ObjectPalette catalog=vec![c] armed=Signal::derive(|| None::<String>) on_pick=Callback::new(|_| {}) /> }
    });
    assert!(
        !html.contains("Other"),
        "an empty-string category is distinct from an absent one, so it must not fall back to \"Other\""
    );
    assert!(
        html.contains(r#"class="palette-group-label"> </div>"#),
        "an empty-string category humanizes to an empty label"
    );
}

#[test]
fn a_tile_with_no_unit_price_shows_an_empty_price() {
    let mut c = CatalogItem::new("mystery-price".to_string());
    c.name = Some("Mystery price".to_string());
    c.category = Some("furniture".to_string());
    let html = leptotes::render(move || {
        view! { <ObjectPalette catalog=vec![c] armed=Signal::derive(|| None::<String>) on_pick=Callback::new(|_| {}) /> }
    });
    assert!(
        html.contains(r#"<span class="palette-price"> </span>"#),
        "no unit_price renders an empty price, not a placeholder"
    );
}

#[test]
fn each_tile_icon_matches_its_items_shape() {
    let dom = leptotes::dom(move || {
        view! { <ObjectPalette catalog=catalog() armed=Signal::derive(|| None::<String>) on_pick=Callback::new(|_| {}) /> }
    });

    assert_eq!(
        dom.attrs(".palette-tile:has(circle)", "data-testid"),
        [Some("palette-fire-pit")],
        "the fire pit's icon is round\n{dom}"
    );
    assert_eq!(
        dom.attrs(".palette-tile:has(rect)", "data-testid"),
        [Some("palette-lounge-chair"), Some("palette-dining-table")],
        "the furniture's icons are rectangular\n{dom}"
    );
}

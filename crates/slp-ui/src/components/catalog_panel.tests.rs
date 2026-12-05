//! leptotes component tests for `CatalogPanel`.

use leptos::prelude::*;
use slp_core::{CatalogItem, PriceUnit};

use super::CatalogPanel;
use crate::vision::{ExtractedProduct, PriceUnitHint, SizeVariant, Variant};

fn noop_str() -> Callback<String> {
    Callback::new(|_| {})
}
fn noop_f64() -> Callback<f64> {
    Callback::new(|_| {})
}
fn noop_pu() -> Callback<PriceUnit> {
    Callback::new(|_| {})
}
fn noop() -> Callback<()> {
    Callback::new(|()| {})
}

fn item(id: &str, name: &str, price: f64) -> CatalogItem {
    let mut c = CatalogItem::new(id.to_string());
    c.name = Some(name.to_string());
    c.category = Some("furniture".to_string());
    c.unit_price = Some(price);
    c.width_ft = Some(2.5);
    c.depth_ft = Some(3.0);
    c.height_ft = Some(2.5);
    c
}

fn panel(catalog: Vec<CatalogItem>, selected: Option<String>) -> String {
    leptotes::render(move || {
        let catalog = catalog.clone();
        let selected = selected.clone();
        view! {
            <CatalogPanel
                catalog=Signal::derive(move || catalog.clone())
                selected=Signal::derive(move || selected.clone())
                on_select=noop_str()
                on_name=noop_str()
                on_category=noop_str()
                on_price=noop_f64()
                on_price_unit=noop_pu()
                on_add=noop()
                on_width=noop_f64()
                on_depth=noop_f64()
                on_height=noop_f64()
                on_close=noop()
            />
        }
    })
}

#[test]
fn lists_every_catalog_item_with_its_price() {
    let html = panel(
        vec![
            item("chair", "Lounge chair", 199.0),
            item("table", "Dining table", 649.0),
        ],
        None,
    );
    assert!(html.contains("Lounge chair"));
    assert!(html.contains("$199"));
    assert!(html.contains("Dining table"));
    assert!(html.contains(r#"data-testid="catalog-row-chair""#));
    assert!(html.contains(r#"data-testid="catalog-row-table""#));
    // Nothing selected → no editor.
    let dom = leptotes::Dom::parse(&html);
    assert_eq!(dom.count("[data-testid=catalog-editor]"), 0, "{dom}");
}

#[test]
fn the_selected_item_opens_an_editor_with_its_fields() {
    let html = panel(
        vec![item("chair", "Lounge chair", 199.0)],
        Some("chair".to_string()),
    );
    assert!(
        html.contains(r#"data-testid="catalog-editor""#),
        "the editor opens"
    );
    // Its current values are rendered into the fields.
    assert!(html.contains("Lounge chair"), "the name field");
    assert!(html.contains(r#"data-testid="catalog-name""#));
    assert!(html.contains(r#"data-testid="catalog-category""#));
    assert!(html.contains(r#"data-testid="catalog-price""#));
    assert!(html.contains(r#"data-testid="catalog-width""#));
    assert!(html.contains(r#"data-testid="catalog-height""#));
    // The selected row is marked.
    assert!(html.contains("selected"));
}

#[test]
fn the_editor_has_a_price_unit_control_reflecting_the_item() {
    let mut mulch = item("mulch", "Mulch", 40.0);
    mulch.price_unit = PriceUnit::per_cubic_yard;
    let html = panel(vec![mulch], Some("mulch".to_string()));
    assert!(
        html.contains(r#"data-testid="catalog-price-unit""#),
        "the price-unit dropdown"
    );
    // The item's per-yd³ unit is the selected option.
    assert!(
        html.contains(r#"value="per_cubic_yard" selected"#),
        "the current price_unit is selected"
    );
}

#[test]
fn a_bulk_material_offers_an_aggregate_toggle() {
    // A per-yd³ material can be marked a sub-base aggregate; a per-item object
    // cannot (the toggle is hidden).
    let mut gravel = item("gravel", "Gravel", 55.0);
    gravel.price_unit = PriceUnit::per_cubic_yard;
    let html = panel(vec![gravel], Some("gravel".to_string()));
    assert!(
        html.contains(r#"data-testid="catalog-aggregate""#),
        "a bulk material offers the aggregate toggle"
    );

    let dom = leptotes::Dom::parse(&panel(
        vec![item("chair", "Chair", 199.0)],
        Some("chair".to_string()),
    ));
    assert_eq!(
        dom.count("[data-testid=catalog-aggregate]"),
        0,
        "a per-item object has no aggregate toggle\n{dom}"
    );
}

#[test]
fn the_editor_shows_an_image_field_and_previews_a_set_image() {
    // No image → the field is there but no preview.
    let plain = panel(
        vec![item("chair", "Chair", 199.0)],
        Some("chair".to_string()),
    );
    assert!(
        plain.contains(r#"data-testid="catalog-image""#),
        "an image field"
    );
    assert!(
        plain.contains(r#"data-testid="catalog-image-file""#),
        "a file-upload input"
    );
    // (Tile W/D are material-only — covered by the material-aware test.)
    let dom = leptotes::Dom::parse(&plain);
    assert_eq!(
        dom.count("[data-testid=catalog-image-preview]"),
        0,
        "no preview without an image\n{dom}"
    );

    // With an image → a preview <img> shows it.
    let mut paver = item("paver", "Pavers", 8.0);
    let src = "data:image/png;base64,iVBORw0KGgo=";
    paver.image = Some(src.to_string());
    let with_img = panel(vec![paver], Some("paver".to_string()));
    assert!(
        with_img.contains(r#"data-testid="catalog-image-preview""#),
        "a preview appears"
    );
    assert!(with_img.contains(src), "the preview points at the image");
}

/// Render the panel with the screenshot-ingestion `api_key`/`screenshot` props
/// set (the section is independent of the catalog/selection).
fn panel_ingest(key: &str, shot: &str) -> String {
    let key = key.to_string();
    let shot = shot.to_string();
    leptotes::render(move || {
        let key = key.clone();
        let shot = shot.clone();
        view! {
            <CatalogPanel
                catalog=Signal::derive(Vec::<CatalogItem>::new)
                selected=Signal::derive(|| None::<String>)
                on_select=noop_str()
                on_name=noop_str()
                on_category=noop_str()
                on_price=noop_f64()
                on_price_unit=noop_pu()
                on_add=noop()
                on_width=noop_f64()
                on_depth=noop_f64()
                on_height=noop_f64()
                api_key=Signal::derive(move || key.clone())
                screenshots=Signal::derive(move || {
                    if shot.is_empty() { Vec::new() } else { vec![shot.clone()] }
                })
                on_close=noop()
            />
        }
    })
}

#[test]
fn the_ingestion_section_gates_on_the_api_key() {
    // No key → the section + a masked key field are shown, gated off.
    let off = panel(vec![item("chair", "Lounge chair", 199.0)], None);
    assert!(
        off.contains(r#"data-testid="ingest-section""#),
        "the screenshot-ingestion section renders"
    );
    assert!(
        off.contains(r#"data-testid="ingest-api-key""#),
        "the API-key field renders"
    );
    assert!(
        off.contains(r#"type="password""#),
        "the key field is masked"
    );
    assert!(
        off.contains("Add your Anthropic API key"),
        "the gated-off note prompts for a key"
    );
    assert!(
        !off.contains("Screenshot ingestion enabled"),
        "not enabled without a key"
    );
    let off_dom = leptotes::Dom::parse(&off);
    assert_eq!(
        off_dom.count("[data-testid=ingest-paste]"),
        0,
        "no paste zone without a key\n{off_dom}"
    );

    // With a key → the gate flips to enabled and the paste zone appears.
    let on = panel_ingest("sk-ant-abc123", "");
    assert!(
        on.contains("Screenshot ingestion enabled"),
        "enabled once a key is present"
    );
    assert!(
        !on.contains("Add your Anthropic API key"),
        "the prompt is gone once a key is present"
    );
    assert!(
        on.contains(r#"data-testid="ingest-paste""#),
        "a paste zone appears once keyed"
    );
    // Nothing pasted yet → no preview.
    let on_dom = leptotes::Dom::parse(&on);
    assert_eq!(
        on_dom.count("[data-testid=ingest-screenshot]"),
        0,
        "no screenshot preview before a paste\n{on_dom}"
    );
}

#[test]
fn a_pasted_screenshot_previews_with_a_clear_action() {
    let src = "data:image/png;base64,iVBORw0KGgo=";
    let html = panel_ingest("sk-ant-abc123", src);
    assert!(
        html.contains(r#"data-testid="ingest-screenshot""#),
        "the pasted screenshot previews"
    );
    assert!(html.contains(src), "the preview points at the pasted image");
    assert!(
        html.contains(r#"data-testid="ingest-clear""#),
        "a clear action is offered"
    );
}

#[test]
fn multiple_pasted_screenshots_list_as_thumbnails_with_per_image_remove() {
    let shots = vec![
        "data:image/png;base64,AAA".to_string(),
        "data:image/png;base64,BBB".to_string(),
    ];
    let html = leptotes::render(move || {
        let shots = shots.clone();
        view! {
            <CatalogPanel
                catalog=Signal::derive(Vec::<CatalogItem>::new)
                selected=Signal::derive(|| None::<String>)
                on_select=noop_str()
                on_name=noop_str()
                on_category=noop_str()
                on_price=noop_f64()
                on_price_unit=noop_pu()
                on_add=noop()
                on_width=noop_f64()
                on_depth=noop_f64()
                on_height=noop_f64()
                api_key=Signal::derive(|| "sk-ant-abc123".to_string())
                screenshots=Signal::derive(move || shots.clone())
                on_close=noop()
            />
        }
    });
    let dom = leptotes::Dom::parse(&html);
    assert_eq!(
        dom.count("[data-testid=ingest-screenshot]"),
        2,
        "two thumbnails for two pasted screenshots\n{dom}"
    );
    assert!(
        html.contains(r#"data-testid="ingest-remove-0""#)
            && html.contains(r#"data-testid="ingest-remove-1""#),
        "each thumbnail has its own remove"
    );
    assert!(
        html.contains(r#"data-testid="ingest-clear""#),
        "clear-all is offered"
    );
}

/// Render the panel with the ingestion `screenshot`/`draft`/`extract_error`
/// props set (a key is present so the section is enabled).
fn panel_extract(shot: &str, draft: Option<ExtractedProduct>, error: Option<String>) -> String {
    let shot = shot.to_string();
    leptotes::render(move || {
        let shot = shot.clone();
        let draft = draft.clone();
        let error = error.clone();
        view! {
            <CatalogPanel
                catalog=Signal::derive(Vec::<CatalogItem>::new)
                selected=Signal::derive(|| None::<String>)
                on_select=noop_str()
                on_name=noop_str()
                on_category=noop_str()
                on_price=noop_f64()
                on_price_unit=noop_pu()
                on_add=noop()
                on_width=noop_f64()
                on_depth=noop_f64()
                on_height=noop_f64()
                api_key=Signal::derive(|| "sk-ant-abc123".to_string())
                screenshots=Signal::derive(move || {
                    if shot.is_empty() { Vec::new() } else { vec![shot.clone()] }
                })
                draft=Signal::derive(move || draft.clone())
                extract_error=Signal::derive(move || error.clone())
                on_close=noop()
            />
        }
    })
}

#[test]
fn a_pasted_screenshot_offers_model_and_extract() {
    let html = panel_extract("data:image/png;base64,AAA", None, None);
    assert!(
        html.contains(r#"data-testid="ingest-extract""#),
        "an extract button"
    );
    assert!(
        html.contains(r#"data-testid="ingest-model""#),
        "an editable model field"
    );
    // No screenshot → no extract affordance.
    let dom = leptotes::Dom::parse(&panel_extract("", None, None));
    assert_eq!(
        dom.count("[data-testid=ingest-extract]"),
        0,
        "no extraction without a pasted screenshot\n{dom}"
    );
}

#[test]
fn an_extracted_draft_renders_the_curation_step() {
    let draft = ExtractedProduct {
        name: "Blu 60 Slate Slabs".to_string(),
        category: Some("slab".to_string()),
        price_unit: Some(PriceUnitHint::PerSquareFoot),
        unit_price: None,
        colors: vec![
            Variant {
                name: "Shale Grey".to_string(),
                available: true,
                bbox: None,
                swatch: None,
            },
            Variant {
                name: "Onyx Black".to_string(),
                available: false,
                bbox: None,
                swatch: None,
            },
        ],
        textures: vec![],
        sizes: vec![SizeVariant {
            name: "60 MM".to_string(),
            available: true,
            width_ft: Some(1.083),
            depth_ft: Some(1.083),
            thickness_in: Some(2.375),
            includes: Some("A: 6½×13, B: 13×13, C: 19½×13 in".to_string()),
        }],
        patterns: Vec::new(),
        notes: Some("No price listed.".to_string()),
    };
    let html = panel_extract("data:image/png;base64,AAA", Some(draft), None);
    // The panel delegates a draft to the curation step (details covered by
    // IngestDraft's own tests).
    assert!(
        html.contains(r#"data-testid="ingest-draft""#),
        "the curation step renders"
    );
    assert!(
        html.contains(r#"data-testid="ingest-approve""#),
        "with an approve action"
    );
    assert!(html.contains("Blu 60 Slate Slabs"), "showing the product");
}

#[test]
fn an_extraction_error_is_surfaced() {
    let html = panel_extract(
        "data:image/png;base64,AAA",
        None,
        Some("Anthropic API error 401".to_string()),
    );
    assert!(
        html.contains(r#"data-testid="ingest-error""#),
        "the error is shown"
    );
    assert!(html.contains("401"), "with its detail");
}

#[test]
fn the_editor_is_material_aware_footprint_vs_tile() {
    // A per-item object shows its footprint (Width/Depth/Height), no tile fields.
    let object = panel(
        vec![item("chair", "Lounge chair", 199.0)],
        Some("chair".to_string()),
    );
    assert!(
        object.contains(r#"data-testid="catalog-width""#),
        "an object shows its footprint"
    );
    let object_dom = leptotes::Dom::parse(&object);
    assert_eq!(
        object_dom.count("[data-testid=catalog-tile-width]"),
        0,
        "an object has no tile fields\n{object_dom}"
    );

    // A per-ft² material hides the footprint and shows Tile W/D instead.
    let mut paver = item("paver", "Pavers", 8.0);
    paver.price_unit = PriceUnit::per_square_foot;
    let material = panel(vec![paver], Some("paver".to_string()));
    let material_dom = leptotes::Dom::parse(&material);
    assert_eq!(
        material_dom.count("[data-testid=catalog-width]"),
        0,
        "a material hides the object footprint\n{material_dom}"
    );
    assert!(
        material.contains(r#"data-testid="catalog-tile-width""#),
        "a material shows tile dimensions"
    );
}

#[test]
fn has_add_and_close_buttons() {
    let html = panel(vec![item("chair", "Lounge chair", 199.0)], None);
    assert!(
        html.contains(r#"data-testid="catalog-add""#),
        "an add-material button"
    );
    assert!(
        html.contains(r#"data-testid="catalog-close""#),
        "a close button"
    );
}

#[test]
fn the_selected_item_offers_delete_when_unreferenced() {
    let html = panel(
        vec![item("chair", "Lounge chair", 199.0)],
        Some("chair".to_string()),
    );
    assert!(
        html.contains(r#"data-testid="catalog-delete""#),
        "a delete button in the editor"
    );
    assert!(
        !html.contains(r#"data-testid="catalog-delete-note""#),
        "no in-use note when nothing references the item"
    );
}

#[test]
fn a_referenced_item_blocks_delete_with_an_in_use_note() {
    let html = leptotes::render(move || {
        view! {
            <CatalogPanel
                catalog=Signal::derive(|| vec![item("chair", "Lounge chair", 199.0)])
                selected=Signal::derive(|| Some("chair".to_string()))
                selected_in_use=Signal::derive(|| 3)
                on_select=noop_str()
                on_name=noop_str()
                on_category=noop_str()
                on_price=noop_f64()
                on_price_unit=noop_pu()
                on_add=noop()
                on_width=noop_f64()
                on_depth=noop_f64()
                on_height=noop_f64()
                on_close=noop()
            />
        }
    });
    assert!(
        html.contains(r#"data-testid="catalog-delete-note""#),
        "the in-use note shows"
    );
    assert!(
        html.contains("3 references in the plan"),
        "the note counts the references: {html}"
    );
}

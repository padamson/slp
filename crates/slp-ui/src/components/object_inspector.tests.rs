//! leptotes component tests for `ObjectInspector`. (Clicking the status/virtual/
//! reset controls is exercised end-to-end in slp-e2e; leptotes renders markup.)

use leptos::prelude::*;
use slp_core::{CatalogItem, Corner, FootprintShape, ItemStatus, Object};

use super::ObjectInspector;

fn chair() -> CatalogItem {
    let mut c = CatalogItem::new("chair".to_string());
    c.name = Some("Lounge chair".to_string());
    c.category = Some("furniture".to_string());
    c.width_ft = Some(2.5);
    c.depth_ft = Some(3.0);
    c.height_ft = Some(2.5);
    c.unit_price = Some(199.0);
    c
}

#[test]
fn shows_metadata_status_and_reset() {
    let mut obj = Object::new("chair".to_string(), 12.0, 8.0);
    obj.rot = Some(90.0);
    obj.status = ItemStatus::existing;
    let html = leptotes::render(move || {
        view! {
            <ObjectInspector
                object=obj
                item=Some(chair())
                corner=Corner::Nw
                on_status=Callback::new(|_| {})
                on_virtual=Callback::new(|_| {})
                on_reset_rotation=Callback::new(|()| {})
                on_canopy_diameter=Callback::new(|_| {})
                on_trunk_diameter=Callback::new(|_| {})
                on_slab_thickness=Callback::new(|_| {})
                on_slab_overhang=Callback::new(|_| {})
                on_delete=Callback::new(|()| {})
            />
        }
    });
    assert!(html.contains("Lounge chair"), "name");
    assert!(html.contains("furniture"), "category");
    assert!(html.contains("2.5 × 3 ft"), "footprint");
    assert!(html.contains("$199.00"), "unit price");
    assert!(html.contains("(12.0, 8.0) ft"), "position");
    assert!(html.contains("90°"), "rotation");
    assert!(
        html.contains(r#"data-testid="reset-rotation""#),
        "reset button"
    );
    assert!(
        html.contains(r#"data-testid="status-existing""#),
        "status buttons"
    );
    assert!(
        html.contains(r#"data-testid="delete-object""#),
        "remove button"
    );
    assert!(
        html.contains(r#"data-testid="inspector-virtual""#),
        "the virtual toggle"
    );
    assert!(
        html.contains(r#"data-corner="nw""#),
        "floats in the chosen corner"
    );
}

#[test]
fn the_objects_status_is_the_one_marked_active() {
    for (status, testid) in [
        (ItemStatus::planned, "status-planned"),
        (ItemStatus::existing, "status-existing"),
    ] {
        let mut obj = Object::new("chair".to_string(), 0.0, 0.0);
        obj.status = status.clone();
        let dom = leptotes::dom(move || {
            view! {
                <ObjectInspector
                    object=obj
                    item=Some(chair())
                    corner=Corner::Nw
                    on_status=Callback::new(|_| {})
                    on_virtual=Callback::new(|_| {})
                    on_reset_rotation=Callback::new(|()| {})
                    on_canopy_diameter=Callback::new(|_| {})
                    on_trunk_diameter=Callback::new(|_| {})
                    on_slab_thickness=Callback::new(|_| {})
                    on_slab_overhang=Callback::new(|_| {})
                    on_delete=Callback::new(|()| {})
                />
            }
        });

        assert_eq!(
            dom.attrs(".active", "data-testid"),
            [Some(testid)],
            "{status:?} is the one status marked active\n{dom}"
        );
    }
}

#[test]
fn falls_back_when_the_catalog_item_is_missing() {
    let obj = Object::new("mystery-id".to_string(), 1.0, 2.0);
    let html = leptotes::render(move || {
        view! {
            <ObjectInspector
                object=obj
                corner=Corner::Se
                on_status=Callback::new(|_| {})
                on_virtual=Callback::new(|_| {})
                on_reset_rotation=Callback::new(|()| {})
                on_canopy_diameter=Callback::new(|_| {})
                on_trunk_diameter=Callback::new(|_| {})
                on_slab_thickness=Callback::new(|_| {})
                on_slab_overhang=Callback::new(|_| {})
                on_delete=Callback::new(|()| {})
            />
        }
    });
    assert!(
        html.contains("mystery-id"),
        "name falls back to the catalog_ref"
    );
    assert!(html.contains("—"), "missing metadata fields show a dash");
    assert!(html.contains(r#"data-corner="se""#), "the chosen corner");
}

#[test]
fn a_round_item_shows_its_diameter() {
    let mut fire_pit = CatalogItem::new("fire-pit".to_string());
    fire_pit.name = Some("Fire pit".to_string());
    fire_pit.shape = FootprintShape::circle;
    fire_pit.width_ft = Some(3.0);
    fire_pit.depth_ft = Some(3.0);
    let obj = Object::new("fire-pit".to_string(), 5.0, 5.0);
    let html = leptotes::render(move || {
        view! {
            <ObjectInspector
                object=obj
                item=Some(fire_pit)
                corner=Corner::Nw
                on_status=Callback::new(|_| {})
                on_virtual=Callback::new(|_| {})
                on_reset_rotation=Callback::new(|()| {})
                on_canopy_diameter=Callback::new(|_| {})
                on_trunk_diameter=Callback::new(|_| {})
                on_slab_thickness=Callback::new(|_| {})
                on_slab_overhang=Callback::new(|_| {})
                on_delete=Callback::new(|()| {})
            />
        }
    });
    assert!(html.contains("⌀ 3 ft"), "a circle shows its diameter");
    assert!(!html.contains("×"), "not a width × depth for a round item");
}

fn oak() -> CatalogItem {
    let mut c = CatalogItem::new("oak-tree".to_string());
    c.name = Some("Oak tree".to_string());
    c.category = Some("tree".to_string());
    c.shape = FootprintShape::circle;
    c.width_ft = Some(20.0);
    c.trunk_diameter_ft = Some(2.0);
    c
}

#[test]
fn a_tree_shows_canopy_and_trunk_size_inputs() {
    let obj = Object::new("oak-tree".to_string(), 5.0, 5.0);
    let html = leptotes::render(move || {
        view! {
            <ObjectInspector
                object=obj
                item=Some(oak())
                corner=Corner::Nw
                on_status=Callback::new(|_| {})
                on_virtual=Callback::new(|_| {})
                on_reset_rotation=Callback::new(|()| {})
                on_canopy_diameter=Callback::new(|_| {})
                on_trunk_diameter=Callback::new(|_| {})
                on_slab_thickness=Callback::new(|_| {})
                on_slab_overhang=Callback::new(|_| {})
                on_delete=Callback::new(|()| {})
            />
        }
    });
    assert!(
        html.contains(r#"data-testid="canopy-diameter""#),
        "a canopy-size input"
    );
    assert!(
        html.contains(r#"data-testid="trunk-diameter""#),
        "a trunk-size input"
    );
}

#[test]
fn a_non_tree_shows_no_canopy_or_trunk_inputs() {
    let mut obj = Object::new("chair".to_string(), 12.0, 8.0);
    obj.rot = Some(90.0);
    let html = leptotes::render(move || {
        view! {
            <ObjectInspector
                object=obj
                item=Some(chair())
                corner=Corner::Nw
                on_status=Callback::new(|_| {})
                on_virtual=Callback::new(|_| {})
                on_reset_rotation=Callback::new(|()| {})
                on_canopy_diameter=Callback::new(|_| {})
                on_trunk_diameter=Callback::new(|_| {})
                on_slab_thickness=Callback::new(|_| {})
                on_slab_overhang=Callback::new(|_| {})
                on_delete=Callback::new(|()| {})
            />
        }
    });
    assert!(!html.contains("canopy-diameter"));
    assert!(!html.contains("trunk-diameter"));
}

#[test]
fn a_trees_canopy_override_wins_over_the_catalog_footprint() {
    let mut obj = Object::new("oak-tree".to_string(), 5.0, 5.0);
    obj.canopy_diameter_ft = Some(30.0);
    let html = leptotes::render(move || {
        view! {
            <ObjectInspector
                object=obj
                item=Some(oak())
                corner=Corner::Nw
                on_status=Callback::new(|_| {})
                on_virtual=Callback::new(|_| {})
                on_reset_rotation=Callback::new(|()| {})
                on_canopy_diameter=Callback::new(|_| {})
                on_trunk_diameter=Callback::new(|_| {})
                on_slab_thickness=Callback::new(|_| {})
                on_slab_overhang=Callback::new(|_| {})
                on_delete=Callback::new(|()| {})
            />
        }
    });
    assert!(
        html.contains("⌀ 30 ft"),
        "the object's own canopy override, not the catalog's 20 ft default"
    );
}

fn hot_tub() -> CatalogItem {
    let mut c = CatalogItem::new("hot-tub".to_string());
    c.name = Some("Hot tub".to_string());
    c.category = Some("hot-tub".to_string());
    c.width_ft = Some(7.0);
    c.depth_ft = Some(7.0);
    c.unit_price = Some(6999.0);
    c.slab_material_ref = Some("concrete".to_string());
    c.slab_thickness_in = Some(4.0);
    c.slab_overhang_in = Some(12.0);
    c
}

#[test]
fn a_hot_tub_shows_slab_thickness_and_overhang_fields() {
    let obj = Object::new("hot-tub".to_string(), 5.0, 5.0);
    let html = leptotes::render(move || {
        view! {
            <ObjectInspector
                object=obj
                item=Some(hot_tub())
                corner=Corner::Nw
                on_status=Callback::new(|_| {})
                on_virtual=Callback::new(|_| {})
                on_reset_rotation=Callback::new(|()| {})
                on_canopy_diameter=Callback::new(|_| {})
                on_trunk_diameter=Callback::new(|_| {})
                on_slab_thickness=Callback::new(|_| {})
                on_slab_overhang=Callback::new(|_| {})
                on_delete=Callback::new(|()| {})
            />
        }
    });
    assert!(
        html.contains(r#"data-testid="slab-thickness""#),
        "the slab thickness field"
    );
    assert!(
        html.contains(r#"data-testid="slab-overhang""#),
        "the slab overhang field"
    );
}

#[test]
fn a_non_hot_tub_shows_no_slab_fields() {
    let obj = Object::new("chair".to_string(), 5.0, 5.0);
    let html = leptotes::render(move || {
        view! {
            <ObjectInspector
                object=obj
                item=Some(chair())
                corner=Corner::Nw
                on_status=Callback::new(|_| {})
                on_virtual=Callback::new(|_| {})
                on_reset_rotation=Callback::new(|()| {})
                on_canopy_diameter=Callback::new(|_| {})
                on_trunk_diameter=Callback::new(|_| {})
                on_slab_thickness=Callback::new(|_| {})
                on_slab_overhang=Callback::new(|_| {})
                on_delete=Callback::new(|()| {})
            />
        }
    });
    assert!(
        !html.contains("slab-thickness"),
        "a chair has no slab, so no slab fields"
    );
}

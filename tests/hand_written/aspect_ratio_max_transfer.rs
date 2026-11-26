//! An auto-height flex column around an aspect-ratio item whose width is capped by `max-width`.
use taffy::prelude::*;

fn column_height(shrink: f32, item_max_height: Option<f32>) -> (f32, Size<f32>) {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let item = tree
        .new_leaf(Style {
            size: Size { width: percent(1.0), height: auto() },
            max_size: Size { width: length(240.0), height: item_max_height.map(length).unwrap_or(auto()) },
            aspect_ratio: Some(1.0),
            flex_shrink: shrink,
            ..Default::default()
        })
        .unwrap();
    let column = tree
        .new_with_children(
            Style {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                flex_shrink: shrink,
                ..Default::default()
            },
            &[item],
        )
        .unwrap();
    let root = tree
        .new_with_children(
            Style {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                size: Size { width: length(327.0), height: auto() },
                ..Default::default()
            },
            &[column],
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
    (tree.layout(column).unwrap().size.height, tree.layout(item).unwrap().size)
}

#[test]
fn max_width_transfers_through_aspect_ratio_to_the_auto_height() {
    for shrink in [0.0, 1.0] {
        let (column, item) = column_height(shrink, None);
        assert_eq!(item, Size { width: 240.0, height: 240.0 }, "shrink {shrink}");
        assert_eq!(column, 240.0, "shrink {shrink}");
    }
}

#[test]
fn a_non_shrinking_items_basis_contribution_is_capped_by_its_max_size() {
    let (column, item) = column_height(0.0, Some(240.0));
    assert_eq!(item.height, 240.0);
    assert_eq!(column, 240.0);
}

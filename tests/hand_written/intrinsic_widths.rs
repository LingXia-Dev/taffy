//! `TaffyTree::intrinsic_widths_with_measure`: a node's min-content and max-content widths.
use taffy::prelude::*;
use taffy::tree::LayoutOutput;

/// Text whose min-content width is 30 and max-content width 100.
fn measure(known: Size<Option<f32>>, available: Size<AvailableSpace>) -> Size<f32> {
    let width = known.width.unwrap_or(match available.width {
        AvailableSpace::MinContent => 30.0,
        AvailableSpace::MaxContent => 100.0,
        AvailableSpace::Definite(width) => width.clamp(30.0, 100.0),
    });
    Size { width, height: known.height.unwrap_or((100.0 / width).ceil() * 10.0) }
}

#[test]
fn a_box_reports_its_content_widths_with_padding_and_border() {
    let mut tree: TaffyTree<bool> = TaffyTree::new();
    let text = tree.new_leaf_with_context(Style::default(), true).unwrap();
    let other = tree.new_leaf_with_context(Style::default(), true).unwrap();
    let row = tree
        .new_with_children(
            Style {
                display: Display::Flex,
                gap: Size { width: length(10.0), height: zero() },
                padding: Rect { left: length(5.0), right: length(5.0), top: zero(), bottom: zero() },
                ..Default::default()
            },
            &[text, other],
        )
        .unwrap();
    let alone = tree.new_leaf_with_context(Style::default(), true).unwrap();
    let column = tree
        .new_with_children(
            Style { display: Display::Flex, flex_direction: FlexDirection::Column, ..Default::default() },
            &[alone],
        )
        .unwrap();
    let widths = tree.intrinsic_widths_with_measure(&[row, column], |inputs, _, context, _| {
        LayoutOutput::from_outer_size(match context {
            Some(&mut true) => measure(inputs.known_dimensions, inputs.available_space),
            _ => Size::ZERO,
        })
    });
    // Two texts side by side: each at its own min or max, plus the gap and the padding.
    assert_eq!(widths[0], [30.0 + 10.0 + 30.0 + 10.0, 100.0 + 10.0 + 100.0 + 10.0]);
    assert_eq!(widths[1], [30.0, 100.0]);
}

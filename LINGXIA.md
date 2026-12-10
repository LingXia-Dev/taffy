# lingxia-taffy

Taffy 0.16.0 (DioxusLabs/taffy `497de49c`) with the layout fixes LingXia depends on, published as
`lingxia-taffy` until upstream takes them. The library is still named `taffy`; depend on it with
`taffy = { package = "lingxia-taffy", version = "0.16" }`.

Each fix is one commit on the `lingxia/0.16` branch, with the tests it adds. Draft upstream
issues are in `LINGXIA-ISSUES.md`.

## Fixes

1. `0001` fix(flexbox): cap a non-shrinking item's basis contribution by its max size.
2. `0002` fix(flexbox): transfer a definite max size through aspect-ratio to an auto axis.
3. `0003` feat: resolve sizing keywords on min and max sizes. The style type of
   `min_size`/`max_size` is `Dimension`; flexbox, block and absolutely positioned layout measure
   the item under the keyword's constraint (`compute/common/sizing_keyword.rs`, unit tests
   alongside). Grid treats a keyword minimum as `auto` and a keyword maximum as `none`.
4. `0004` feat(tree): `TaffyTree::intrinsic_widths_with_measure`, a node's min-content and
   max-content widths after layout (`useBox`/`onLayout` content widths).
5. `0005` fix(tree): keep no layout from a sizing pass. Flexbox baseline alignment lays a row's
   children out even under `RunMode::ComputeSize`; `TaffyView` drops the stored layouts and
   final-layout cache entries made inside a `ComputeSize` call, so an ancestor's later
   final-layout cache hit cannot leave a probe's geometry in place. 0.15 skips the baseline pass
   when only the main-axis size is asked for, but a cross-axis or two-axis sizing call still runs
   it.
6. `0006` fix(tree): clear a node's hoisted children when it stops laying them out. A node that
   becomes a leaf, `display: none`, or part of a hidden subtree kept its old hoisted list, so
   `round_layout` visited a removed box and panicked (a dialog leaving, a WebView replaced).
   Upstream issue #1354; open PR #1425 covers the leaf case only.
7. `0007` fix(flexbox): size a fit-content container to its max-content, not its bases. A row
   under an `items-start` column summed its items' flex bases, so `grow basis-0` text added 0,
   collapsed, and wrapped a word per line.

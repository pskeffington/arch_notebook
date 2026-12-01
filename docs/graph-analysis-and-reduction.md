# Graph analysis, reduction, and chart display

This guide applies the graph theory and reduction work in [`applied_network_science`](https://github.com/pskeffington/applied_network_science/tree/4a51f59) to Arch Notebook's evidence-centered case graph. The source research is instructional and synthetic where noted; it does not establish facts about any imported case.

## Keep three graph views distinct

1. **Evidence graph:** the case's original entities and individual relationship records. Preserve stable IDs, direction, dates, confidence, source references, source notes, analyst notes, and parallel records. An imported or manually entered edge is a claim represented in the data, not an independently verified fact.
2. **Analysis graph:** a named, reproducible projection used for a specific question. Declare edge inclusion, direction, time interval, weight meaning, and treatment of duplicates before calculating reachability, paths, components, or centrality.
3. **Display layout:** positions, labels, color, and visual emphasis. Layout and zoom may simplify what is drawn, but they do not rewrite the evidence graph or change analysis results.

Network proximity, centrality, a bridge, a community, or a path is not by itself evidence of misconduct or causation. Keep documented findings, unresolved leads, and lawful relationships distinct in the source records and in any narrative built from the chart.

## What the SCC flow layout does

The **SCC flow** arrangement computes strongly connected components from the currently loaded graph's edge directions. A directed record contributes its source-to-target arc; an undirected record contributes both arcs. Parallel records have no extra effect on this topology-only layout, and self-links do not affect component membership. The component condensation is a directed acyclic graph: components are placed in left-to-right longest-path layers, and members of each component are arranged in a compact ring. Ties use entity names and stable IDs for deterministic placement. Position-locked entities retain their saved coordinates.

This is a layout of the original case graph, not a collapsed or reduced case. Every original entity, relationship, and evidence reference remains available on the chart. At the component level, condensation preserves directed reachability between original vertices and their components. It does not preserve shortest-path distance, edge count, weight, confidence, frequency, or time feasibility. A visible left-to-right placement is not itself proof that a relationship occurred earlier or caused another one.

The existing **weakly connected groups** analysis remains a separate undirected connectivity view. Weak components answer whether vertices are connected when direction is ignored. SCCs answer mutual directed reachability. Neither is the same as a community: communities depend on a chosen partition and a comparison model such as modularity.

## Use reductions only for the property they preserve

| Method | Preserved property | Required boundary / conditions | Arch Notebook use |
| --- | --- | --- | --- |
| SCC condensation | Directed reachability between vertices and their component nodes | Keep the vertex-to-component map; global SCC condensation is a DAG. A sector-preserving quotient may still contain cycles. | Flow layout and clearly labeled reachability summaries; keep the evidence graph available. |
| Boundary-preserving reduction | Reachability between designated retained endpoints | Preserve all cross-partition boundary vertices and witnesses; interior details are hidden only for the stated endpoint set. | Possible future overview with explicit expand-to-source behavior; not a replacement for the canonical case. |
| Min-plus vertex elimination | Minimum additive path cost between retained terminals | Nonnegative additive costs, fixed edge-presence semantics, explicit elimination order, and a witness for each shortcut. | Use only when the case has a declared cost field and a query asks for this exact distance. A shortcut must expand to original record IDs. |
| Visual aggregation | Depends on the chosen display rule; generally approximate | Make the rule and member mapping visible; never label a visual aggregate as an exact path or relationship. | Optional overview only. It must be reversible and must not change search, counts, or evidence navigation. |

Eliminating vertices can add shortcut edges. In the communication-graph fixture, a 13-vertex, 12-arc graph becomes a 12-vertex, 15-arc support after one boundary reduction. Reduction therefore does not automatically make a chart sparser. Do not infer that a denser reduced graph represents new observed records.

The exact subset dynamic program in `applied_network_science` is exponential in the number of eliminated vertices and optimizes a stated lexicographic ordering objective; its research log marks independent review and performance limits as open. It is not a real-time chart-layout algorithm. Greedy minimum-fill, minimum-degree, and minimum-relaxation scores are heuristics, not guarantees for every objective.

## Chart readability rules

- SCC flow is deterministic and uses direction. Connectivity and alphabetical grid layouts remain available for different tasks.
- Zoomed-out charts suppress routine relationship and type labels. Selected, path, source, and group highlights keep their labels available; selecting any original record still opens its evidence details.
- Selection, search, SQL-source focus, and timeline filters must resolve to original entity and relationship IDs. A projection must retain enough mapping to return to those records.
- Direction arrows, parallel relationship records, and selected-record identity remain distinguishable. A visual edge bundle must report its member count and cannot silently merge evidence.
- Do not interpret the SCC arrangement as a timeline. Use the timeline filter for dated records and chronological path checks for temporal feasibility.
- Density or label-collision behavior should be measured on reproducible sparse, dense, disconnected, hub-heavy, and multiedge fixtures. Do not impose a universal node-count threshold.

See [Vector UI optimization research](research/vector-ui-literature-matrix.md) for the camera, hit-testing, culling, semantic-zoom, performance, and usability evaluation work. That document contains proposed gates; it does not claim those gates have passed.

## Research source map

- [`01-graph-theory.md`](https://github.com/pskeffington/applied_network_science/blob/4a51f59/book/chapters/01-graph-theory.md): graph semantics, directed and undirected edges, weights, walks, and the distinction between observation and communication graphs.
- [`02-connectivity-and-reduction.md`](https://github.com/pskeffington/applied_network_science/blob/4a51f59/book/chapters/02-connectivity-and-reduction.md): reachability, SCC contraction, boundary reduction, weighted shortest-path reduction, and property-specific preservation.
- [`04-centrality-and-aviation-hubs.md`](https://github.com/pskeffington/applied_network_science/blob/4a51f59/book/chapters/04-centrality-and-aviation-hubs.md): degree, closeness, harmonic centrality, and betweenness; rankings depend on graph and distance semantics.
- [`05-weighted-networks.md`](https://github.com/pskeffington/applied_network_science/blob/4a51f59/book/chapters/05-weighted-networks.md): edge presence, record multiplicity, strength, cost, and capacity are different quantities.
- [`07-community-structure.md`](https://github.com/pskeffington/applied_network_science/blob/4a51f59/book/chapters/07-community-structure.md): components and communities are distinct; modularity is relative to a declared null model.
- [`CG-04.md`](https://github.com/pskeffington/applied_network_science/blob/4a51f59/laboratories/communication_graphs/CG-04.md), [`RED-05.2.md`](https://github.com/pskeffington/applied_network_science/blob/4a51f59/laboratories/communication_graphs/RED-05.2.md), and [`RED-05.3-literature.md`](https://github.com/pskeffington/applied_network_science/blob/4a51f59/laboratories/communication_graphs/RED-05.3-literature.md): finite-fixture reachability and reduction results, exact-order optimization, assumptions, and open validation limits.

The source repository labels several results as drafts or review status. Treat this crosswalk as an engineering adaptation with explicit scope, not independent mathematical validation of that research.

//! Deterministic structural community partitioning for chart exploration.
//!
//! This is a dependency-free, **single-level greedy modularity local-move**
//! heuristic. It is not Louvain or Leiden. It treats each distinct unordered
//! entity pair as one unweighted edge, ignores self-links and edges with an
//! unknown endpoint, uses modularity resolution `gamma = 1.0`, visits entities
//! in UUID order (so labels cannot affect membership), and performs at most 50
//! full sweeps.
//! Any disconnected fragments left with the same provisional label are split
//! into connected communities after optimization. Isolates remain singleton
//! communities. These are exploratory structural partitions, not ground-truth
//! social groups.

use std::collections::{HashMap, HashSet, VecDeque};

use uuid::Uuid;

const RESOLUTION: f64 = 1.0;
const MAX_SWEEPS: usize = 50;
const MOVE_EPSILON: f64 = 1e-12;

/// Partition the supplied entities using an undirected, unweighted simple
/// graph. Names are accepted for convenient callers but do not affect output.
/// Unknown edge endpoints, self-links, and repeated or reversed endpoint pairs
/// do not affect the partition.
pub(super) fn detected_communities<'a, E, L>(entities: E, edges: L) -> Vec<Vec<Uuid>>
where
    E: IntoIterator<Item = (Uuid, &'a str)>,
    L: IntoIterator<Item = (Uuid, Uuid)>,
{
    let mut ordered_entities: Vec<Uuid> = entities.into_iter().map(|(id, _)| id).collect();
    ordered_entities.sort_unstable();

    if ordered_entities.is_empty() {
        return Vec::new();
    }

    let id_to_index: HashMap<Uuid, usize> = ordered_entities
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, index))
        .collect();
    let mut simple_edges = HashSet::new();
    for (from, to) in edges {
        let (Some(&from), Some(&to)) = (id_to_index.get(&from), id_to_index.get(&to)) else {
            continue;
        };
        if from == to {
            continue;
        }
        simple_edges.insert(if from < to { (from, to) } else { (to, from) });
    }

    let mut adjacency = vec![Vec::new(); ordered_entities.len()];
    for (from, to) in simple_edges {
        adjacency[from].push(to);
        adjacency[to].push(from);
    }
    // Neighbor order does not affect membership: per-node community counts
    // are integer-aggregated, candidate labels are sorted before scoring, and
    // each final group is sorted. Hash iteration avoids ordering every edge.
    let degree: Vec<usize> = adjacency.iter().map(Vec::len).collect();
    let total_degree: usize = degree.iter().sum();

    let mut community: Vec<usize> = (0..ordered_entities.len()).collect();
    if total_degree > 0 {
        let mut community_degree: Vec<f64> = degree.iter().map(|value| *value as f64).collect();
        let twice_edges = total_degree as f64;
        let mut links_by_community: HashMap<usize, usize> = HashMap::new();
        let mut candidates = Vec::new();

        for _ in 0..MAX_SWEEPS {
            let mut moved_any = false;
            for node in 0..ordered_entities.len() {
                let node_degree = degree[node] as f64;
                if node_degree == 0.0 {
                    continue;
                }

                let current = community[node];
                community_degree[current] -= node_degree;

                let retained_capacity_limit = degree[node].saturating_mul(4).max(16);
                if links_by_community.capacity() > retained_capacity_limit {
                    links_by_community = HashMap::new();
                }
                if candidates.capacity() > retained_capacity_limit {
                    candidates = Vec::new();
                }
                links_by_community.clear();
                for neighbor in &adjacency[node] {
                    *links_by_community.entry(community[*neighbor]).or_default() += 1;
                }

                // After removing the node, the current community is the
                // incumbent. Candidate ties resolve to the smallest stable
                // community key (the traversal index of its original seed).
                let mut best = current;
                let mut best_score = modularity_move_score(
                    links_by_community.get(&current).copied().unwrap_or(0),
                    node_degree,
                    community_degree[current],
                    twice_edges,
                );
                candidates.clear();
                candidates.extend(links_by_community.keys().copied());
                candidates.sort_unstable();
                for &candidate in &candidates {
                    let score = modularity_move_score(
                        links_by_community[&candidate],
                        node_degree,
                        community_degree[candidate],
                        twice_edges,
                    );
                    if score > best_score + MOVE_EPSILON {
                        best = candidate;
                        best_score = score;
                    }
                }

                community[node] = best;
                community_degree[best] += node_degree;
                if best != current {
                    moved_any = true;
                }
            }
            if !moved_any {
                break;
            }
        }
    }

    let mut members_by_community: HashMap<usize, Vec<usize>> = HashMap::new();
    for (node, label) in community.iter().copied().enumerate() {
        members_by_community.entry(label).or_default().push(node);
    }

    // A local move can remove an articulation vertex and leave two fragments
    // with one label. Split such fragments so the result's connectivity claim
    // remains true.
    let mut groups = Vec::new();
    for members in members_by_community.values() {
        let allowed: HashSet<usize> = members.iter().copied().collect();
        let mut visited = HashSet::new();
        for seed in members {
            if !visited.insert(*seed) {
                continue;
            }
            let mut queue = VecDeque::from([*seed]);
            let mut group = Vec::new();
            while let Some(node) = queue.pop_front() {
                group.push(node);
                for neighbor in &adjacency[node] {
                    if allowed.contains(neighbor) && visited.insert(*neighbor) {
                        queue.push_back(*neighbor);
                    }
                }
            }
            group.sort_unstable();
            groups.push(group);
        }
    }

    groups.sort_by(|a, b| {
        b.len()
            .cmp(&a.len())
            .then_with(|| a.first().cmp(&b.first()))
    });
    groups
        .into_iter()
        .map(|group| {
            group
                .into_iter()
                .map(|index| ordered_entities[index])
                .collect()
        })
        .collect()
}

/// Build successively coarser partitions by applying the same modularity
/// local-move heuristic to each weighted quotient graph. Quotient edge weight
/// is the number of distinct underlying entity pairs between its endpoints.
/// The returned levels start with the existing entity-level partition; each
/// later level contains unions of groups from the previous level.
pub(super) fn detected_community_hierarchy<'a, E, L>(entities: E, edges: L) -> Vec<Vec<Vec<Uuid>>>
where
    E: IntoIterator<Item = (Uuid, &'a str)>,
    L: IntoIterator<Item = (Uuid, Uuid)>,
{
    const MAX_LEVELS: usize = 8;

    let entities: Vec<_> = entities.into_iter().collect();
    let edges: Vec<_> = edges.into_iter().collect();
    let base_groups = detected_communities(entities.iter().copied(), edges.iter().copied());
    if base_groups.len() < 2 {
        return vec![base_groups];
    }

    let mut levels = vec![base_groups.clone()];
    let mut current_groups = base_groups;
    let community_by_entity: HashMap<Uuid, usize> = current_groups
        .iter()
        .enumerate()
        .flat_map(|(community, members)| {
            members
                .iter()
                .copied()
                .map(move |entity| (entity, community))
        })
        .collect();

    let mut unique_entity_pairs = HashSet::new();
    for (from, to) in edges {
        if from == to
            || !community_by_entity.contains_key(&from)
            || !community_by_entity.contains_key(&to)
        {
            continue;
        }
        unique_entity_pairs.insert(if from < to { (from, to) } else { (to, from) });
    }

    let mut quotient_weights = HashMap::<(usize, usize), usize>::new();
    for (from, to) in unique_entity_pairs {
        let (Some(&from), Some(&to)) =
            (community_by_entity.get(&from), community_by_entity.get(&to))
        else {
            continue;
        };
        *quotient_weights
            .entry(if from < to { (from, to) } else { (to, from) })
            .or_default() += 1;
    }

    for _ in 1..MAX_LEVELS {
        let weighted_edges: Vec<_> = quotient_weights
            .iter()
            .map(|(&(from, to), &weight)| (from, to, weight))
            .collect();
        let partition = partition_weighted_graph(current_groups.len(), &weighted_edges);
        if partition.len() >= current_groups.len() || partition.is_empty() {
            break;
        }

        let mut next_groups = Vec::with_capacity(partition.len());
        let mut current_to_next = vec![0; current_groups.len()];
        for (next_id, child_ids) in partition.iter().enumerate() {
            let mut members = Vec::new();
            for &child_id in child_ids {
                current_to_next[child_id] = next_id;
                members.extend(current_groups[child_id].iter().copied());
            }
            members.sort_unstable();
            next_groups.push(members);
        }

        let mut next_weights = HashMap::<(usize, usize), usize>::new();
        for ((from, to), weight) in quotient_weights {
            let from = current_to_next[from];
            let to = current_to_next[to];
            *next_weights
                .entry(if from < to { (from, to) } else { (to, from) })
                .or_default() += weight;
        }

        levels.push(next_groups.clone());
        current_groups = next_groups;
        quotient_weights = next_weights;
    }

    levels
}

fn partition_weighted_graph(node_count: usize, edges: &[(usize, usize, usize)]) -> Vec<Vec<usize>> {
    if node_count == 0 {
        return Vec::new();
    }
    let mut weights = HashMap::<(usize, usize), usize>::new();
    for &(from, to, weight) in edges {
        if from >= node_count || to >= node_count || weight == 0 {
            continue;
        }
        *weights
            .entry(if from < to { (from, to) } else { (to, from) })
            .or_default() += weight;
    }

    let mut adjacency = vec![Vec::<(usize, usize)>::new(); node_count];
    for ((from, to), weight) in weights {
        adjacency[from].push((to, weight));
        if from != to {
            adjacency[to].push((from, weight));
        }
    }
    for neighbors in &mut adjacency {
        neighbors.sort_unstable_by_key(|(node, _)| *node);
    }
    let degree: Vec<usize> = adjacency
        .iter()
        .enumerate()
        .map(|(node, neighbors)| {
            neighbors
                .iter()
                .map(|(neighbor, weight)| {
                    if *neighbor == node {
                        *weight * 2
                    } else {
                        *weight
                    }
                })
                .sum()
        })
        .collect();
    let twice_edges: usize = degree.iter().sum();
    let mut community: Vec<usize> = (0..node_count).collect();
    if twice_edges > 0 {
        let mut community_degree: Vec<f64> = degree.iter().map(|weight| *weight as f64).collect();
        let mut links_by_community = HashMap::<usize, usize>::new();
        let mut candidates = Vec::new();
        for _ in 0..MAX_SWEEPS {
            let mut moved = false;
            for node in 0..node_count {
                let node_degree = degree[node] as f64;
                if node_degree == 0.0 {
                    continue;
                }
                let current = community[node];
                community_degree[current] -= node_degree;
                links_by_community.clear();
                for &(neighbor, weight) in &adjacency[node] {
                    if neighbor == node {
                        continue;
                    }
                    *links_by_community.entry(community[neighbor]).or_default() += weight;
                }
                candidates.clear();
                candidates.extend(links_by_community.keys().copied());
                candidates.sort_unstable();

                let mut best = current;
                let mut best_score = modularity_move_score(
                    links_by_community.get(&current).copied().unwrap_or(0),
                    node_degree,
                    community_degree[current],
                    twice_edges as f64,
                );
                for &candidate in &candidates {
                    let score = modularity_move_score(
                        links_by_community[&candidate],
                        node_degree,
                        community_degree[candidate],
                        twice_edges as f64,
                    );
                    if score > best_score + MOVE_EPSILON {
                        best = candidate;
                        best_score = score;
                    }
                }
                community[node] = best;
                community_degree[best] += node_degree;
                moved |= best != current;
            }
            if !moved {
                break;
            }
        }
    }

    let mut by_label = HashMap::<usize, Vec<usize>>::new();
    for (node, label) in community.into_iter().enumerate() {
        by_label.entry(label).or_default().push(node);
    }
    let mut groups = Vec::new();
    for members in by_label.values() {
        let allowed: HashSet<usize> = members.iter().copied().collect();
        let mut visited = HashSet::new();
        for &seed in members {
            if !visited.insert(seed) {
                continue;
            }
            let mut queue = VecDeque::from([seed]);
            let mut group = Vec::new();
            while let Some(node) = queue.pop_front() {
                group.push(node);
                for &(neighbor, _) in &adjacency[node] {
                    if allowed.contains(&neighbor) && visited.insert(neighbor) {
                        queue.push_back(neighbor);
                    }
                }
            }
            group.sort_unstable();
            groups.push(group);
        }
    }
    groups.sort_by(|first, second| {
        second
            .len()
            .cmp(&first.len())
            .then_with(|| first.first().cmp(&second.first()))
    });
    groups
}

fn modularity_move_score(
    edges_into_candidate: usize,
    node_degree: f64,
    candidate_total_degree: f64,
    twice_edges: f64,
) -> f64 {
    edges_into_candidate as f64 - RESOLUTION * node_degree * candidate_total_degree / twice_edges
}

#[cfg(test)]
mod tests {
    use super::{detected_communities, detected_community_hierarchy, partition_weighted_graph};
    use std::collections::{HashMap, HashSet, VecDeque};
    use uuid::Uuid;

    fn id(index: u128) -> Uuid {
        Uuid::from_u128(index)
    }

    fn partition(nodes: &[(Uuid, &str)], edges: &[(Uuid, Uuid)]) -> Vec<Vec<Uuid>> {
        detected_communities(nodes.iter().copied(), edges.iter().copied())
    }

    #[test]
    fn weighted_quotient_partition_uses_distinct_pair_weights_deterministically() {
        let edges = [
            (0, 0, 1),
            (1, 1, 1),
            (2, 2, 1),
            (3, 3, 1),
            (0, 1, 12),
            (1, 2, 1),
            (2, 3, 12),
        ];
        let first = partition_weighted_graph(4, &edges);
        let second = partition_weighted_graph(4, &edges);
        assert_eq!(first, second);
        assert_eq!(first, vec![vec![0, 1], vec![2, 3]]);
    }

    #[test]
    fn community_hierarchy_does_not_merge_dense_communities_on_one_bridge() {
        let nodes: Vec<_> = (0..8).map(|index| (id(index + 1), "entity")).collect();
        let mut edges = Vec::new();
        for start in [0, 4] {
            for left in start..start + 4 {
                for right in left + 1..start + 4 {
                    edges.push((id(left + 1), id(right + 1)));
                }
            }
        }
        edges.push((id(4), id(5)));

        let hierarchy = detected_community_hierarchy(
            nodes.iter().map(|(entity, name)| (*entity, *name)),
            edges.iter().copied(),
        );

        assert_eq!(hierarchy[0].len(), 2);
        assert_eq!(hierarchy.len(), 1);
        assert_total_and_connected(&nodes, &edges, &hierarchy[0]);
    }

    #[test]
    fn community_hierarchy_finds_a_reproducible_parent_partition() {
        let nodes: Vec<_> = (1..=12).map(|index| (id(index), "entity")).collect();
        let edges: Vec<_> = [
            (1, 2),
            (1, 4),
            (1, 5),
            (2, 3),
            (2, 5),
            (2, 10),
            (3, 4),
            (3, 9),
            (3, 11),
            (4, 10),
            (5, 6),
            (5, 7),
            (5, 8),
            (5, 9),
            (5, 10),
            (6, 10),
            (8, 9),
        ]
        .into_iter()
        .map(|(from, to)| (id(from), id(to)))
        .collect();
        let detect = || {
            detected_community_hierarchy(
                nodes.iter().map(|(entity, name)| (*entity, *name)),
                edges.iter().copied(),
            )
        };
        let hierarchy = detect();

        assert_eq!(hierarchy, detect(), "hierarchy is deterministic");
        assert_eq!(hierarchy.len(), 2);
        assert_eq!(
            hierarchy[1].iter().map(Vec::len).collect::<Vec<_>>(),
            [5, 4, 2, 1]
        );
        assert_total_and_connected(&nodes, &edges, &hierarchy[0]);
        assert_total_and_connected(&nodes, &edges, &hierarchy[1]);
    }

    fn assert_total_and_connected(
        nodes: &[(Uuid, &str)],
        edges: &[(Uuid, Uuid)],
        groups: &[Vec<Uuid>],
    ) {
        let known: HashSet<Uuid> = nodes.iter().map(|(id, _)| *id).collect();
        let flattened: Vec<Uuid> = groups.iter().flatten().copied().collect();
        assert_eq!(flattened.len(), nodes.len(), "every entity occurs once");
        assert_eq!(flattened.iter().copied().collect::<HashSet<_>>(), known);

        let mut adjacency: HashMap<Uuid, Vec<Uuid>> =
            known.iter().map(|entity| (*entity, Vec::new())).collect();
        for (from, to) in edges {
            if from != to && known.contains(from) && known.contains(to) {
                adjacency.entry(*from).or_default().push(*to);
                adjacency.entry(*to).or_default().push(*from);
            }
        }
        for group in groups {
            if group.len() < 2 {
                continue;
            }
            let allowed: HashSet<Uuid> = group.iter().copied().collect();
            let mut seen = HashSet::from([group[0]]);
            let mut queue = VecDeque::from([group[0]]);
            while let Some(entity) = queue.pop_front() {
                for neighbor in adjacency.get(&entity).into_iter().flatten() {
                    if allowed.contains(neighbor) && seen.insert(*neighbor) {
                        queue.push_back(*neighbor);
                    }
                }
            }
            assert_eq!(seen, allowed, "each community is connected");
        }
    }

    #[test]
    fn two_cliques_with_bridge_form_separate_connected_communities() {
        let nodes = [
            (id(1), "A1"),
            (id(2), "A2"),
            (id(3), "A3"),
            (id(4), "A4"),
            (id(5), "B1"),
            (id(6), "B2"),
            (id(7), "B3"),
            (id(8), "B4"),
            (id(9), "Isolate"),
        ];
        let mut edges = Vec::new();
        for start in [1, 5] {
            for left in start..start + 4 {
                for right in left + 1..start + 4 {
                    edges.push((id(left), id(right)));
                }
            }
        }
        edges.push((id(4), id(5)));

        let groups = partition(&nodes, &edges);
        assert_eq!(groups.iter().map(Vec::len).collect::<Vec<_>>(), [4, 4, 1]);
        assert!(
            groups
                .iter()
                .any(|group| group.contains(&id(1)) && group.contains(&id(4)))
        );
        assert!(
            groups
                .iter()
                .any(|group| group.contains(&id(5)) && group.contains(&id(8)))
        );
        assert_total_and_connected(&nodes, &edges, &groups);
    }

    #[test]
    fn disconnected_components_and_isolates_remain_separate() {
        let nodes = [
            (id(1), "A"),
            (id(2), "B"),
            (id(3), "C"),
            (id(4), "D"),
            (id(5), "Isolate"),
        ];
        let edges = [(id(1), id(2)), (id(3), id(4))];
        let groups = partition(&nodes, &edges);

        assert_eq!(groups.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2, 1]);
        assert!(
            !groups
                .iter()
                .any(|group| group.contains(&id(1)) && group.contains(&id(3)))
        );
        assert!(
            !groups
                .iter()
                .any(|group| group.contains(&id(2)) && group.contains(&id(4)))
        );
        assert!(groups.iter().any(|group| group.as_slice() == [id(5)]));
        assert_total_and_connected(&nodes, &edges, &groups);
    }

    #[test]
    fn simple_graph_input_ignores_duplicate_reversed_self_and_unknown_edges() {
        let nodes = [(id(1), "A"), (id(2), "B"), (id(3), "C")];
        let simple_edges = [(id(1), id(2)), (id(2), id(3))];
        let noisy_edges = [
            (id(1), id(2)),
            (id(2), id(1)),
            (id(1), id(2)),
            (id(2), id(3)),
            (id(2), id(2)),
            (id(3), id(999)),
        ];
        assert_eq!(
            partition(&nodes, &simple_edges),
            partition(&nodes, &noisy_edges)
        );
    }

    #[test]
    fn duplicate_heavy_edge_permutations_keep_partition_stable() {
        let nodes: Vec<_> = (1..=24).map(|value| (id(value), "entity")).collect();
        let mut edges: Vec<_> = (1..24)
            .map(|value| (id(value), id(value + 1)))
            .chain((1..=24).map(|value| (id(value), id(((value + 7) % 24) + 1))))
            .collect();
        let originals = edges.clone();
        edges.extend(originals.iter().copied().map(|(from, to)| (to, from)));
        edges.extend(originals);
        let expected = partition(&nodes, &edges);

        for rotation in [3, 17, 31, 47] {
            edges.rotate_left(rotation);
            assert_eq!(expected, partition(&nodes, &edges));
        }
        assert_total_and_connected(&nodes, &edges, &expected);
    }

    #[test]
    fn high_degree_hub_releases_oversized_scratch_before_leaf_nodes() {
        let nodes: Vec<_> = (1..=513).map(|value| (id(value), "entity")).collect();
        let mut edges: Vec<_> = (2..=513).map(|value| (id(1), id(value))).collect();
        let reversed: Vec<_> = edges.iter().copied().map(|(from, to)| (to, from)).collect();
        edges.extend(reversed);
        let groups = partition(&nodes, &edges);

        assert_total_and_connected(&nodes, &edges, &groups);
        assert_eq!(partition(&nodes, &edges), groups);
    }

    #[test]
    fn cycles_and_equal_score_ties_are_deterministic_and_connected() {
        let nodes = [(id(4), "D"), (id(2), "B"), (id(1), "A"), (id(3), "C")];
        let edges = [
            (id(1), id(2)),
            (id(2), id(3)),
            (id(3), id(4)),
            (id(4), id(1)),
        ];
        let first = partition(&nodes, &edges);
        let mut reversed_input_nodes = nodes;
        reversed_input_nodes.reverse();
        let mut reversed_input_edges = edges;
        reversed_input_edges.reverse();
        assert_eq!(
            first,
            partition(&reversed_input_nodes, &reversed_input_edges)
        );
        let renamed_nodes = [
            (id(4), "Changed D"),
            (id(2), "Changed B"),
            (id(1), "Changed A"),
            (id(3), "Changed C"),
        ];
        assert_eq!(first, partition(&renamed_nodes, &edges));
        assert_total_and_connected(&nodes, &edges, &first);
    }
}

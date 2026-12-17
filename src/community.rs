//! Deterministic structural community partitioning for chart exploration.
//!
//! Dependency-free deterministic modularity heuristics for chart exploration.
//! The communication hierarchy uses directed modularity with separate
//! in/out strengths, preserves distinct arc direction through quotient levels,
//! and treats undirected links as reciprocal arcs. Repeated records on the
//! same ordered endpoint pair collapse to one structural arc. It is not
//! Louvain or Leiden: it uses local moves, resolution `gamma = 1.0`,
//! UUID-ordered traversal, and at most 50 sweeps. Record frequency remains
//! available to activity summaries but does not change structural membership.
//! Dates, confidence, and relationship type do not affect membership. The
//! legacy simple-graph partition helper remains for undirected analyses.
//! Disconnected fragments sharing a provisional label are split by weak
//! connectivity. Isolates remain singleton communities. These are exploratory
//! structural partitions, not ground-truth social groups.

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
#[cfg(test)]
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

/// Directed modularity hierarchy for communication graphs. Directed links
/// contribute one arc; undirected links contribute one arc in each direction.
/// Each distinct ordered endpoint pair contributes one arc; repeated records
/// do not increase structural weight. Undirected links contribute one arc in
/// each direction. Coarser quotient arcs sum those distinct-arc weights.
/// Community connectivity remains weak connectivity so a one-way
/// communication path can still belong to one inspectable group. Record
/// frequency is retained in separate activity and evidence summaries.
pub(super) fn detected_directed_community_hierarchy<'a, E, L>(
    entities: E,
    edges: L,
) -> Vec<Vec<Vec<Uuid>>>
where
    E: IntoIterator<Item = (Uuid, &'a str)>,
    L: IntoIterator<Item = (Uuid, Uuid, bool)>,
{
    detected_directed_community_hierarchy_with_modularity(entities, edges).0
}

/// Directed modularity hierarchy with the directed modularity of each
/// emitted partition, measured against the original distinct-arc graph.
pub(super) fn detected_directed_community_hierarchy_with_modularity<'a, E, L>(
    entities: E,
    edges: L,
) -> (Vec<Vec<Vec<Uuid>>>, Vec<Option<i32>>)
where
    E: IntoIterator<Item = (Uuid, &'a str)>,
    L: IntoIterator<Item = (Uuid, Uuid, bool)>,
{
    const MAX_LEVELS: usize = 8;

    let entities: Vec<_> = entities.into_iter().collect();
    let mut ordered_entities: Vec<_> = entities.iter().map(|(id, _)| *id).collect();
    ordered_entities.sort_unstable();
    ordered_entities.dedup();
    if ordered_entities.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let id_to_index: HashMap<_, _> = ordered_entities
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, index))
        .collect();
    let mut arcs = HashMap::<(usize, usize), usize>::new();
    for (from, to, directed) in edges {
        let (Some(&from), Some(&to)) = (id_to_index.get(&from), id_to_index.get(&to)) else {
            continue;
        };
        if from == to {
            continue;
        }
        arcs.entry((from, to)).or_insert(1);
        if !directed {
            arcs.entry((to, from)).or_insert(1);
        }
    }
    let mut weighted_arcs: Vec<_> = arcs
        .iter()
        .map(|(&(from, to), &weight)| (from, to, weight))
        .collect();
    weighted_arcs.sort_unstable();
    let base_partition = partition_weighted_directed_graph(ordered_entities.len(), &weighted_arcs);
    let mut modularity_scores = vec![directed_modularity_micros(
        ordered_entities.len(),
        &weighted_arcs,
        &base_partition,
    )];
    let mut current_groups: Vec<Vec<Uuid>> = base_partition
        .iter()
        .map(|members| {
            members
                .iter()
                .map(|&index| ordered_entities[index])
                .collect()
        })
        .collect();
    if current_groups.len() < 2 {
        return (vec![current_groups], modularity_scores);
    }

    let mut levels = vec![current_groups.clone()];
    let mut community_by_entity = HashMap::new();
    for (community, members) in current_groups.iter().enumerate() {
        for entity in members {
            community_by_entity.insert(*entity, community);
        }
    }
    let mut quotient_weights = HashMap::<(usize, usize), usize>::new();
    for ((from, to), weight) in arcs {
        let (Some(&from_entity), Some(&to_entity)) =
            (ordered_entities.get(from), ordered_entities.get(to))
        else {
            continue;
        };
        let (Some(&from), Some(&to)) = (
            community_by_entity.get(&from_entity),
            community_by_entity.get(&to_entity),
        ) else {
            continue;
        };
        *quotient_weights.entry((from, to)).or_default() += weight;
    }

    for _ in 1..MAX_LEVELS {
        let mut weighted_arcs: Vec<_> = quotient_weights
            .iter()
            .map(|(&(from, to), &weight)| (from, to, weight))
            .collect();
        weighted_arcs.sort_unstable();
        let partition = partition_weighted_directed_graph(current_groups.len(), &weighted_arcs);
        if partition.len() >= current_groups.len() || partition.is_empty() {
            break;
        }
        modularity_scores.push(directed_modularity_micros(
            current_groups.len(),
            &weighted_arcs,
            &partition,
        ));
        let mut current_to_next = vec![0; current_groups.len()];
        let mut next_groups = Vec::with_capacity(partition.len());
        for (next_id, children) in partition.iter().enumerate() {
            let mut members = Vec::new();
            for &child in children {
                current_to_next[child] = next_id;
                members.extend(current_groups[child].iter().copied());
            }
            members.sort_unstable();
            next_groups.push(members);
        }
        let mut next_weights = HashMap::<(usize, usize), usize>::new();
        for ((from, to), weight) in quotient_weights {
            *next_weights
                .entry((current_to_next[from], current_to_next[to]))
                .or_default() += weight;
        }
        levels.push(next_groups.clone());
        current_groups = next_groups;
        quotient_weights = next_weights;
    }
    (levels, modularity_scores)
}

/// Directed Leicht–Newman modularity Q, scaled to millionths. The score uses
/// unique weighted arcs and the original graph's in/out strengths; None means
/// the graph has no structural arcs or the supplied partition is incomplete.
pub(super) fn directed_modularity_micros(
    node_count: usize,
    arcs: &[(usize, usize, usize)],
    partition: &[Vec<usize>],
) -> Option<i32> {
    if node_count == 0 || partition.is_empty() {
        return None;
    }
    let mut community_by_node = vec![usize::MAX; node_count];
    for (community, members) in partition.iter().enumerate() {
        for &node in members {
            let slot = community_by_node.get_mut(node)?;
            if *slot != usize::MAX {
                return None;
            }
            *slot = community;
        }
    }
    if community_by_node.contains(&usize::MAX) {
        return None;
    }

    let mut total_weight = 0_u128;
    let mut out_strength = vec![0_u128; partition.len()];
    let mut in_strength = vec![0_u128; partition.len()];
    let mut internal_weight = vec![0_u128; partition.len()];
    for &(from, to, weight) in arcs {
        if weight == 0 {
            continue;
        }
        let (Some(&from_community), Some(&to_community)) =
            (community_by_node.get(from), community_by_node.get(to))
        else {
            continue;
        };
        let weight = weight as u128;
        total_weight = total_weight.saturating_add(weight);
        out_strength[from_community] = out_strength[from_community].saturating_add(weight);
        in_strength[to_community] = in_strength[to_community].saturating_add(weight);
        if from_community == to_community {
            internal_weight[from_community] =
                internal_weight[from_community].saturating_add(weight);
        }
    }
    if total_weight == 0 {
        return None;
    }

    let total_weight = total_weight as f64;
    let total_weight_squared = total_weight * total_weight;
    let modularity = (0..partition.len())
        .map(|community| {
            internal_weight[community] as f64 / total_weight
                - (out_strength[community] as f64 * in_strength[community] as f64)
                    / total_weight_squared
        })
        .sum::<f64>();
    Some((modularity * 1_000_000.0).round() as i32)
}

/// Greedy directed modularity local moves (Leicht–Newman form) over a weighted
/// arc list. The null model uses separate in/out strengths; candidate links
/// count arcs in both directions. Final labels are split by weak connectivity.
fn partition_weighted_directed_graph(
    node_count: usize,
    arcs: &[(usize, usize, usize)],
) -> Vec<Vec<usize>> {
    if node_count == 0 {
        return Vec::new();
    }
    let mut weights = HashMap::<(usize, usize), usize>::new();
    for &(from, to, weight) in arcs {
        if from < node_count && to < node_count && weight > 0 {
            *weights.entry((from, to)).or_default() += weight;
        }
    }
    let mut outgoing = vec![Vec::<(usize, usize)>::new(); node_count];
    let mut incoming = vec![Vec::<(usize, usize)>::new(); node_count];
    let mut out_degree = vec![0_usize; node_count];
    let mut in_degree = vec![0_usize; node_count];
    for ((from, to), weight) in weights {
        outgoing[from].push((to, weight));
        incoming[to].push((from, weight));
        out_degree[from] = out_degree[from].saturating_add(weight);
        in_degree[to] = in_degree[to].saturating_add(weight);
    }
    for neighbors in outgoing.iter_mut().chain(incoming.iter_mut()) {
        neighbors.sort_unstable_by_key(|(neighbor, _)| *neighbor);
    }
    let total_weight: usize = out_degree.iter().sum();
    let mut community = (0..node_count).collect::<Vec<_>>();
    if total_weight > 0 {
        let mut community_out: Vec<f64> = out_degree.iter().map(|&degree| degree as f64).collect();
        let mut community_in: Vec<f64> = in_degree.iter().map(|&degree| degree as f64).collect();
        let mut links_by_community = HashMap::<usize, usize>::new();
        let mut candidates = Vec::new();
        for _ in 0..MAX_SWEEPS {
            let mut moved = false;
            for node in 0..node_count {
                let old = community[node];
                let node_out = out_degree[node] as f64;
                let node_in = in_degree[node] as f64;
                community_out[old] -= node_out;
                community_in[old] -= node_in;
                links_by_community.clear();
                for &(neighbor, weight) in &outgoing[node] {
                    if neighbor == node {
                        continue;
                    }
                    *links_by_community.entry(community[neighbor]).or_default() += weight;
                }
                for &(neighbor, weight) in &incoming[node] {
                    if neighbor == node {
                        continue;
                    }
                    *links_by_community.entry(community[neighbor]).or_default() += weight;
                }
                candidates.clear();
                candidates.extend(links_by_community.keys().copied());
                candidates.sort_unstable();
                let score = |candidate: usize| {
                    links_by_community.get(&candidate).copied().unwrap_or(0) as f64
                        - RESOLUTION
                            * (node_out * community_in[candidate]
                                + node_in * community_out[candidate])
                            / total_weight as f64
                };
                let mut best = old;
                let mut best_score = score(old);
                for &candidate in &candidates {
                    let candidate_score = score(candidate);
                    if candidate_score > best_score + MOVE_EPSILON {
                        best = candidate;
                        best_score = candidate_score;
                    }
                }
                community[node] = best;
                community_out[best] += node_out;
                community_in[best] += node_in;
                moved |= best != old;
            }
            if !moved {
                break;
            }
        }
    }

    let mut weak_neighbors = vec![Vec::new(); node_count];
    for (from, neighbors) in outgoing.iter().enumerate() {
        for &(to, _) in neighbors {
            weak_neighbors[from].push(to);
            weak_neighbors[to].push(from);
        }
    }
    for neighbors in &mut weak_neighbors {
        neighbors.sort_unstable();
        neighbors.dedup();
    }
    let mut by_label = HashMap::<usize, Vec<usize>>::new();
    for (node, label) in community.into_iter().enumerate() {
        by_label.entry(label).or_default().push(node);
    }
    let mut groups = Vec::new();
    for members in by_label.values() {
        let allowed: HashSet<_> = members.iter().copied().collect();
        let mut visited = HashSet::new();
        for &seed in members {
            if !visited.insert(seed) {
                continue;
            }
            let mut queue = VecDeque::from([seed]);
            let mut group = Vec::new();
            while let Some(node) = queue.pop_front() {
                group.push(node);
                for &neighbor in &weak_neighbors[node] {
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

#[cfg(test)]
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
    use super::{
        detected_communities, detected_community_hierarchy, detected_directed_community_hierarchy,
        detected_directed_community_hierarchy_with_modularity, directed_modularity_micros,
        partition_weighted_directed_graph, partition_weighted_graph,
    };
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
    fn directed_modularity_keeps_one_way_star_arcs_distinct_and_transpose_stable() {
        let nodes: Vec<_> = (1..=4).map(|index| (id(index), "entity")).collect();
        let outgoing = [
            (id(1), id(2), true),
            (id(1), id(3), true),
            (id(1), id(4), true),
        ];
        let incoming: Vec<_> = outgoing
            .iter()
            .map(|&(from, to, directed)| (to, from, directed))
            .collect();
        let detect = |edges: &[(Uuid, Uuid, bool)]| {
            detected_directed_community_hierarchy(
                nodes.iter().map(|(entity, name)| (*entity, *name)),
                edges.iter().copied(),
            )
        };

        let outward = detect(&outgoing);
        let inward = detect(&incoming);
        assert_eq!(outward, inward, "transposing all arcs preserves modularity");
        assert_eq!(outward[0].len(), 4, "a one-way star has no dense module");
        let undirected = detected_communities(
            nodes.iter().map(|(entity, name)| (*entity, *name)),
            outgoing.iter().map(|&(from, to, _)| (from, to)),
        );
        assert_ne!(outward[0], undirected, "direction changes the partition");
    }

    #[test]
    fn directed_hierarchy_is_deterministic_and_preserves_reciprocity() {
        let nodes: Vec<_> = (1..=6).map(|index| (id(index), "entity")).collect();
        let arcs = [
            (id(1), id(2), true),
            (id(1), id(2), true),
            (id(2), id(1), true),
            (id(3), id(4), false),
            (id(5), id(6), true),
        ];
        let hierarchy = detected_directed_community_hierarchy(
            nodes.iter().map(|(entity, name)| (*entity, *name)),
            arcs,
        );
        let flattened: HashSet<_> = hierarchy[0].iter().flatten().copied().collect();
        assert_eq!(flattened, nodes.iter().map(|(entity, _)| *entity).collect());
        assert!(hierarchy[0].iter().all(|group| !group.is_empty()));
        assert_eq!(
            detected_directed_community_hierarchy(
                nodes.iter().map(|(entity, name)| (*entity, *name)),
                [
                    (id(1), id(2), true),
                    (id(2), id(1), true),
                    (id(3), id(4), false),
                    (id(5), id(6), true),
                ],
            ),
            hierarchy,
            "repeated directed records do not perturb the result"
        );
        assert_eq!(
            detected_directed_community_hierarchy(
                nodes.iter().map(|(entity, name)| (*entity, *name)),
                arcs.into_iter().rev(),
            ),
            hierarchy,
            "arc insertion order does not perturb the result"
        );
    }

    #[test]
    fn directed_hierarchy_uses_distinct_arcs_not_record_frequency() {
        let nodes: Vec<_> = (1..=8).map(|index| (id(index), "entity")).collect();
        let mut unique_arcs = Vec::new();
        for module_start in [1, 5] {
            for from in module_start..module_start + 4 {
                for to in module_start..module_start + 4 {
                    if from != to {
                        unique_arcs.push((id(from), id(to), true));
                    }
                }
            }
        }
        unique_arcs.push((id(4), id(5), true));
        let baseline = detected_directed_community_hierarchy(
            nodes.iter().map(|(entity, name)| (*entity, *name)),
            unique_arcs.iter().copied(),
        );
        let mut duplicate_heavy = unique_arcs.clone();
        duplicate_heavy.extend(std::iter::repeat_n((id(4), id(5), true), 100));
        let repeated = detected_directed_community_hierarchy(
            nodes.iter().map(|(entity, name)| (*entity, *name)),
            duplicate_heavy,
        );
        assert_eq!(baseline, repeated);
        assert_eq!(baseline[0].len(), 2, "the two dense modules stay distinct");
    }

    #[test]
    fn directed_modularity_matches_disconnected_reciprocal_pairs() {
        let arcs = [(0, 1, 1), (1, 0, 1), (2, 3, 1), (3, 2, 1)];
        assert_eq!(
            directed_modularity_micros(4, &arcs, &[vec![0, 1], vec![2, 3]]),
            Some(500_000),
            "two isolated reciprocal pairs have Q=0.5 under the directed null model"
        );
        assert_eq!(
            directed_modularity_micros(4, &arcs, &[vec![0, 1, 2, 3]]),
            Some(0),
            "placing every node in one group has Q=0"
        );
        assert_eq!(
            directed_modularity_micros(4, &[], &[vec![0, 1, 2, 3]]),
            None,
            "an edgeless graph has no defined modularity score"
        );
    }

    #[test]
    fn directed_hierarchy_reports_modularity_from_distinct_arcs() {
        let nodes: Vec<_> = (1..=4).map(|index| (id(index), "entity")).collect();
        let edges = [
            (id(1), id(2), true),
            (id(2), id(1), true),
            (id(3), id(4), false),
        ];
        let (hierarchy, scores) = detected_directed_community_hierarchy_with_modularity(
            nodes.iter().map(|(entity, name)| (*entity, *name)),
            edges,
        );
        assert_eq!(hierarchy[0].len(), 2);
        assert_eq!(scores, vec![Some(500_000)]);

        let (repeated_hierarchy, repeated_scores) =
            detected_directed_community_hierarchy_with_modularity(
                nodes.iter().map(|(entity, name)| (*entity, *name)),
                [
                    (id(1), id(2), true),
                    (id(2), id(1), true),
                    (id(3), id(4), false),
                    (id(1), id(2), true),
                ],
            );
        assert_eq!(repeated_hierarchy, hierarchy);
        assert_eq!(repeated_scores, scores);
    }

    #[test]
    fn directed_weighted_modularity_uses_relationship_strength_against_a_bridge() {
        let strong_silos = [
            (0, 1, 8),
            (1, 0, 8),
            (2, 3, 8),
            (3, 2, 8),
            (1, 2, 1),
            (2, 1, 1),
        ];
        let dominant_bridge = [
            (0, 1, 8),
            (1, 0, 8),
            (2, 3, 8),
            (3, 2, 8),
            (1, 2, 40),
            (2, 1, 40),
        ];
        assert_eq!(
            partition_weighted_directed_graph(4, &strong_silos),
            vec![vec![0, 1], vec![2, 3]],
            "a weak bridge does not absorb two dense reciprocal groups"
        );
        assert_eq!(
            partition_weighted_directed_graph(4, &dominant_bridge),
            vec![vec![0, 1, 2, 3]],
            "high relationship volume changes the modularity grouping"
        );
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

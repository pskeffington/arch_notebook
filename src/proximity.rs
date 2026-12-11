//! Origin-centered contact groups derived from shortest-hop distance.
//!
//! Entities at the same hop distance are grouped into weakly connected
//! components of that layer. Cross-group summaries retain relationship-record
//! indices so analysts can return from an aggregate to the original records.

use std::collections::{HashMap, HashSet, VecDeque};

use uuid::Uuid;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Analysis {
    pub layers: Vec<Vec<Uuid>>,
    pub groups: Vec<ContactGroup>,
    pub hop_summaries: Vec<HopGroupSummary>,
    pub interactions: Vec<GroupInteraction>,
    pub proxies: Vec<GroupProxy>,
    pub cross_group_relationship_record_count: usize,
    pub map_hops: Vec<usize>,
    pub map_groups_by_column: Vec<Vec<usize>>,
    pub map_group_indices: Vec<usize>,
    pub map_interaction_indices: Vec<usize>,
    pub expanded_map_interaction_indices: Vec<Vec<usize>>,
    pub reachable_entity_count: usize,
    pub unreachable_entity_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ContactGroup {
    pub hop_distance: usize,
    pub members: Vec<Uuid>,
    pub internal_record_count: usize,
    pub contains_cross_group_proxy: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct GroupInteraction {
    pub first_group: usize,
    pub second_group: usize,
    pub relationship_record_count: usize,
    pub distinct_endpoint_pair_count: usize,
    pub first_to_second_record_count: usize,
    pub second_to_first_record_count: usize,
    pub undirected_record_count: usize,
    pub link_indices: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct GroupProxy {
    pub entity_id: Uuid,
    pub distinct_group_contacts: usize,
    pub distinct_counterpart_entities: usize,
    pub relationship_record_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct HopGroupSummary {
    pub group_count: usize,
    pub contact_count: usize,
    pub entity_count: usize,
}

/// Summarize each hop in one pass so the topology pane stays linear in the
/// number of groups, even when an origin has a very deep contact chain.
pub(super) fn summarize_hop_groups(
    groups: &[ContactGroup],
    expanded_contacts: &[Vec<usize>],
    layers: &[Vec<Uuid>],
) -> Vec<HopGroupSummary> {
    let hop_count = groups
        .iter()
        .map(|group| group.hop_distance)
        .max()
        .map_or(0, |distance| distance + 1);
    let mut summaries = vec![HopGroupSummary::default(); hop_count];
    for (group_index, group) in groups.iter().enumerate() {
        let summary = &mut summaries[group.hop_distance];
        summary.group_count += 1;
        summary.contact_count += expanded_contacts.get(group_index).map_or(0, Vec::len);
    }
    for (hop, summary) in summaries.iter_mut().enumerate() {
        summary.entity_count = if hop == 0 {
            usize::from(summary.group_count > 0)
        } else {
            layers.get(hop - 1).map_or(0, Vec::len)
        };
    }
    summaries
}

fn sample_group_map(
    groups: &[ContactGroup],
    max_groups: usize,
    max_hops: usize,
) -> (Vec<usize>, Vec<Vec<usize>>) {
    if groups.is_empty() || max_groups == 0 || max_hops == 0 {
        return (Vec::new(), Vec::new());
    }

    let hop_count = groups.last().map_or(0, |group| group.hop_distance + 1);
    // Keep displayed layers contiguous from the origin. Sampling distant
    // layers at regular intervals can leave every route between columns out of
    // the map because shortest-path edges connect only equal or adjacent hops.
    let displayed_hops: Vec<usize> = (0..hop_count.min(max_hops)).collect();
    let mut groups_by_hop = vec![Vec::new(); hop_count];
    for (group_index, group) in groups.iter().enumerate() {
        groups_by_hop[group.hop_distance].push(group_index);
    }
    for group_indices in &mut groups_by_hop {
        group_indices.sort_by(|first_index, second_index| {
            let first = &groups[*first_index];
            let second = &groups[*second_index];
            second
                .contains_cross_group_proxy
                .cmp(&first.contains_cross_group_proxy)
                .then_with(|| second.members.len().cmp(&first.members.len()))
                .then_with(|| first_index.cmp(second_index))
        });
    }

    let mut visible_groups_by_column = vec![Vec::new(); displayed_hops.len()];
    let mut group_cursors = vec![0; displayed_hops.len()];
    let mut visible_group_count = 0;
    loop {
        let mut found_group = false;
        for (column, hop) in displayed_hops.iter().copied().enumerate() {
            if visible_group_count >= max_groups {
                break;
            }
            if let Some(group_index) = groups_by_hop[hop].get(group_cursors[column]).copied() {
                visible_groups_by_column[column].push(group_index);
                group_cursors[column] += 1;
                visible_group_count += 1;
                found_group = true;
            }
        }
        if !found_group || visible_group_count >= max_groups {
            break;
        }
    }

    (displayed_hops, visible_groups_by_column)
}

/// Reorder sampled hop columns using neighboring group rows to reduce edge
/// crossings. Initial proxy/size priority remains the stable tie-break order.
fn reorder_map_groups_by_connections(
    groups_by_column: &mut [Vec<usize>],
    interactions: &[GroupInteraction],
) {
    if groups_by_column.len() < 2 {
        return;
    }
    let sampled_groups: HashSet<usize> = groups_by_column.iter().flatten().copied().collect();
    let mut neighbors = HashMap::<usize, Vec<usize>>::new();
    for interaction in interactions {
        if sampled_groups.contains(&interaction.first_group)
            && sampled_groups.contains(&interaction.second_group)
        {
            neighbors
                .entry(interaction.first_group)
                .or_default()
                .push(interaction.second_group);
            neighbors
                .entry(interaction.second_group)
                .or_default()
                .push(interaction.first_group);
        }
    }

    for _ in 0..4 {
        for column in 1..groups_by_column.len() {
            reorder_map_column(column, groups_by_column, &neighbors);
        }
        for column in (0..groups_by_column.len() - 1).rev() {
            reorder_map_column(column, groups_by_column, &neighbors);
        }
    }
}

fn reorder_map_column(
    column: usize,
    groups_by_column: &mut [Vec<usize>],
    neighbors: &HashMap<usize, Vec<usize>>,
) {
    let row_by_group: HashMap<usize, usize> = groups_by_column
        .iter()
        .flat_map(|groups| groups.iter().enumerate())
        .map(|(row, group)| (*group, row))
        .collect();
    let original_order: HashMap<usize, usize> = groups_by_column[column]
        .iter()
        .enumerate()
        .map(|(row, group)| (*group, row))
        .collect();
    groups_by_column[column].sort_by(|first, second| {
        let barycenter = |group: &usize| {
            let (sum, count) = neighbors
                .get(group)
                .into_iter()
                .flatten()
                .filter_map(|neighbor| row_by_group.get(neighbor).copied())
                .fold((0usize, 0usize), |(sum, count), row| (sum + row, count + 1));
            if count == 0 {
                original_order[group] as f64
            } else {
                sum as f64 / count as f64
            }
        };
        barycenter(first)
            .total_cmp(&barycenter(second))
            .then_with(|| original_order[first].cmp(&original_order[second]))
    });
}

#[cfg(test)]
pub(super) fn clinton_scale_silo_mesh_fixture() -> (
    Vec<(Uuid, String)>,
    Vec<(Uuid, Uuid, bool)>,
    Uuid,
    Vec<Uuid>,
    Vec<Vec<Uuid>>,
) {
    const ENTITY_COUNT: usize = 2_813;
    const RECORD_COUNT: usize = 6_173;
    const SILO_COUNT: usize = 8;
    const MEMBERS_PER_SILO: usize = 350;
    let id = |value: u128| Uuid::from_u128(value);
    let mut entities = Vec::with_capacity(ENTITY_COUNT);
    let origin = id(1);
    entities.push((origin, "Synthetic central office".to_owned()));
    let brokers: Vec<_> = (0..SILO_COUNT)
        .map(|index| {
            let broker = id(index as u128 + 2);
            entities.push((broker, format!("Synthetic broker {index}")));
            broker
        })
        .collect();
    let silos: Vec<Vec<Uuid>> = (0..SILO_COUNT)
        .map(|silo| {
            (0..MEMBERS_PER_SILO)
                .map(|member| {
                    let entity_id = id((SILO_COUNT + 2 + silo * MEMBERS_PER_SILO + member) as u128);
                    entities.push((entity_id, format!("Synthetic silo {silo} member {member}")));
                    entity_id
                })
                .collect()
        })
        .collect();
    for index in entities.len()..ENTITY_COUNT {
        let entity_id = id(index as u128 + 1);
        entities.push((entity_id, format!("Synthetic isolate {index}")));
    }

    let mut links = Vec::with_capacity(RECORD_COUNT);
    for broker in &brokers {
        links.push((origin, *broker, true));
    }
    for (silo_index, members) in silos.iter().enumerate() {
        let broker = brokers[silo_index];
        for member in members {
            links.push((broker, *member, true));
        }
        for pair in members.windows(2) {
            links.push((pair[0], pair[1], false));
        }
        // Sparse inter-silo messages model brokers routing across otherwise
        // separate communities without merging same-hop groups.
        for target_silo in 0..SILO_COUNT {
            if target_silo != silo_index {
                links.push((broker, silos[target_silo][silo_index], false));
            }
        }
    }
    let unique_record_count = links.len();
    while links.len() < RECORD_COUNT {
        let (from, to, directed) = links[(links.len() - unique_record_count) % unique_record_count];
        links.push((from, to, !directed));
    }
    assert_eq!(entities.len(), ENTITY_COUNT);
    assert_eq!(unique_record_count, 5_656);
    assert_eq!(links.len(), RECORD_COUNT);
    (entities, links, origin, brokers, silos)
}

/// Build a deterministic, undirected and unweighted contact roll-up from an
/// origin. Directions and parallel records do not alter hop distance or group
/// membership; cross-group summaries still preserve direction and every link
/// record. Unknown endpoints and self-links are excluded from the topology.
pub(super) fn analyze<'a, E, L>(entities: E, links: L, origin: Uuid) -> Analysis
where
    E: IntoIterator<Item = (Uuid, &'a str)>,
    L: IntoIterator<Item = (Uuid, Uuid, bool)>,
{
    let names: HashMap<Uuid, String> = entities
        .into_iter()
        .map(|(id, name)| (id, name.to_lowercase()))
        .collect();
    let entity_count = names.len();
    if !names.contains_key(&origin) {
        return Analysis {
            unreachable_entity_count: entity_count,
            ..Default::default()
        };
    }

    let mut adjacency: HashMap<Uuid, Vec<Uuid>> =
        names.keys().map(|id| (*id, Vec::new())).collect();
    let links: Vec<(Uuid, Uuid, bool)> = links.into_iter().collect();
    for (from, to, _) in &links {
        if from == to || !adjacency.contains_key(from) || !adjacency.contains_key(to) {
            continue;
        }
        adjacency.entry(*from).or_default().push(*to);
        adjacency.entry(*to).or_default().push(*from);
    }
    for neighbors in adjacency.values_mut() {
        neighbors.sort_unstable();
        neighbors.dedup();
    }

    let mut distances = HashMap::from([(origin, 0usize)]);
    let mut queue = VecDeque::from([origin]);
    let mut max_distance = 0;
    while let Some(current) = queue.pop_front() {
        let distance = distances[&current];
        for neighbor in adjacency.get(&current).into_iter().flatten() {
            if distances.contains_key(neighbor) {
                continue;
            }
            let next_distance = distance + 1;
            distances.insert(*neighbor, next_distance);
            max_distance = max_distance.max(next_distance);
            queue.push_back(*neighbor);
        }
    }

    let entity_order = |first: &Uuid, second: &Uuid| {
        names
            .get(first)
            .cmp(&names.get(second))
            .then_with(|| first.cmp(second))
    };
    let mut layers = vec![Vec::new(); max_distance];
    for (id, distance) in &distances {
        if *distance > 0 {
            layers[*distance - 1].push(*id);
        }
    }
    for layer in &mut layers {
        layer.sort_by(entity_order);
    }

    let mut ordered_by_distance = Vec::with_capacity(max_distance + 1);
    ordered_by_distance.push(vec![origin]);
    ordered_by_distance.extend(layers.iter().cloned());
    for members in &mut ordered_by_distance {
        members.sort_by(entity_order);
    }
    let mut groups = Vec::new();
    let mut group_by_entity = HashMap::new();
    for (distance, members) in ordered_by_distance.iter_mut().enumerate() {
        let allowed: HashSet<Uuid> = members.iter().copied().collect();
        let mut visited = HashSet::new();
        for seed in members.iter().copied() {
            if !visited.insert(seed) {
                continue;
            }
            let mut component = Vec::new();
            let mut queue = VecDeque::from([seed]);
            while let Some(current) = queue.pop_front() {
                component.push(current);
                for neighbor in adjacency.get(&current).into_iter().flatten() {
                    if allowed.contains(neighbor) && visited.insert(*neighbor) {
                        queue.push_back(*neighbor);
                    }
                }
            }
            component.sort_by(entity_order);
            let group_index = groups.len();
            for id in &component {
                group_by_entity.insert(*id, group_index);
            }
            groups.push(ContactGroup {
                hop_distance: distance,
                members: component,
                internal_record_count: 0,
                contains_cross_group_proxy: false,
            });
        }
    }

    let mut interactions: HashMap<(usize, usize), GroupInteraction> = HashMap::new();
    let mut endpoint_pairs: HashMap<(usize, usize), HashSet<(Uuid, Uuid)>> = HashMap::new();
    let mut proxy_groups: HashMap<Uuid, HashSet<usize>> = HashMap::new();
    let mut proxy_neighbors: HashMap<Uuid, HashSet<Uuid>> = HashMap::new();
    let mut proxy_records: HashMap<Uuid, usize> = HashMap::new();

    for (link_index, (from, to, directed)) in links.iter().copied().enumerate() {
        let (Some(&from_group), Some(&to_group)) =
            (group_by_entity.get(&from), group_by_entity.get(&to))
        else {
            continue;
        };
        if from_group == to_group {
            groups[from_group].internal_record_count += 1;
            continue;
        }

        let (first_group, second_group) = if from_group < to_group {
            (from_group, to_group)
        } else {
            (to_group, from_group)
        };
        let interaction = interactions
            .entry((first_group, second_group))
            .or_insert_with(|| GroupInteraction {
                first_group,
                second_group,
                ..Default::default()
            });
        interaction.relationship_record_count += 1;
        interaction.link_indices.push(link_index);
        if directed {
            if from_group == first_group {
                interaction.first_to_second_record_count += 1;
            } else {
                interaction.second_to_first_record_count += 1;
            }
        } else {
            interaction.undirected_record_count += 1;
        }

        let endpoint_pair = if from < to { (from, to) } else { (to, from) };
        endpoint_pairs
            .entry((first_group, second_group))
            .or_default()
            .insert(endpoint_pair);

        proxy_groups.entry(from).or_default().insert(to_group);
        proxy_groups.entry(to).or_default().insert(from_group);
        proxy_neighbors.entry(from).or_default().insert(to);
        proxy_neighbors.entry(to).or_default().insert(from);
        *proxy_records.entry(from).or_default() += 1;
        *proxy_records.entry(to).or_default() += 1;
    }

    let mut interactions: Vec<GroupInteraction> = interactions
        .into_iter()
        .map(|(key, mut interaction)| {
            interaction.distinct_endpoint_pair_count =
                endpoint_pairs.get(&key).map_or(0, HashSet::len);
            interaction.link_indices.sort_unstable();
            interaction
        })
        .collect();
    interactions.sort_by(|first, second| {
        groups[first.first_group]
            .hop_distance
            .cmp(&groups[second.first_group].hop_distance)
            .then_with(|| {
                groups[first.second_group]
                    .hop_distance
                    .cmp(&groups[second.second_group].hop_distance)
            })
            .then_with(|| first.first_group.cmp(&second.first_group))
            .then_with(|| first.second_group.cmp(&second.second_group))
    });

    let mut proxies: Vec<GroupProxy> = proxy_groups
        .into_iter()
        .filter_map(|(entity_id, contact_groups)| {
            (contact_groups.len() >= 2).then(|| GroupProxy {
                entity_id,
                distinct_group_contacts: contact_groups.len(),
                distinct_counterpart_entities: proxy_neighbors
                    .get(&entity_id)
                    .map_or(0, HashSet::len),
                relationship_record_count: proxy_records.get(&entity_id).copied().unwrap_or(0),
            })
        })
        .collect();
    proxies.sort_by(|first, second| {
        second
            .distinct_group_contacts
            .cmp(&first.distinct_group_contacts)
            .then_with(|| {
                second
                    .distinct_counterpart_entities
                    .cmp(&first.distinct_counterpart_entities)
            })
            .then_with(|| {
                second
                    .relationship_record_count
                    .cmp(&first.relationship_record_count)
            })
            .then_with(|| entity_order(&first.entity_id, &second.entity_id))
    });

    let proxy_entities: HashSet<Uuid> = proxies.iter().map(|proxy| proxy.entity_id).collect();
    for group in &mut groups {
        group.contains_cross_group_proxy = group
            .members
            .iter()
            .any(|member| proxy_entities.contains(member));
    }
    let (map_hops, mut map_groups_by_column) = sample_group_map(&groups, 48, 40);
    reorder_map_groups_by_connections(&mut map_groups_by_column, &interactions);
    let map_group_indices: Vec<usize> = map_groups_by_column.iter().flatten().copied().collect();
    let map_group_set: HashSet<usize> = map_group_indices.iter().copied().collect();
    let map_interaction_indices = interactions
        .iter()
        .enumerate()
        .filter_map(|(index, interaction)| {
            (map_group_set.contains(&interaction.first_group)
                && map_group_set.contains(&interaction.second_group))
            .then_some(index)
        })
        .collect();
    let mut expanded_map_interaction_indices = vec![Vec::new(); groups.len()];
    for (interaction_index, interaction) in interactions.iter().enumerate() {
        expanded_map_interaction_indices[interaction.first_group].push(interaction_index);
        expanded_map_interaction_indices[interaction.second_group].push(interaction_index);
    }
    let cross_group_relationship_record_count = interactions
        .iter()
        .map(|interaction| interaction.relationship_record_count)
        .sum();
    let hop_summaries = summarize_hop_groups(&groups, &expanded_map_interaction_indices, &layers);

    Analysis {
        layers,
        groups,
        hop_summaries,
        interactions,
        proxies,
        cross_group_relationship_record_count,
        map_hops,
        map_groups_by_column,
        map_group_indices,
        map_interaction_indices,
        expanded_map_interaction_indices,
        reachable_entity_count: distances.len(),
        unreachable_entity_count: entity_count.saturating_sub(distances.len()),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::analyze;
    use super::{
        ContactGroup, GroupInteraction, reorder_map_groups_by_connections, sample_group_map,
        summarize_hop_groups,
    };
    use uuid::Uuid;

    fn id(value: u128) -> Uuid {
        Uuid::from_u128(value)
    }

    fn sampled_contact_crossings(
        columns: &[Vec<usize>],
        interactions: &[GroupInteraction],
    ) -> usize {
        let positions: HashMap<usize, (i128, i128)> = columns
            .iter()
            .enumerate()
            .flat_map(|(column, groups)| {
                groups
                    .iter()
                    .enumerate()
                    .map(move |(row, group)| (*group, (column as i128, row as i128)))
            })
            .collect();
        let orient = |a: (i128, i128), b: (i128, i128), c: (i128, i128)| {
            (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
        };
        let mut crossings = 0;
        for first in 0..interactions.len() {
            let left = &interactions[first];
            let (Some(&a), Some(&b)) = (
                positions.get(&left.first_group),
                positions.get(&left.second_group),
            ) else {
                continue;
            };
            for right in &interactions[first + 1..] {
                if left.first_group == right.first_group
                    || left.first_group == right.second_group
                    || left.second_group == right.first_group
                    || left.second_group == right.second_group
                {
                    continue;
                }
                let (Some(&c), Some(&d)) = (
                    positions.get(&right.first_group),
                    positions.get(&right.second_group),
                ) else {
                    continue;
                };
                let ab_c = orient(a, b, c);
                let ab_d = orient(a, b, d);
                let cd_a = orient(c, d, a);
                let cd_b = orient(c, d, b);
                if ((ab_c < 0 && ab_d > 0) || (ab_c > 0 && ab_d < 0))
                    && ((cd_a < 0 && cd_b > 0) || (cd_a > 0 && cd_b < 0))
                {
                    crossings += 1;
                }
            }
        }
        crossings
    }

    #[test]
    fn origin_layers_condense_same_layer_contacts_and_rank_cross_group_proxies() {
        let entities = [
            (id(1), "Origin"),
            (id(2), "Peer A"),
            (id(3), "Peer B"),
            (id(4), "Outer A"),
            (id(5), "Outer B"),
            (id(6), "Isolate"),
        ];
        let links = [
            (id(1), id(2), true),
            (id(1), id(3), false),
            (id(2), id(3), true),
            (id(2), id(4), true),
            (id(2), id(4), false),
            (id(2), id(5), true),
            (id(3), id(5), false),
            (id(5), id(5), true),
            (id(5), id(999), true),
        ];

        let analysis = analyze(entities, links, id(1));
        assert_eq!(analysis.reachable_entity_count, 5);
        assert_eq!(analysis.unreachable_entity_count, 1);
        assert_eq!(
            analysis.layers,
            vec![vec![id(2), id(3)], vec![id(4), id(5)]]
        );
        assert_eq!(analysis.groups.len(), 4);
        assert_eq!(analysis.groups[0].members, vec![id(1)]);
        assert_eq!(analysis.groups[1].members, vec![id(2), id(3)]);
        assert_eq!(analysis.groups[1].internal_record_count, 1);
        assert_eq!(analysis.groups[2].members, vec![id(4)]);
        assert_eq!(analysis.groups[3].members, vec![id(5)]);

        let contact_pair = analysis
            .interactions
            .iter()
            .find(|interaction| interaction.first_group == 1 && interaction.second_group == 2)
            .expect("peer group contacts outer group");
        assert_eq!(contact_pair.relationship_record_count, 2);
        assert_eq!(contact_pair.distinct_endpoint_pair_count, 1);
        assert_eq!(contact_pair.first_to_second_record_count, 1);
        assert_eq!(contact_pair.undirected_record_count, 1);
        assert_eq!(contact_pair.link_indices, vec![3, 4]);

        let proxy = analysis
            .proxies
            .first()
            .expect("cross-group proxy is ranked");
        assert_eq!(proxy.entity_id, id(2));
        assert_eq!(proxy.distinct_group_contacts, 3);
        assert_eq!(proxy.distinct_counterpart_entities, 3);
        assert_eq!(proxy.relationship_record_count, 4);
        assert!(analysis.groups[1].contains_cross_group_proxy);
        assert_eq!(analysis.map_group_indices, vec![0, 1, 2, 3]);
        assert_eq!(
            analysis.map_interaction_indices.len(),
            analysis.interactions.len()
        );
        assert_eq!(
            analysis.cross_group_relationship_record_count,
            analysis
                .interactions
                .iter()
                .map(|interaction| interaction.relationship_record_count)
                .sum::<usize>()
        );
    }

    #[test]
    fn clinton_scale_synthetic_hubs_and_parallel_records_condense_into_bounded_map() {
        const REACHABLE_ENTITIES: usize = 2_128;
        const TOTAL_ENTITIES: usize = 2_813;
        const HOP_COUNT: usize = 10;
        const LAYER_GROUPS: usize = 64;
        const GROUP_COUNT: usize = 1 + LAYER_GROUPS * (HOP_COUNT - 1);
        const TARGET_RECORDS: usize = 6_173;
        let extra_members = REACHABLE_ENTITIES - 1 - 3 * (GROUP_COUNT - 1);

        let mut entities = Vec::with_capacity(TOTAL_ENTITIES);
        let mut groups_by_hop: Vec<Vec<Vec<Uuid>>> = vec![Vec::new(); HOP_COUNT];
        let mut next_id = 1u128;
        let mut non_origin_group_ordinal = 0usize;

        for (hop, groups) in groups_by_hop.iter_mut().enumerate() {
            let group_count = if hop == 0 { 1 } else { LAYER_GROUPS };
            for _ in 0..group_count {
                let member_count = if hop == 0 {
                    1
                } else {
                    let member_count = 3 + usize::from(non_origin_group_ordinal < extra_members);
                    non_origin_group_ordinal += 1;
                    member_count
                };
                let mut members = Vec::with_capacity(member_count);
                for _ in 0..member_count {
                    let id = id(next_id);
                    next_id += 1;
                    entities.push((id, format!("Synthetic entity {id}")));
                    members.push(id);
                }
                groups.push(members);
            }
        }
        assert_eq!(non_origin_group_ordinal, GROUP_COUNT - 1);
        assert_eq!(entities.len(), REACHABLE_ENTITIES);
        for _ in REACHABLE_ENTITIES..TOTAL_ENTITIES {
            let id = id(next_id);
            next_id += 1;
            entities.push((id, format!("Synthetic isolate {id}")));
        }

        let origin = groups_by_hop[0][0][0];
        let mut links = Vec::with_capacity(TARGET_RECORDS);
        // Intralayer spokes connect each group; shared parent edges keep its members at one hop.
        for group in groups_by_hop.iter().flatten() {
            for member in group.iter().skip(1) {
                links.push((group[0], *member, false));
            }
        }
        let internal_record_count = links.len();

        for hop in 1..groups_by_hop.len() {
            for (group_index, group) in groups_by_hop[hop].iter().enumerate() {
                let parent_index = if hop == 1 {
                    0
                } else {
                    group_index % LAYER_GROUPS
                };
                let parent = groups_by_hop[hop - 1][parent_index][0];
                for member in group {
                    links.push((parent, *member, group_index % 2 == 0));
                }
            }
        }

        let unique_cross_layer_edges = links.len() - internal_record_count;
        for hop in 1..groups_by_hop.len() - 1 {
            for (group_index, group) in groups_by_hop[hop].iter().enumerate() {
                for offset in 1..=4 {
                    let next_group = (group_index + offset) % LAYER_GROUPS;
                    links.push((
                        group[0],
                        groups_by_hop[hop + 1][next_group][0],
                        (group_index + offset) % 2 == 0,
                    ));
                }
            }
        }

        let cross_layer_edges = links[internal_record_count..].to_vec();
        assert_eq!(
            cross_layer_edges.len(),
            unique_cross_layer_edges + 8 * LAYER_GROUPS * 4
        );
        while links.len() < TARGET_RECORDS {
            // Repeated records stress record counts without adding unique endpoint pairs.
            let (from, to, directed) =
                cross_layer_edges[(links.len() - internal_record_count) % cross_layer_edges.len()];
            links.push((from, to, !directed));
        }
        assert_eq!(links.len(), TARGET_RECORDS);

        let analysis = analyze(
            entities
                .iter()
                .map(|(entity_id, name)| (*entity_id, name.as_str())),
            links.iter().copied(),
            origin,
        );

        assert_eq!(analysis.reachable_entity_count, REACHABLE_ENTITIES);
        assert_eq!(
            analysis.unreachable_entity_count,
            TOTAL_ENTITIES - REACHABLE_ENTITIES
        );
        assert_eq!(analysis.layers.len(), HOP_COUNT - 1);
        assert_eq!(analysis.groups.len(), GROUP_COUNT);
        assert_eq!(analysis.map_hops.len(), HOP_COUNT);
        assert_eq!(analysis.map_group_indices.len(), 48);
        assert!(
            analysis
                .map_groups_by_column
                .iter()
                .all(|column| !column.is_empty())
        );
        assert!(
            analysis
                .map_groups_by_column
                .iter()
                .flatten()
                .all(|group_index| {
                    analysis.groups[*group_index].hop_distance < analysis.map_hops.len()
                })
        );
        assert!(analysis.map_interaction_indices.len() < analysis.interactions.len());
        assert!(
            analysis
                .map_interaction_indices
                .iter()
                .all(|interaction_index| {
                    let interaction = &analysis.interactions[*interaction_index];
                    analysis
                        .map_group_indices
                        .contains(&interaction.first_group)
                        && analysis
                            .map_group_indices
                            .contains(&interaction.second_group)
                })
        );
        assert_eq!(
            analysis
                .expanded_map_interaction_indices
                .iter()
                .map(Vec::len)
                .sum::<usize>(),
            analysis.interactions.len() * 2
        );
        assert_eq!(
            analysis.cross_group_relationship_record_count,
            TARGET_RECORDS - internal_record_count
        );

        let origin_proxy = analysis
            .proxies
            .iter()
            .find(|proxy| proxy.entity_id == origin)
            .expect("the synthetic origin is a cross-group proxy");
        assert_eq!(origin_proxy.distinct_group_contacts, LAYER_GROUPS);
        assert_eq!(origin_proxy.distinct_counterpart_entities, LAYER_GROUPS * 4);
        assert_eq!(origin_proxy.relationship_record_count, LAYER_GROUPS * 8);

        assert!(analysis.interactions.iter().any(|interaction| {
            interaction.relationship_record_count > interaction.distinct_endpoint_pair_count
        }));
    }

    #[test]
    fn clinton_scale_starburst_samples_hub_contacts_without_losing_record_detail() {
        const ENTITY_COUNT: usize = 2_813;
        const RECORD_COUNT: usize = 6_173;
        let entities: Vec<_> = (0..ENTITY_COUNT)
            .map(|index| {
                (
                    id(index as u128 + 1),
                    format!("Synthetic starburst {index}"),
                )
            })
            .collect();
        let origin = entities[0].0;
        let mut links = Vec::with_capacity(RECORD_COUNT);

        for (index, (target, _)) in entities.iter().enumerate().skip(1) {
            links.push((origin, *target, index % 2 == 0));
        }
        let unique_endpoint_pairs = links.len();
        while links.len() < RECORD_COUNT {
            let pair = (links.len() - unique_endpoint_pairs) % unique_endpoint_pairs;
            let target = entities[pair + 1].0;
            links.push((origin, target, links.len() % 2 == 0));
        }

        let analysis = analyze(
            entities
                .iter()
                .map(|(entity_id, name)| (*entity_id, name.as_str())),
            links.iter().copied(),
            origin,
        );

        assert_eq!(analysis.reachable_entity_count, ENTITY_COUNT);
        assert_eq!(analysis.groups.len(), ENTITY_COUNT);
        assert_eq!(analysis.map_group_indices.len(), 48);
        assert_eq!(analysis.interactions.len(), ENTITY_COUNT - 1);
        assert_eq!(analysis.map_interaction_indices.len(), 47);
        assert_eq!(analysis.cross_group_relationship_record_count, RECORD_COUNT);
        assert_eq!(
            analysis
                .interactions
                .iter()
                .map(|interaction| interaction.link_indices.len())
                .sum::<usize>(),
            RECORD_COUNT
        );

        let hub = analysis
            .proxies
            .iter()
            .find(|proxy| proxy.entity_id == origin)
            .expect("starburst origin is the high-contact proxy");
        assert_eq!(hub.distinct_group_contacts, ENTITY_COUNT - 1);
        assert_eq!(hub.distinct_counterpart_entities, ENTITY_COUNT - 1);
        assert_eq!(hub.relationship_record_count, RECORD_COUNT);
        let hub_group_index = analysis
            .groups
            .iter()
            .position(|group| group.members.contains(&origin))
            .expect("origin group is present");
        assert_eq!(
            analysis.expanded_map_interaction_indices[hub_group_index].len(),
            ENTITY_COUNT - 1
        );
    }

    #[test]
    fn clinton_scale_silo_mesh_condenses_communities_and_surfaces_brokers() {
        const ENTITY_COUNT: usize = 2_813;
        const RECORD_COUNT: usize = 6_173;
        const SILO_COUNT: usize = 8;
        const MEMBERS_PER_SILO: usize = 350;
        let (entities, links, origin, brokers, silos) = super::clinton_scale_silo_mesh_fixture();

        let analysis = analyze(
            entities
                .iter()
                .map(|(entity_id, name)| (*entity_id, name.as_str())),
            links.iter().copied(),
            origin,
        );

        assert_eq!(analysis.reachable_entity_count, ENTITY_COUNT - 4);
        assert_eq!(analysis.unreachable_entity_count, 4);
        assert_eq!(analysis.groups.len(), SILO_COUNT * 2 + 1);
        assert_eq!(analysis.layers.len(), 2);
        assert_eq!(analysis.map_group_indices.len(), SILO_COUNT * 2 + 1);
        assert_eq!(
            analysis.cross_group_relationship_record_count
                + analysis
                    .groups
                    .iter()
                    .map(|group| group.internal_record_count)
                    .sum::<usize>(),
            RECORD_COUNT
        );
        assert_eq!(
            analysis
                .expanded_map_interaction_indices
                .iter()
                .map(Vec::len)
                .sum::<usize>(),
            analysis.interactions.len() * 2
        );

        for (index, broker) in brokers.iter().enumerate() {
            let summary = analysis
                .proxies
                .iter()
                .find(|proxy| proxy.entity_id == *broker)
                .expect("each broker contacts multiple condensed groups");
            assert_eq!(summary.distinct_group_contacts, SILO_COUNT + 1);
            assert_eq!(
                summary.distinct_counterpart_entities,
                MEMBERS_PER_SILO + SILO_COUNT
            );
            assert!(summary.relationship_record_count >= summary.distinct_counterpart_entities);
            assert!(
                analysis
                    .groups
                    .iter()
                    .any(|group| { group.hop_distance == 1 && group.members.contains(broker) })
            );
            assert!(analysis.groups.iter().any(|group| {
                group.hop_distance == 2 && group.members.contains(&silos[index][0])
            }));
        }
    }

    #[test]
    fn group_map_sampling_is_bounded_deterministic_and_covers_sampled_hops() {
        let groups_by_hop = [
            vec![0, 1, 2],
            vec![3],
            vec![4, 5],
            vec![6, 7],
            vec![8],
            vec![9, 10],
            vec![11],
            vec![12, 13],
        ];
        let groups: Vec<ContactGroup> = groups_by_hop
            .iter()
            .enumerate()
            .flat_map(|(hop, indices)| {
                indices.iter().map(move |index| ContactGroup {
                    hop_distance: hop,
                    members: vec![id(*index as u128 + 1)],
                    ..Default::default()
                })
            })
            .collect();

        let (displayed_hops, sampled) = sample_group_map(&groups, 5, 3);
        assert_eq!(displayed_hops, vec![0, 1, 2]);
        assert!(sampled.iter().all(|hop_groups| !hop_groups.is_empty()));
        assert_eq!(sampled.iter().map(Vec::len).sum::<usize>(), 5);
        for (column, hop) in displayed_hops.iter().copied().enumerate() {
            assert!(
                sampled[column]
                    .iter()
                    .all(|group_index| groups[*group_index].hop_distance == hop)
            );
        }
        assert_eq!(
            (displayed_hops.clone(), sampled.clone()),
            sample_group_map(&groups, 5, 3)
        );

        let (one_hop, one_column) = sample_group_map(&groups, 120, 1);
        assert_eq!(one_hop, vec![0]);
        assert_eq!(one_column, vec![vec![0, 1, 2]]);
        assert!(sample_group_map(&groups, 0, 3).1.is_empty());
        assert!(sample_group_map(&groups, 3, 0).0.is_empty());
    }

    #[test]
    fn hop_group_summary_handles_deep_large_topologies_in_linear_space() {
        const HOP_COUNT: usize = 50_000;
        let groups: Vec<ContactGroup> = (0..HOP_COUNT)
            .map(|hop_distance| ContactGroup {
                hop_distance,
                members: vec![id(hop_distance as u128 + 1)],
                ..Default::default()
            })
            .collect();
        let expanded_contacts: Vec<Vec<usize>> = (0..HOP_COUNT).map(|hop| vec![hop]).collect();
        let layers: Vec<Vec<Uuid>> = (0..HOP_COUNT - 1)
            .map(|hop| vec![id(hop as u128 + 2)])
            .collect();

        let summaries = summarize_hop_groups(&groups, &expanded_contacts, &layers);

        assert_eq!(summaries.len(), HOP_COUNT);
        assert!(summaries.iter().all(|summary| summary.group_count == 1));
        assert!(summaries.iter().all(|summary| summary.contact_count == 1));
        assert_eq!(summaries[0].entity_count, 1);
        assert!(
            summaries[1..]
                .iter()
                .all(|summary| summary.entity_count == 1)
        );
    }

    #[test]
    fn analyze_large_deep_chain_keeps_group_summary_and_map_bounded() {
        const ENTITY_COUNT: usize = 10_000;
        let entities: Vec<_> = (0..ENTITY_COUNT)
            .map(|index| {
                (
                    id(index as u128 + 1),
                    format!("Deep-chain entity {index:05}"),
                )
            })
            .collect();
        let links: Vec<_> = (0..ENTITY_COUNT - 1)
            .map(|index| (id(index as u128 + 1), id(index as u128 + 2), true))
            .collect();

        let analysis = analyze(
            entities
                .iter()
                .map(|(entity_id, name)| (*entity_id, name.as_str())),
            links.iter().copied(),
            id(1),
        );

        assert_eq!(analysis.reachable_entity_count, ENTITY_COUNT);
        assert_eq!(analysis.unreachable_entity_count, 0);
        assert_eq!(analysis.layers.len(), ENTITY_COUNT - 1);
        assert_eq!(analysis.groups.len(), ENTITY_COUNT);
        assert_eq!(analysis.hop_summaries.len(), ENTITY_COUNT);
        assert!(
            analysis
                .hop_summaries
                .iter()
                .all(|summary| summary.group_count == 1)
        );
        assert_eq!(analysis.hop_summaries[0].contact_count, 1);
        assert_eq!(analysis.hop_summaries[ENTITY_COUNT / 2].contact_count, 2);
        assert_eq!(analysis.hop_summaries[ENTITY_COUNT - 1].contact_count, 1);
        assert_eq!(analysis.map_hops.len(), 40);
        assert_eq!(analysis.map_group_indices.len(), 40);
        assert!(
            analysis
                .map_groups_by_column
                .iter()
                .all(|column| column.len() == 1)
        );
        assert_eq!(analysis.interactions.len(), ENTITY_COUNT - 1);
        assert_eq!(
            analysis.cross_group_relationship_record_count,
            ENTITY_COUNT - 1
        );
        assert_eq!(analysis.proxies.len(), ENTITY_COUNT - 2);
    }

    #[test]
    fn sampled_group_rows_follow_contacts_to_reduce_crossings_deterministically() {
        let mut columns = vec![vec![0, 1, 2, 3], vec![4, 5, 6, 7]];
        let interactions: Vec<GroupInteraction> = (0..4)
            .map(|row| GroupInteraction {
                first_group: row,
                second_group: 7 - row,
                relationship_record_count: 1,
                ..Default::default()
            })
            .collect();
        let initial_crossings = sampled_contact_crossings(&columns, &interactions);
        assert_eq!(initial_crossings, 6);
        reorder_map_groups_by_connections(&mut columns, &interactions);
        assert_eq!(sampled_contact_crossings(&columns, &interactions), 0);

        let result = columns.clone();
        reorder_map_groups_by_connections(&mut columns, &interactions);
        assert_eq!(columns, result);
    }

    #[test]
    #[ignore = "requires the locally retained Clinton case; see PROXIMITY-MAP-CLINTON-01"]
    fn clinton_case_topology_sampling_stays_bounded_and_covers_hops() {
        let case_path = std::env::var("ARCH_NOTEBOOK_CLINTON_CASE_PATH")
            .expect("set ARCH_NOTEBOOK_CLINTON_CASE_PATH to the retained local case JSON");
        let case: crate::CaseFile = serde_json::from_str(
            &std::fs::read_to_string(case_path).expect("read retained local case"),
        )
        .expect("parse retained local case");
        assert_eq!(case.entities.len(), 2_813);
        assert_eq!(case.links.len(), 6_173);

        let mut neighbors: HashMap<Uuid, HashSet<Uuid>> = case
            .entities
            .iter()
            .map(|entity| (entity.id, HashSet::new()))
            .collect();
        for link in &case.links {
            if link.from != link.to
                && neighbors.contains_key(&link.from)
                && neighbors.contains_key(&link.to)
            {
                neighbors.get_mut(&link.from).unwrap().insert(link.to);
                neighbors.get_mut(&link.to).unwrap().insert(link.from);
            }
        }
        let origin = neighbors
            .iter()
            .max_by(
                |(first_id, first_neighbors), (second_id, second_neighbors)| {
                    first_neighbors
                        .len()
                        .cmp(&second_neighbors.len())
                        .then_with(|| first_id.cmp(second_id))
                },
            )
            .map(|(id, _)| *id)
            .expect("case contains entities");
        let analysis = analyze(
            case.entities
                .iter()
                .map(|entity| (entity.id, entity.name.as_str())),
            case.links
                .iter()
                .map(|link| (link.from, link.to, link.directed)),
            origin,
        );
        let (_, mut initial_columns) = sample_group_map(&analysis.groups, 48, 40);
        let initial_crossings = sampled_contact_crossings(&initial_columns, &analysis.interactions);
        reorder_map_groups_by_connections(&mut initial_columns, &analysis.interactions);
        let reduced_crossings = sampled_contact_crossings(&initial_columns, &analysis.interactions);
        assert_eq!(initial_columns, analysis.map_groups_by_column);
        assert!(
            reduced_crossings <= initial_crossings,
            "contact ordering increased crossings: {initial_crossings} -> {reduced_crossings}"
        );
        println!("aggregate Clinton sample crossings: {initial_crossings} -> {reduced_crossings}");
        assert_eq!(analysis.reachable_entity_count, 2_128);
        assert_eq!(analysis.layers.len(), 9);
        assert_eq!(analysis.map_hops.len(), 10);
        assert_eq!(analysis.map_group_indices.len(), 48);
        assert!(
            analysis
                .map_groups_by_column
                .iter()
                .all(|column| !column.is_empty())
        );
        assert!(
            analysis
                .map_interaction_indices
                .iter()
                .all(|interaction_index| {
                    let interaction = &analysis.interactions[*interaction_index];
                    analysis
                        .map_group_indices
                        .contains(&interaction.first_group)
                        && analysis
                            .map_group_indices
                            .contains(&interaction.second_group)
                })
        );
        assert_eq!(
            analysis
                .expanded_map_interaction_indices
                .iter()
                .map(Vec::len)
                .sum::<usize>(),
            analysis.interactions.len() * 2
        );
    }

    #[test]
    fn missing_origin_produces_no_groups_or_proxies() {
        let analysis = analyze(
            [(id(1), "Only")],
            std::iter::empty::<(Uuid, Uuid, bool)>(),
            id(2),
        );
        assert!(analysis.groups.is_empty());
        assert!(analysis.interactions.is_empty());
        assert!(analysis.proxies.is_empty());
        assert_eq!(analysis.unreachable_entity_count, 1);
    }
}

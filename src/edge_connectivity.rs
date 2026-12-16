//! Undirected quotient edge-connectivity routines.
//!
//! The two-edge-cut detector implements the DFS-tree GK-2E-S classification
//! for simple bridgeless graph blocks. The public helper first splits a graph
//! at its bridges, then applies the linear-time detector independently to
//! every resulting block.

use std::collections::HashSet;

/// Return every edge that belongs to any two-edge cut in an undirected simple
/// graph. Adjacency must be symmetric and deduplicated. `None` means a
/// bridgeless-block invariant required by the DFS classification did not hold.
pub(crate) fn all_two_edge_cut_edges(neighbors: &[Vec<usize>]) -> Option<HashSet<(usize, usize)>> {
    let bridges = bridges(neighbors);
    let mut block_by_vertex = vec![usize::MAX; neighbors.len()];
    let mut blocks = Vec::<Vec<usize>>::new();
    for root in 0..neighbors.len() {
        if block_by_vertex[root] != usize::MAX {
            continue;
        }
        let block_id = blocks.len();
        let mut block = Vec::new();
        let mut stack = vec![root];
        block_by_vertex[root] = block_id;
        while let Some(vertex) = stack.pop() {
            block.push(vertex);
            for &neighbor in &neighbors[vertex] {
                if neighbor >= neighbors.len() || neighbor == vertex {
                    continue;
                }
                if bridges.contains(&(vertex.min(neighbor), vertex.max(neighbor)))
                    || block_by_vertex[neighbor] != usize::MAX
                {
                    continue;
                }
                block_by_vertex[neighbor] = block_id;
                stack.push(neighbor);
            }
        }
        blocks.push(block);
    }

    let mut local_index = vec![usize::MAX; neighbors.len()];
    let mut result = HashSet::new();
    for (block_id, vertices) in blocks.iter().enumerate() {
        if vertices.len() < 2 {
            continue;
        }
        for (index, &vertex) in vertices.iter().enumerate() {
            local_index[vertex] = index;
        }
        let mut local_neighbors = vec![Vec::new(); vertices.len()];
        for (index, &vertex) in vertices.iter().enumerate() {
            for &neighbor in &neighbors[vertex] {
                if neighbor < neighbors.len()
                    && neighbor != vertex
                    && block_by_vertex[neighbor] == block_id
                    && !bridges.contains(&(vertex.min(neighbor), vertex.max(neighbor)))
                {
                    local_neighbors[index].push(local_index[neighbor]);
                }
            }
        }
        let local_cut_edges = bridgeless_two_edge_cut_edges(&local_neighbors)?;
        for (first, second) in local_cut_edges {
            let first = vertices[first];
            let second = vertices[second];
            result.insert((first.min(second), first.max(second)));
        }
        for &vertex in vertices {
            local_index[vertex] = usize::MAX;
        }
    }
    Some(result)
}

/// GK-2E-S: classify back-edge/tree-edge pairs by `b_count == 1`, and
/// tree-edge/tree-edge pairs by equal `M` and `b_count` within an `M` bucket.
fn bridgeless_two_edge_cut_edges(neighbors: &[Vec<usize>]) -> Option<HashSet<(usize, usize)>> {
    let node_count = neighbors.len();
    let mut discovery = vec![usize::MAX; node_count];
    let mut vertex_by_discovery = vec![usize::MAX; node_count];
    let mut parent = vec![None; node_count];
    let mut children = vec![Vec::<usize>::new(); node_count];
    let mut ancestor_back_edges = vec![Vec::<usize>::new(); node_count];
    let mut up = vec![0usize; node_count];
    let mut order = Vec::with_capacity(node_count);
    let mut time = 0usize;

    // Iterative DFS. Every undirected non-tree edge in a DFS forest joins an
    // ancestor and descendant; the active stack identifies the child below
    // the upper endpoint for `up` counts.
    for root in 0..node_count {
        if discovery[root] != usize::MAX {
            continue;
        }
        discovery[root] = time;
        vertex_by_discovery[time] = root;
        time += 1;
        order.push(root);
        let mut stack = vec![(root, 0usize)];
        let mut stack_position = vec![usize::MAX; node_count];
        stack_position[root] = 0;
        while let Some((vertex, next_neighbor)) = stack.last_mut() {
            let current = *vertex;
            let adjacent = neighbors[current].get(*next_neighbor).copied();
            if let Some(adjacent) = adjacent {
                *next_neighbor += 1;
                if adjacent >= node_count || adjacent == current {
                    continue;
                }
                if discovery[adjacent] == usize::MAX {
                    parent[adjacent] = Some(current);
                    children[current].push(adjacent);
                    discovery[adjacent] = time;
                    vertex_by_discovery[time] = adjacent;
                    time += 1;
                    order.push(adjacent);
                    stack_position[adjacent] = stack.len();
                    stack.push((adjacent, 0));
                } else if parent[current] != Some(adjacent)
                    && discovery[adjacent] < discovery[current]
                {
                    ancestor_back_edges[current].push(adjacent);
                    let upper_position = stack_position[adjacent];
                    let child_below = stack.get(upper_position + 1)?.0;
                    up[child_below] += 1;
                }
            } else {
                stack.pop()?;
            }
        }
    }

    let mut low = vec![usize::MAX; node_count];
    let mut l = discovery.clone();
    let mut b_p_count = vec![0usize; node_count];
    let mut b_count = vec![0usize; node_count];
    for &vertex in order.iter().rev() {
        let parent_vertex = parent[vertex];
        if let Some(parent_vertex) = parent_vertex {
            let mut lowest = usize::MAX;
            let mut back_edges_above_parent = 0usize;
            for &ancestor in &ancestor_back_edges[vertex] {
                lowest = lowest.min(discovery[ancestor]);
                l[vertex] = l[vertex].min(discovery[ancestor]);
                if discovery[ancestor] < discovery[parent_vertex] {
                    back_edges_above_parent += 1;
                }
            }
            for &child in &children[vertex] {
                if low[child] < discovery[vertex] {
                    lowest = lowest.min(low[child]);
                }
            }
            if lowest >= discovery[vertex] {
                // A block with no bridges must have at least one edge from
                // every non-root subtree to a proper ancestor.
                return None;
            }
            low[vertex] = lowest;

            let child_back_edges = children[vertex]
                .iter()
                .map(|&child| b_p_count[child])
                .sum::<usize>();
            b_p_count[vertex] = child_back_edges
                .checked_add(back_edges_above_parent)?
                .checked_sub(up[vertex])?;
            b_count[vertex] = b_p_count[vertex].checked_add(up[vertex])?;
        }
    }

    // Maintain first/last viable child pointers while computing M in reverse
    // DFS order. Child pointers only move inward, keeping the traversal linear.
    let mut next_sibling = vec![None; node_count];
    let mut previous_sibling = vec![None; node_count];
    let mut left_child = vec![None; node_count];
    let mut right_child = vec![None; node_count];
    for vertex in 0..node_count {
        left_child[vertex] = children[vertex].first().copied();
        right_child[vertex] = children[vertex].last().copied();
        for pair in children[vertex].windows(2) {
            next_sibling[pair[0]] = Some(pair[1]);
            previous_sibling[pair[1]] = Some(pair[0]);
        }
    }

    let mut m = vec![None; node_count];
    for &vertex in order.iter().rev() {
        if parent[vertex].is_none() {
            continue;
        }
        let mut current_m = vertex;
        let mut steps = 0usize;
        loop {
            steps += 1;
            if steps > node_count.saturating_add(1) {
                return None;
            }
            if l[current_m] < discovery[vertex] {
                m[vertex] = Some(current_m);
                break;
            }
            while left_child[current_m].is_some_and(|child| low[child] >= discovery[vertex]) {
                let child = left_child[current_m]?;
                left_child[current_m] = next_sibling[child];
            }
            while right_child[current_m].is_some_and(|child| low[child] >= discovery[vertex]) {
                let child = right_child[current_m]?;
                right_child[current_m] = previous_sibling[child];
            }
            if left_child[current_m] != right_child[current_m] {
                m[vertex] = Some(current_m);
                break;
            }
            let child = left_child[current_m]?;
            current_m = m[child]?;
        }
    }

    let mut cut_edges = HashSet::new();
    for vertex in 0..node_count {
        if parent[vertex].is_some() && b_count[vertex] == 1 {
            let tree_parent = parent[vertex]?;
            let back_edge_descendant = m[vertex]?;
            let back_edge_ancestor = *vertex_by_discovery.get(low[vertex])?;
            if back_edge_ancestor == usize::MAX {
                return None;
            }
            if !neighbors[back_edge_descendant].contains(&back_edge_ancestor) {
                return None;
            }
            cut_edges.insert((vertex.min(tree_parent), vertex.max(tree_parent)));
            cut_edges.insert((
                back_edge_descendant.min(back_edge_ancestor),
                back_edge_descendant.max(back_edge_ancestor),
            ));
        }
    }

    // `M^{-1}(m)` is visited in decreasing DFS order. Equal b_count within an
    // M bucket is exactly the tree/tree cut-pair condition in GK-2E-S.
    let mut vertices_by_m = vec![Vec::<usize>::new(); node_count];
    for &vertex in order.iter().rev() {
        if parent[vertex].is_some() {
            let representative = m[vertex]?;
            vertices_by_m[representative].push(vertex);
        }
    }
    for bucket in vertices_by_m {
        let mut start = 0usize;
        while start < bucket.len() {
            let mut end = start + 1;
            while end < bucket.len() && b_count[bucket[end]] == b_count[bucket[start]] {
                end += 1;
            }
            if end - start >= 2 {
                for &vertex in &bucket[start..end] {
                    let tree_parent = parent[vertex]?;
                    cut_edges.insert((vertex.min(tree_parent), vertex.max(tree_parent)));
                }
            }
            start = end;
        }
    }
    Some(cut_edges)
}

fn bridges(neighbors: &[Vec<usize>]) -> HashSet<(usize, usize)> {
    let node_count = neighbors.len();
    let mut discovery = vec![usize::MAX; node_count];
    let mut low = vec![usize::MAX; node_count];
    let mut parent = vec![None; node_count];
    let mut found = HashSet::new();
    let mut time = 0usize;
    for root in 0..node_count {
        if discovery[root] != usize::MAX {
            continue;
        }
        discovery[root] = time;
        low[root] = time;
        time += 1;
        let mut stack = vec![(root, 0usize)];
        while let Some((vertex, next_neighbor)) = stack.last_mut() {
            let current = *vertex;
            if let Some(adjacent) = neighbors[current].get(*next_neighbor).copied() {
                *next_neighbor += 1;
                if adjacent >= node_count || adjacent == current {
                    continue;
                }
                if discovery[adjacent] == usize::MAX {
                    parent[adjacent] = Some(current);
                    discovery[adjacent] = time;
                    low[adjacent] = time;
                    time += 1;
                    stack.push((adjacent, 0));
                } else if parent[current] != Some(adjacent) {
                    low[current] = low[current].min(discovery[adjacent]);
                }
            } else {
                let (finished, _) = stack.pop().expect("DFS frame exists");
                if let Some(predecessor) = parent[finished] {
                    if low[finished] > discovery[predecessor] {
                        found.insert((finished.min(predecessor), finished.max(predecessor)));
                    }
                    low[predecessor] = low[predecessor].min(low[finished]);
                }
            }
        }
    }
    found
}

use petgraph::algo::connected_components;
use petgraph::graph::UnGraph;
use serde::{Deserialize, Serialize};

use crate::agent::AgentSnapshot;
use crate::config::CommunicationSettings;
use crate::spatial::SpatialHashGrid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NetworkMetrics {
    pub active_links: usize,
    pub connected_components: usize,
    pub messages_exchanged: u64,
    pub average_degree: f64,
}

/// Builds the local robot-to-robot communication graph using `petgraph`
/// and computes decentralized consensus neighbor averages.
pub fn build_communication_step(
    snapshots: &[AgentSnapshot],
    grid: &SpatialHashGrid,
    comm_radius: f64,
    settings: &CommunicationSettings,
    tick: usize,
) -> (NetworkMetrics, Vec<(usize, usize)>, Vec<f64>) {
    let positions: Vec<_> = snapshots.iter().map(|s| s.position).collect();
    let mut graph = UnGraph::<usize, f64>::new_undirected();
    let mut node_indices = Vec::with_capacity(snapshots.len());

    for snap in snapshots {
        node_indices.push(graph.add_node(snap.id));
    }

    let mut edges_sample = Vec::new();
    let mut new_consensus: Vec<f64> = snapshots.iter().map(|s| s.consensus_estimate).collect();
    let mut messages_exchanged = 0u64;

    for (i, snap) in snapshots.iter().enumerate() {
        if !snap.status.can_communicate() {
            continue;
        }

        let mut candidates = grid.query_radius(snap.position, comm_radius, &positions, Some(i));
        candidates.retain(|&j| snapshots[j].status.can_communicate());

        if settings.strategy == "k_nearest" && candidates.len() > settings.max_neighbors {
            candidates.sort_by(|&a, &b| {
                let da = (positions[a] - snap.position).length_sq();
                let db = (positions[b] - snap.position).length_sq();
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            });
            candidates.truncate(settings.max_neighbors);
        }

        let mut sum = snap.consensus_estimate;
        let mut count = 1.0;

        for j in candidates {
            if settings.packet_loss_rate > 0.0 {
                let h = ((tick as u64)
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add((i as u64) << 16)
                    .wrapping_add(j as u64))
                    % 10_000;
                if (h as f64 / 10_000.0) < settings.packet_loss_rate {
                    continue;
                }
            }

            messages_exchanged += 1;
            sum += snapshots[j].consensus_estimate;
            count += 1.0;

            if i < j {
                let dist = snap.position.distance_to(snapshots[j].position);
                graph.add_edge(node_indices[i], node_indices[j], dist);
                if edges_sample.len() < 1200 {
                    edges_sample.push((i, j));
                }
            }
        }

        new_consensus[i] = 0.65 * snap.consensus_estimate + 0.35 * (sum / count);
    }

    let active_links = graph.edge_count();
    let comps = if graph.node_count() == 0 {
        0
    } else {
        connected_components(&graph)
    };
    let active_nodes = snapshots
        .iter()
        .filter(|s| s.status.can_communicate())
        .count()
        .max(1);

    let metrics = NetworkMetrics {
        active_links,
        connected_components: comps,
        messages_exchanged,
        average_degree: (2.0 * active_links as f64) / active_nodes as f64,
    };

    (metrics, edges_sample, new_consensus)
}

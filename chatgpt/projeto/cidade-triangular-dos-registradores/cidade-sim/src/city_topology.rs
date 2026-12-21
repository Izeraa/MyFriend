//! Etapa 7 — Geometria da Cidade: anéis concêntricos de registradores,
//! ligações circulares, radiais (avenidas do hexágono) e diagonais.
//! Centro = controlador + memória + cache.

use crate::network::{Link, Network, NodeId};
use crate::{City, CityConfig};

/// Gera a topologia circular: centro + anéis de 6k registradores.
/// Retorna a rede e o id do centro (Sector(0) reservado ao centro
/// quando `with_center`).
pub fn ring_city(rings: usize) -> (Network, Vec<Vec<NodeId>>, NodeId) {
    let total: usize = 1 + (1..=rings).map(|k| 6 * k).sum::<usize>();
    let city = City::new(CityConfig { sector_count: total, diamond_count: 0 });
    let mut net = Network::from_city(&city);
    let center = NodeId::Sector(0);
    let mut next_id = 1usize;
    let mut ring_nodes: Vec<Vec<NodeId>> = Vec::new();
    let mut link_id = 0usize;
    let mut add = |net: &mut Network, from: NodeId, to: NodeId, cap: u32| {
        net.add_link(Link { id: link_id, from, to, capacity_per_cycle: cap, bidirectional: true })
            .unwrap();
        link_id += 1;
    };
    for k in 1..=rings {
        let n = 6 * k;
        let nodes: Vec<NodeId> = (0..n).map(|_| { let id = NodeId::Sector(next_id); next_id += 1; id }).collect();
        // circulares
        for i in 0..n {
            add(&mut net, nodes[i], nodes[(i + 1) % n], 1);
        }
        // radiais: avenidas do hexágono a cada k nós, e diagonais ao anel interno
        if k == 1 {
            for &node in &nodes {
                add(&mut net, node, center, 1);
            }
        } else {
            let inner = &ring_nodes[k - 2];
            for (i, &node) in nodes.iter().enumerate() {
                let inner_idx = i * inner.len() / n;
                add(&mut net, node, inner[inner_idx], 1);
            }
        }
        ring_nodes.push(nodes);
    }
    (net, ring_nodes, center)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routing::{find_route, simulate, Packet};

    #[test]
    fn ring_city_reaches_center() {
        let (net, rings, center) = ring_city(5);
        let outer = rings[4][0];
        let route = find_route(&net, outer, center).unwrap();
        assert_eq!(route.hops(), 5);
    }

    #[test]
    fn all_registers_reach_cache() {
        let (net, rings, center) = ring_city(5);
        let packets: Vec<Packet> = rings
            .iter()
            .flatten()
            .enumerate()
            .map(|(i, &node)| Packet { id: i, from: node, to: center, size: 1 })
            .collect();
        assert_eq!(packets.len(), 90);
        let r = simulate(&net, &packets);
        assert_eq!(r.delivered, 90);
        assert_eq!(r.failed, 0);
    }
}

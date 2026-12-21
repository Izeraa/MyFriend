//! Etapa 2 — Descoberta de caminhos (BFS) e Etapa 3 — Pacotes.
//! Etapa 4 — filas/congestionamento simples por ciclo.

use crate::network::{Network, NodeId};
use std::collections::{HashMap, HashSet, VecDeque};

/// Rota encontrada: sequência de nós e de links.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub nodes: Vec<NodeId>,
    pub link_ids: Vec<usize>,
}

impl Route {
    pub fn hops(&self) -> usize {
        self.link_ids.len()
    }
}

/// BFS: rota mais curta em saltos, sem busca infinita em ciclos.
pub fn find_route(network: &Network, from: NodeId, to: NodeId) -> Option<Route> {
    if from == to {
        return Some(Route { nodes: vec![from], link_ids: vec![] });
    }
    let mut visited: HashSet<NodeId> = HashSet::from([from]);
    let mut parent: HashMap<NodeId, (NodeId, usize)> = HashMap::new();
    let mut queue: VecDeque<NodeId> = VecDeque::from([from]);
    while let Some(node) = queue.pop_front() {
        for (link, next) in network.outgoing_links(node) {
            if visited.insert(next) {
                parent.insert(next, (node, link.id));
                if next == to {
                    let mut nodes = vec![to];
                    let mut link_ids = vec![];
                    let mut cur = to;
                    while cur != from {
                        let (prev, lid) = parent[&cur];
                        link_ids.push(lid);
                        nodes.push(prev);
                        cur = prev;
                    }
                    nodes.reverse();
                    link_ids.reverse();
                    return Some(Route { nodes, link_ids });
                }
                queue.push_back(next);
            }
        }
    }
    None
}

/// Pacote com origem, destino e tamanho em unidades.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packet {
    pub id: usize,
    pub from: NodeId,
    pub to: NodeId,
    pub size: u32,
}

/// Resultado de uma simulação por ciclos discretos.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SimResult {
    pub delivered: usize,
    pub failed: usize,
    pub cycles: u64,
    pub total_wait: u64,
}

/// Simula pacotes avançando pela rota, respeitando a capacidade
/// de cada link por ciclo. Fila simples: quem não couber espera.
pub fn simulate(network: &Network, packets: &[Packet]) -> SimResult {
    let mut result = SimResult::default();
    // estado: (pacote, rota, posição no link atual, restante no link)
    struct InFlight {
        route: Route,
        hop: usize,
        remaining: u32,
        wait: u64,
    }
    let mut active: Vec<InFlight> = Vec::new();
    for p in packets {
        match find_route(network, p.from, p.to) {
            Some(route) if route.hops() > 0 => active.push(InFlight {
                route,
                hop: 0,
                remaining: p.size,
                wait: 0,
            }),
            Some(_) => result.delivered += 1,
            None => result.failed += 1,
        }
    }
    let capacity: HashMap<usize, u32> = network
        .links()
        .iter()
        .map(|l| (l.id, l.capacity_per_cycle))
        .collect();
    while !active.is_empty() {
        result.cycles += 1;
        let mut used: HashMap<usize, u32> = HashMap::new();
        let mut next_active = Vec::new();
        for mut f in active {
            let lid = f.route.link_ids[f.hop];
            let cap = capacity[&lid];
            let used_here = used.entry(lid).or_insert(0);
            if *used_here >= cap {
                f.wait += 1;
                next_active.push(f);
                continue;
            }
            let send = (*used_here + f.remaining).min(cap) - *used_here;
            let send = send.max(1).min(f.remaining);
            *used_here += send;
            f.remaining -= send;
            if f.remaining == 0 {
                f.hop += 1;
                if f.hop >= f.route.hops() {
                    result.delivered += 1;
                    result.total_wait += f.wait;
                    continue;
                }
                f.remaining = 1;
            }
            next_active.push(f);
        }
        active = next_active;
        if result.cycles > 1_000_000 {
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::Link;
    use crate::{City, CityConfig};

    fn ring_network() -> Network {
        let city = City::new(CityConfig { sector_count: 6, diamond_count: 0 });
        let mut net = Network::from_city(&city);
        for i in 0..6 {
            net.add_link(Link {
                id: i,
                from: NodeId::Sector(i),
                to: NodeId::Sector((i + 1) % 6),
                capacity_per_cycle: 1,
                bidirectional: true,
            })
            .unwrap();
        }
        net
    }

    #[test]
    fn finds_shortest_route_in_ring() {
        let net = ring_network();
        let route = find_route(&net, NodeId::Sector(0), NodeId::Sector(3)).unwrap();
        assert_eq!(route.hops(), 3);
    }

    #[test]
    fn unreachable_destination_returns_none() {
        let city = City::new(CityConfig { sector_count: 2, diamond_count: 0 });
        let net = Network::from_city(&city);
        assert!(find_route(&net, NodeId::Sector(0), NodeId::Sector(1)).is_none());
    }

    #[test]
    fn packets_deliver_and_congestion_waits() {
        let net = ring_network();
        let packets: Vec<Packet> = (0..6)
            .map(|i| Packet { id: i, from: NodeId::Sector(i), to: NodeId::Sector((i + 3) % 6), size: 1 })
            .collect();
        let r = simulate(&net, &packets);
        assert_eq!(r.delivered, 6);
        assert_eq!(r.failed, 0);
        assert!(r.cycles >= 3);
    }
}

//! Etapa 2 — Descoberta de caminhos (BFS).
//! Etapas 3 e 4 — Pacotes, transmissão por ciclos e contenção por link.

use crate::network::{Link, Network, NodeId};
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

/// BFS encontra uma rota com o menor número de saltos.
/// Retorna None se origem ou destino não existirem, ou se não houver caminho.
pub fn find_route(network: &Network, from: NodeId, to: NodeId) -> Option<Route> {
    if !network.contains_node(from) || !network.contains_node(to) {
        return None;
    }

    if from == to {
        return Some(Route {
            nodes: vec![from],
            link_ids: Vec::new(),
        });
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
                    let mut link_ids = Vec::new();
                    let mut current = to;

                    while current != from {
                        let (previous, link_id) = parent[&current];
                        link_ids.push(link_id);
                        nodes.push(previous);
                        current = previous;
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

/// Pacote com origem, destino e tamanho em unidades abstratas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packet {
    pub id: usize,
    pub from: NodeId,
    pub to: NodeId,
    pub size: u32,
}

/// Resultado agregado da simulação.
///
/// total_wait soma os ciclos em que pacotes ativos não conseguiram transmitir.
/// total_latency soma os ciclos entre entrada e entrega de cada pacote entregue.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SimResult {
    pub delivered: usize,
    pub failed: usize,
    pub cycles: u64,
    pub total_wait: u64,
    pub total_latency: u64,
}

struct InFlight {
    route: Route,
    hop: usize,
    remaining: u32,
    packet_size: u32,
    wait: u64,
    elapsed: u64,
}

/// Modelo de duplex dos links bidirecionais.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuplexMode {
    /// Os dois sentidos disputam a mesma capacidade por ciclo.
    HalfDuplex,
    /// Cada sentido possui sua própria capacidade por ciclo.
    FullDuplex,
}

/// Mantém a função antiga como atalho para o modelo half-duplex.
pub fn simulate(network: &Network, packets: &[Packet]) -> SimResult {
    simulate_with_mode(network, packets, DuplexMode::HalfDuplex)
}

/// Simula transmissão por ciclos discretos com modelo de duplex selecionável.
///
/// Premissas:
/// - cada link tem uma capacidade abstrata por ciclo e por sentido, conforme o modo;
/// - links unidirecionais só permitem tráfego no sentido cadastrado;
/// - um pacote só começa o próximo salto no ciclo seguinte ao concluir o link atual;
/// - a fila usa rotação simples para evitar prioridade fixa por ordem de entrada;
/// - pacotes de tamanho zero ou com origem/destino inexistente falham.
pub fn simulate_with_mode(
    network: &Network,
    packets: &[Packet],
    duplex_mode: DuplexMode,
) -> SimResult {
    let mut result = SimResult::default();
    let mut active: VecDeque<InFlight> = VecDeque::new();

    for packet in packets {
        if packet.size == 0 {
            result.failed += 1;
            continue;
        }

        match find_route(network, packet.from, packet.to) {
            Some(route) if route.hops() == 0 => {
                result.delivered += 1;
            }
            Some(route) => active.push_back(InFlight {
                route,
                hop: 0,
                remaining: packet.size,
                packet_size: packet.size,
                wait: 0,
                elapsed: 0,
            }),
            None => result.failed += 1,
        }
    }

    let capacity: HashMap<usize, Link> = network
        .links()
        .iter()
        .map(|link| (link.id, *link))
        .collect();

    while !active.is_empty() {
        result.cycles += 1;
        let mut used: HashMap<(usize, u8), u32> = HashMap::new();
        let active_this_cycle = active.len();

        for _ in 0..active_this_cycle {
            let mut flight = active.pop_front().expect("active queue length is known");
            flight.elapsed += 1;

            let link_id = flight.route.link_ids[flight.hop];
            let link = capacity[&link_id];
            let current_from = flight.route.nodes[flight.hop];
            let current_to = flight.route.nodes[flight.hop + 1];
            let direction = link_direction_key(link, current_from, current_to, duplex_mode);
            let link_capacity = link.capacity_per_cycle;
            let used_on_link = used.entry((link_id, direction)).or_insert(0);
            let available = link_capacity.saturating_sub(*used_on_link);

            if available == 0 {
                flight.wait += 1;
                active.push_back(flight);
                continue;
            }

            let sent = flight.remaining.min(available);
            *used_on_link += sent;
            flight.remaining -= sent;

            if flight.remaining == 0 {
                flight.hop += 1;

                if flight.hop == flight.route.hops() {
                    result.delivered += 1;
                    result.total_wait += flight.wait;
                    result.total_latency += flight.elapsed;
                    continue;
                }

                // Cada salto transporta o pacote inteiro. O próximo link
                // só poderá ser usado no próximo ciclo.
                flight.remaining = flight.packet_size;
            }

            active.push_back(flight);
        }
    }

    result
}

fn link_direction_key(link: Link, from: NodeId, to: NodeId, mode: DuplexMode) -> u8 {
    if mode == DuplexMode::HalfDuplex || !link.bidirectional || from == link.from {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::Link;
    use crate::{City, CityConfig};

    fn ring_network() -> Network {
        let city = City::new(CityConfig {
            sector_count: 6,
            diamond_count: 0,
        });
        let mut network = Network::from_city(&city);

        for index in 0..6 {
            network
                .add_link(Link {
                    id: index,
                    from: NodeId::Sector(index),
                    to: NodeId::Sector((index + 1) % 6),
                    capacity_per_cycle: 1,
                    bidirectional: true,
                })
                .unwrap();
        }

        network
    }

    #[test]
    fn finds_shortest_route_in_ring() {
        let network = ring_network();
        let route = find_route(&network, NodeId::Sector(0), NodeId::Sector(3)).unwrap();
        assert_eq!(route.hops(), 3);
    }

    #[test]
    fn unreachable_or_unknown_destination_returns_none() {
        let city = City::new(CityConfig {
            sector_count: 2,
            diamond_count: 0,
        });
        let network = Network::from_city(&city);

        assert!(find_route(&network, NodeId::Sector(0), NodeId::Sector(1)).is_none());
        assert!(find_route(&network, NodeId::Sector(99), NodeId::Sector(99)).is_none());
    }

    #[test]
    fn packets_deliver_and_congestion_waits() {
        let network = ring_network();
        let packets: Vec<Packet> = (0..6)
            .map(|index| Packet {
                id: index,
                from: NodeId::Sector(index),
                to: NodeId::Sector((index + 3) % 6),
                size: 1,
            })
            .collect();

        let result = simulate(&network, &packets);
        assert_eq!(result.delivered, 6);
        assert_eq!(result.failed, 0);
        assert!(result.cycles >= 3);
    }

    #[test]
    fn packet_size_is_preserved_across_every_hop() {
        let city = City::new(CityConfig {
            sector_count: 3,
            diamond_count: 0,
        });
        let mut network = Network::from_city(&city);

        for (id, from, to) in [
            (0, NodeId::Sector(0), NodeId::Sector(1)),
            (1, NodeId::Sector(1), NodeId::Sector(2)),
        ] {
            network
                .add_link(Link {
                    id,
                    from,
                    to,
                    capacity_per_cycle: 1,
                    bidirectional: false,
                })
                .unwrap();
        }

        let result = simulate(
            &network,
            &[Packet {
                id: 7,
                from: NodeId::Sector(0),
                to: NodeId::Sector(2),
                size: 3,
            }],
        );

        assert_eq!(result.delivered, 1);
        assert_eq!(result.cycles, 6);
        assert_eq!(result.total_latency, 6);
    }

    #[test]
    fn zero_size_and_unknown_endpoint_packets_fail() {
        let network = ring_network();
        let result = simulate(
            &network,
            &[
                Packet {
                    id: 1,
                    from: NodeId::Sector(0),
                    to: NodeId::Sector(1),
                    size: 0,
                },
                Packet {
                    id: 2,
                    from: NodeId::Sector(99),
                    to: NodeId::Sector(99),
                    size: 1,
                },
            ],
        );

        assert_eq!(result.failed, 2);
        assert_eq!(result.delivered, 0);
    }

    #[test]
    fn duplex_modes_change_only_opposite_direction_contention() {
        let city = City::new(CityConfig {
            sector_count: 2,
            diamond_count: 0,
        });
        let mut network = Network::from_city(&city);
        network
            .add_link(Link {
                id: 0,
                from: NodeId::Sector(0),
                to: NodeId::Sector(1),
                capacity_per_cycle: 1,
                bidirectional: true,
            })
            .unwrap();

        let packets = [
            Packet {
                id: 1,
                from: NodeId::Sector(0),
                to: NodeId::Sector(1),
                size: 1,
            },
            Packet {
                id: 2,
                from: NodeId::Sector(1),
                to: NodeId::Sector(0),
                size: 1,
            },
        ];

        let half = simulate_with_mode(&network, &packets, DuplexMode::HalfDuplex);
        let full = simulate_with_mode(&network, &packets, DuplexMode::FullDuplex);

        assert_eq!(half.delivered, 2);
        assert_eq!(half.cycles, 2);
        assert_eq!(full.delivered, 2);
        assert_eq!(full.cycles, 1);
    }

    #[test]
    fn full_duplex_does_not_double_capacity_in_same_direction() {
        let city = City::new(CityConfig {
            sector_count: 2,
            diamond_count: 0,
        });
        let mut network = Network::from_city(&city);
        network
            .add_link(Link {
                id: 0,
                from: NodeId::Sector(0),
                to: NodeId::Sector(1),
                capacity_per_cycle: 1,
                bidirectional: true,
            })
            .unwrap();

        let packets = [
            Packet {
                id: 1,
                from: NodeId::Sector(0),
                to: NodeId::Sector(1),
                size: 1,
            },
            Packet {
                id: 2,
                from: NodeId::Sector(0),
                to: NodeId::Sector(1),
                size: 1,
            },
        ];

        let result = simulate_with_mode(&network, &packets, DuplexMode::FullDuplex);
        assert_eq!(result.delivered, 2);
        assert_eq!(result.cycles, 2);
    }

    #[test]
    fn rotation_gives_waiting_packets_a_turn() {
        let city = City::new(CityConfig {
            sector_count: 2,
            diamond_count: 0,
        });
        let mut network = Network::from_city(&city);
        network
            .add_link(Link {
                id: 0,
                from: NodeId::Sector(0),
                to: NodeId::Sector(1),
                capacity_per_cycle: 1,
                bidirectional: true,
            })
            .unwrap();

        let result = simulate(
            &network,
            &[
                Packet {
                    id: 1,
                    from: NodeId::Sector(0),
                    to: NodeId::Sector(1),
                    size: 1,
                },
                Packet {
                    id: 2,
                    from: NodeId::Sector(1),
                    to: NodeId::Sector(0),
                    size: 1,
                },
            ],
        );

        assert_eq!(result.delivered, 2);
        assert_eq!(result.cycles, 2);
        assert_eq!(result.total_wait, 1);
        assert_eq!(result.total_latency, 3);
    }
}

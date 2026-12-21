use crate::City;
use std::collections::HashSet;

/// Identifica um ponto da rede. Setores e losangos podem ser conectados
/// sem presumir que exista uma relação fixa entre eles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeId {
    Sector(usize),
    Diamond(usize),
}

/// Conexão física ou lógica entre dois pontos.
///
/// `capacity_per_cycle` representa quantas unidades abstratas de tráfego
/// a conexão pode transportar por ciclo. Não é uma largura de banda real
/// até que a unidade e a duração do ciclo sejam definidas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link {
    pub id: usize,
    pub from: NodeId,
    pub to: NodeId,
    pub capacity_per_cycle: u32,
    pub bidirectional: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkError {
    UnknownSource,
    UnknownDestination,
    DuplicateLinkId,
    SelfConnection,
    ZeroCapacity,
}

/// Grafo de conexões disponível para os experimentos.
#[derive(Debug, Default)]
pub struct Network {
    nodes: HashSet<NodeId>,
    links: Vec<Link>,
}

impl Network {
    /// Registra todos os setores e losangos da Cidade como pontos possíveis.
    /// Nenhuma conexão é criada automaticamente.
    pub fn from_city(city: &City) -> Self {
        let mut network = Self::default();

        for sector in &city.sectors {
            network.nodes.insert(NodeId::Sector(sector.id));
        }

        for diamond in &city.diamonds {
            network.nodes.insert(NodeId::Diamond(diamond.id));
        }

        network
    }

    pub fn add_link(&mut self, link: Link) -> Result<(), LinkError> {
        if !self.nodes.contains(&link.from) {
            return Err(LinkError::UnknownSource);
        }

        if !self.nodes.contains(&link.to) {
            return Err(LinkError::UnknownDestination);
        }

        if link.from == link.to {
            return Err(LinkError::SelfConnection);
        }

        if link.capacity_per_cycle == 0 {
            return Err(LinkError::ZeroCapacity);
        }

        if self.links.iter().any(|existing| existing.id == link.id) {
            return Err(LinkError::DuplicateLinkId);
        }

        self.links.push(link);
        Ok(())
    }

    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.nodes.iter().copied()
    }

    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// Informa se o ponto existe nesta rede.
    pub fn contains_node(&self, node: NodeId) -> bool {
        self.nodes.contains(&node)
    }

    /// Retorna conexões que permitem sair do ponto informado.
    /// Uma conexão bidirecional também pode ser percorrida no sentido inverso.
    pub fn outgoing_links(&self, node: NodeId) -> impl Iterator<Item = (Link, NodeId)> + '_ {
        self.links.iter().filter_map(move |link| {
            if link.from == node {
                Some((*link, link.to))
            } else if link.bidirectional && link.to == node {
                Some((*link, link.from))
            } else {
                None
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CityConfig;

    fn small_network() -> Network {
        let city = City::new(CityConfig {
            sector_count: 2,
            diamond_count: 1,
        });
        Network::from_city(&city)
    }

    #[test]
    fn city_nodes_are_registered_without_automatic_links() {
        let network = small_network();

        assert_eq!(network.nodes().count(), 3);
        assert!(network.links().is_empty());
    }

    #[test]
    fn adds_a_bidirectional_link() {
        let mut network = small_network();
        let a = NodeId::Sector(0);
        let b = NodeId::Sector(1);

        network
            .add_link(Link {
                id: 0,
                from: a,
                to: b,
                capacity_per_cycle: 2,
                bidirectional: true,
            })
            .unwrap();

        assert_eq!(network.outgoing_links(a).count(), 1);
        assert_eq!(network.outgoing_links(b).count(), 1);
    }

    #[test]
    fn directed_link_does_not_allow_reverse_travel() {
        let mut network = small_network();
        let a = NodeId::Sector(0);
        let b = NodeId::Sector(1);

        network
            .add_link(Link {
                id: 0,
                from: a,
                to: b,
                capacity_per_cycle: 1,
                bidirectional: false,
            })
            .unwrap();

        assert_eq!(network.outgoing_links(a).count(), 1);
        assert_eq!(network.outgoing_links(b).count(), 0);
    }

    #[test]
    fn rejects_unknown_nodes_and_zero_capacity() {
        let mut network = small_network();

        let unknown = network.add_link(Link {
            id: 0,
            from: NodeId::Sector(99),
            to: NodeId::Sector(0),
            capacity_per_cycle: 1,
            bidirectional: true,
        });
        assert_eq!(unknown, Err(LinkError::UnknownSource));

        let zero_capacity = network.add_link(Link {
            id: 1,
            from: NodeId::Sector(0),
            to: NodeId::Sector(1),
            capacity_per_cycle: 0,
            bidirectional: true,
        });
        assert_eq!(zero_capacity, Err(LinkError::ZeroCapacity));
    }
}

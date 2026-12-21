//! Fundação do modelo geométrico da CidadeSim.

pub mod network;
pub mod routing;
pub mod city_topology;
pub use network::{Link, LinkError, Network, NodeId};
pub use routing::{simulate, simulate_with_mode, DuplexMode, Packet, Route, SimResult};

/// Triângulo básico da arquitetura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    pub id: usize,
}

/// Losango composto por quatro triângulos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diamond {
    pub id: usize,
    pub triangles: [Triangle; 4],
}

impl Diamond {
    /// Cria um losango com quatro identificadores de triângulo únicos dentro dele.
    pub fn new(id: usize, first_triangle_id: usize) -> Self {
        Self {
            id,
            triangles: [
                Triangle { id: first_triangle_id },
                Triangle { id: first_triangle_id + 1 },
                Triangle { id: first_triangle_id + 2 },
                Triangle { id: first_triangle_id + 3 },
            ],
        }
    }
}

/// Setor da Cidade.
///
/// A associação entre setor e losango permanece opcional até a topologia
/// geométrica ser formalizada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sector {
    pub id: usize,
    pub diamond_id: Option<usize>,
}

/// Parâmetros de escala da Cidade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CityConfig {
    pub sector_count: usize,
    pub diamond_count: usize,
}

impl Default for CityConfig {
    fn default() -> Self {
        Self {
            sector_count: 1_000,
            diamond_count: 1_000,
        }
    }
}

/// Estrutura geométrica da Cidade. As conexões são mantidas em Network.
#[derive(Debug)]
pub struct City {
    pub sectors: Vec<Sector>,
    pub diamonds: Vec<Diamond>,
}

impl City {
    pub fn new(config: CityConfig) -> Self {
        let sectors = (0..config.sector_count)
            .map(|id| Sector {
                id,
                diamond_id: None,
            })
            .collect();

        let diamonds = (0..config.diamond_count)
            .map(|id| Diamond::new(id, id * 4))
            .collect();

        Self { sectors, diamonds }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diamond_has_four_triangles() {
        let diamond = Diamond::new(7, 20);

        assert_eq!(diamond.triangles.len(), 4);
        assert_eq!(
            diamond.triangles.map(|triangle| triangle.id),
            [20, 21, 22, 23]
        );
    }

    #[test]
    fn default_city_has_one_thousand_sectors_and_diamonds() {
        let city = City::new(CityConfig::default());

        assert_eq!(city.sectors.len(), 1_000);
        assert_eq!(city.diamonds.len(), 1_000);
    }

    #[test]
    fn sector_is_not_automatically_bound_to_a_diamond() {
        let city = City::new(CityConfig::default());

        assert!(city.sectors.iter().all(|sector| sector.diamond_id.is_none()));
    }
}

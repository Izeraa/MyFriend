use cidade_sim::{City, CityConfig};

fn main() {
    let config = CityConfig::default();
    let city = City::new(config);

    println!("CidadeSim 0.1");
    println!("Setores: {}", city.sectors.len());
    println!("Losangos: {}", city.diamonds.len());
    println!("Triângulos: {}", city.diamonds.len() * 4);
    println!("Estado: estrutura geométrica inicial criada.");
    println!("Links, roteamento e transmissão: ainda não implementados.");
}

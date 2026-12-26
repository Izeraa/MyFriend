use cidade_sim::{City, CityConfig, Network, Link, NodeId};

fn main() {
    let config = CityConfig::default();
    let city = City::new(config);
    let mut network = Network::from_city(&city);

    // Ligação demonstrativa: não representa ainda a topologia definitiva.
    network
        .add_link(Link {
            id: 0,
            from: NodeId::Sector(0),
            to: NodeId::Sector(1),
            capacity_per_cycle: 1,
            bidirectional: true,
        })
        .expect("a ligação demonstrativa deve ser válida");

    println!("CidadeSim 0.2");
    println!("Setores: {}", city.sectors.len());
    println!("Losangos: {}", city.diamonds.len());
    println!("Triângulos: {}", city.diamonds.len() * 4);
    println!("Pontos registrados na rede: {}", network.nodes().count());
    println!("Conexões cadastradas: {}", network.links().len());
    println!("Estado: grafo básico de conexões disponível.");
    println!("Roteamento e transmissão de pacotes: próximos passos.");
    report_svg();
    let (cpu_gpu, cpu_gpu_max, porta, porta_max) = cidade_sim::from_svg::extra_report();
    println!("CPU ate GPU: media {cpu_gpu:.2} saltos, pior {cpu_gpu_max}");
    println!("Todos ate Porta RAM: media {porta:.2} saltos, pior {porta_max}");
    let (still, total) = cidade_sim::from_svg::broken_reach();
    println!("Quebrando 1 losango: {still}/{total} quebras e a cidade inteira ainda alcanca o centro");
    println!("Congestionamento, todos pedem o centro: {} ciclos", cidade_sim::from_svg::congestion_cycles());
    println!("Quebrando 10 de uma vez: {}/100 rodadas a cidade aguenta", cidade_sim::from_svg::broken_many(100, 10));
    println!("Quebrando 50 de uma vez: {}/100 rodadas a cidade aguenta", cidade_sim::from_svg::broken_many(100, 50));
    let (heat, peak) = cidade_sim::from_svg::heat_report();
    let mut hk: Vec<_> = heat.keys().collect();
    hk.sort();
    println!("Calor (modelo simples de difusao), pico {peak:.2}:");
    for k in hk { println!("  {k}: {:.2}", heat[k]); }
}

fn report_svg() {
    let r = cidade_sim::from_svg::report();
    let mut keys: Vec<_> = r.keys().collect();
    keys.sort();
    println!("Saltos medios ate o centro (controlador + cache), processador perfeito:");
    for k in keys {
        let (n, media, max) = r[k];
        println!("  {k}: {n} losangos, media {media:.2} saltos, pior {max}");
    }
}

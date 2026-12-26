//! Simulador a partir do SVG dos 1000 losangos.
//! Processador "perfeito": cache e controladores sem atraso.
//! Mede saltos de cada bloco ate o centro (controlador + cache).

use crate::city_data::{BLOCKS, EDGES};
use std::collections::{HashMap, VecDeque};

pub fn adjacency() -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); BLOCKS.len()];
    for &(a, b) in EDGES {
        adj[a].push(b);
        adj[b].push(a);
    }
    adj
}

/// Distancia em saltos de todo losango ate o bloco alvo mais proximo.
pub fn hops_to_block(adj: &[Vec<usize>], target: &str) -> Vec<Option<usize>> {
    let mut dist = vec![None; BLOCKS.len()];
    let mut queue = VecDeque::new();
    for (i, b) in BLOCKS.iter().enumerate() {
        if *b == target {
            dist[i] = Some(0);
            queue.push_back(i);
        }
    }
    while let Some(n) = queue.pop_front() {
        let d = dist[n].unwrap();
        for &m in &adj[n] {
            if dist[m].is_none() {
                dist[m] = Some(d + 1);
                queue.push_back(m);
            }
        }
    }
    dist
}

/// Media de saltos por bloco ate o centro (Controlador).
pub fn report() -> HashMap<String, (usize, f64, usize)> {
    let adj = adjacency();
    let dist = hops_to_block(&adj, "Controlador");
    let mut acc: HashMap<String, (usize, usize, usize)> = HashMap::new();
    for (i, b) in BLOCKS.iter().enumerate() {
        let e = acc.entry(b.to_string()).or_insert((0, 0, 0));
        e.0 += 1;
        if let Some(d) = dist[i] {
            e.1 += d;
            e.2 = e.2.max(d);
        }
    }
    acc.into_iter()
        .map(|(k, (n, sum, max))| (k, (n, sum as f64 / n as f64, max)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousand_diamonds_all_reach_center() {
        assert_eq!(BLOCKS.len(), 1000);
        let adj = adjacency();
        let dist = hops_to_block(&adj, "Controlador");
        assert!(dist.iter().all(|d| d.is_some()));
    }

    #[test]
    fn cache_layers_order() {
        let r = report();
        assert!(r["L1"].1 < r["L2"].1);
        assert!(r["L2"].1 < r["L3"].1);
    }
}

/// CPU ate GPU, e todos ate a PortaRAM (saida pra RAM).
pub fn extra_report() -> (f64, usize, f64, usize) {
    let adj = adjacency();
    let gpu = hops_to_block(&adj, "GPU");
    let porta = hops_to_block(&adj, "PortaRAM");
    let (mut s1, mut m1, mut n1) = (0usize, 0usize, 0usize);
    let (mut s2, mut m2, mut n2) = (0usize, 0usize, 0usize);
    for (i, b) in BLOCKS.iter().enumerate() {
        if *b == "CPU" {
            if let Some(d) = gpu[i] { s1 += d; m1 = m1.max(d); n1 += 1; }
        }
        if let Some(d) = porta[i] { s2 += d; m2 = m2.max(d); n2 += 1; }
    }
    (s1 as f64 / n1 as f64, m1, s2 as f64 / n2 as f64, m2)
}

/// Quebra um losango: a cidade continua alcancando o centro?
pub fn broken_reach() -> (usize, usize) {
    let adj = adjacency();
    let mut still = 0;
    for broken in 0..BLOCKS.len() {
        let mut dist = vec![None; BLOCKS.len()];
        let mut queue = VecDeque::new();
        for (i, b) in BLOCKS.iter().enumerate() {
            if *b == "Controlador" && i != broken {
                dist[i] = Some(0);
                queue.push_back(i);
            }
        }
        while let Some(n) = queue.pop_front() {
            let d = dist[n].unwrap();
            for &m in &adj[n] {
                if m != broken && dist[m].is_none() {
                    dist[m] = Some(d + 1);
                    queue.push_back(m);
                }
            }
        }
        if dist.iter().enumerate().all(|(i, d)| i == broken || d.is_some()) {
            still += 1;
        }
    }
    (still, BLOCKS.len())
}

/// Congestionamento: todos pedem o centro ao mesmo tempo,
/// cada ligacao passa 1 pacote por ciclo. Quantos ciclos ate entregar?
pub fn congestion_cycles() -> u64 {
    let adj = adjacency();
    let dist = hops_to_block(&adj, "Controlador");
    // proximo salto: vizinho mais perto do centro
    let mut packets: Vec<usize> = (0..BLOCKS.len())
        .filter(|&i| BLOCKS[i] != "Controlador")
        .collect();
    let mut cycles = 0u64;
    while !packets.is_empty() {
        cycles += 1;
        let mut used = std::collections::HashSet::new();
        let mut next = Vec::new();
        for &p in &packets {
            let d = dist[p].unwrap();
            if d == 0 { continue; }
            let hop = adj[p].iter().copied()
                .filter(|&m| dist[m] == Some(d - 1))
                .min();
            match hop {
                Some(m) if used.insert((p.min(m), p.max(m))) => {
                    if dist[m] != Some(0) { next.push(m); }
                }
                _ => next.push(p),
            }
        }
        packets = next;
        if cycles > 100_000 { break; }
    }
    cycles
}

/// Quebrar 10 losangos aleatorios de uma vez, varias rodadas.
pub fn broken_many(rounds: usize, k: usize) -> usize {
    let adj = adjacency();
    let mut ok = 0;
    let mut seed = 123456789u64;
    let mut rand = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1); (seed >> 33) as usize };
    for _ in 0..rounds {
        let broken: std::collections::HashSet<usize> =
            (0..k).map(|_| rand() % BLOCKS.len()).collect();
        let mut dist = vec![None; BLOCKS.len()];
        let mut queue = VecDeque::new();
        for (i, b) in BLOCKS.iter().enumerate() {
            if *b == "Controlador" && !broken.contains(&i) {
                dist[i] = Some(0);
                queue.push_back(i);
            }
        }
        while let Some(n) = queue.pop_front() {
            let d = dist[n].unwrap();
            for &m in &adj[n] {
                if !broken.contains(&m) && dist[m].is_none() {
                    dist[m] = Some(d + 1);
                    queue.push_back(m);
                }
            }
        }
        if dist.iter().enumerate().all(|(i, d)| broken.contains(&i) || d.is_some()) {
            ok += 1;
        }
    }
    ok
}

/// Calor simples: cada bloco gera potencia, calor espalha pros vizinhos
/// e sai pela borda. Devolve temperatura media por bloco e o pico.
pub fn heat_report() -> (std::collections::HashMap<String, f64>, f64) {
    let adj = adjacency();
    let power = |b: &str| match b {
        "GPU" => 3.0, "CPU" => 2.0, "Controlador" => 2.0,
        "L1" | "L2" | "L3" => 1.0, "Vídeo" => 1.5, _ => 0.2,
    };
    let mut temp = vec![0.0f64; BLOCKS.len()];
    for _ in 0..2000 {
        let mut next = temp.clone();
        for i in 0..BLOCKS.len() {
            let mut flow = power(BLOCKS[i]) * 0.01;
            for &m in &adj[i] {
                flow += (temp[m] - temp[i]) * 0.05;
            }
            if BLOCKS[i] == "Borda" {
                flow -= temp[i] * 0.2;
            }
            next[i] += flow;
        }
        temp = next;
    }
    let mut acc: std::collections::HashMap<String, (f64, usize)> = Default::default();
    let mut peak = 0.0f64;
    for (i, b) in BLOCKS.iter().enumerate() {
        let e = acc.entry(b.to_string()).or_insert((0.0, 0));
        e.0 += temp[i];
        e.1 += 1;
        peak = peak.max(temp[i]);
    }
    (acc.into_iter().map(|(k, (s, n))| (k, s / n as f64)).collect(), peak)
}

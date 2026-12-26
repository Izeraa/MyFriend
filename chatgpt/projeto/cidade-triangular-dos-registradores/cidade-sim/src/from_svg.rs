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

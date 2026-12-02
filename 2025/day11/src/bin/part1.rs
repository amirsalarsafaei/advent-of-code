use std::collections::{HashMap, HashSet};

use day11::{get_graph, Graph, InputType};

struct Solver {
    graph: Graph,
}

impl Solver {
    fn new(graph: Graph) -> Self {
        Solver { graph }
    }

    fn solve(&self) -> u64 {
        let mut order: Vec<String> = vec![];
        self._dfs(&"you".to_string(), &mut HashSet::new(), &mut order);
        println!("{:?}", order);

        let mut dp: HashMap<String, u64> = HashMap::new();

        dp.insert("out".to_string(), 1);

        for node in order.iter() {
            if node == "out" {
                continue;
            }
            let mut total_paths = 0;
            for neighbor in self.graph.adjacency_list.get(node).unwrap_or(&vec![]) {
                total_paths += dp.get(neighbor).unwrap_or(&0);
            }

            dp.insert(node.clone(), total_paths);
        }

        return *dp.get("you").unwrap_or(&0);
    }

    fn _dfs(&self, node: &String, visited: &mut HashSet<String>, order: &mut Vec<String>) {
        visited.insert(node.clone());
        for neighbor in self.graph.adjacency_list.get(node).unwrap_or(&vec![]) {
            if !visited.contains(neighbor) {
                self._dfs(neighbor, visited, order);
            }
        }

        order.push(node.clone());
    }
}

fn main() {
    let graph = get_graph(InputType::Test).expect("could not get graph");
    println!("Graph:\n{}", graph);
    let solver = Solver::new(graph);
    let result = solver.solve();

    println!("Number of distinct paths from 'you' to 'out': {}", result);
}

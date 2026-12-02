use core::fmt;
use std::collections::HashMap;

pub enum InputType {
    Sample,
    Test,
}

const SAMPLE_INPUT: &str = include_str!("../inputs/sample.txt");
const TEST_INPUT: &str = include_str!("../inputs/test.txt");

pub struct Graph {
    pub adjacency_list: HashMap<String, Vec<String>>,
}

impl fmt::Display for Graph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (node, neighbors) in &self.adjacency_list {
            writeln!(f, "{}: {:?}", node, neighbors)?;
        }
        Ok(())
    }
}

pub fn get_graph(input_type: InputType) -> Result<Graph, String> {
    let adj = match input_type {
        InputType::Sample => SAMPLE_INPUT,
        InputType::Test => TEST_INPUT,
    }
    .lines()
    .map(|line| {
        let (node, neig_str) = line.split_once(":").unwrap();
        (
            node.to_string(),
            neig_str
                .split_whitespace()
                .map(|s| s.to_string())
                .collect::<Vec<String>>(),
        )
    })
    .collect::<HashMap<_, _>>();

    Ok(Graph {
        adjacency_list: adj,
    })
}

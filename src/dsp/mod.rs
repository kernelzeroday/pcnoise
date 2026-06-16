#![allow(dead_code)]

pub mod chorus;
pub mod effects;
pub mod envelope;
pub mod filter;
pub mod fm;
pub mod oscillator;
pub mod smooth;

pub trait DspNode {
    fn process(&mut self, input: f32) -> f32;
    fn reset(&mut self);
}

pub struct DspChain {
    nodes: Vec<Box<dyn DspNode>>,
}

impl DspChain {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn add<N: DspNode + 'static>(&mut self, node: N) {
        self.nodes.push(Box::new(node));
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let mut signal = input;
        for node in &mut self.nodes {
            signal = node.process(signal);
        }
        signal
    }

    pub fn reset(&mut self) {
        for node in &mut self.nodes {
            node.reset();
        }
    }
}

use std::cmp::Ordering;
use std::collections::HashMap;
use crate::min_heap::MinHeap;

#[derive(Clone, Debug)]
struct Node {
    char: Option<char>,
    frequency: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.frequency == other.frequency
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.frequency.partial_cmp(&other.frequency)
    }
}

impl Node {
    pub fn new(char: Option<char>, frequency: i32, left: Option<Box<Node>>, right: Option<Box<Node>>) -> Self {
        Self { char, frequency, left, right }
    }
}

struct HuffmanTree {
    root: Node,
    codes: HashMap<char, String>
}

impl HuffmanTree {
    pub fn new(text: &str) -> Self {
        let root = Self::build(text);
        let codes = Self::codes(&root, "");

        Self {
            root,
            codes
        }
    }

    fn build(text: &str) -> Node {
        let frequencies: Vec<Node>  = Self::get_frequencies(text).into_iter().map(|(char, freq)| {
            Node::new(Some(char), freq as i32, None, None)
        }).collect();

        let mut frequencies = MinHeap::from(&frequencies);

        while frequencies.elements().len() > 1 {
            let left = frequencies.pop();
            let right = frequencies.pop();

            let left_freq = if let Some(node) = &left {
                node.frequency
            } else { 0 };

            let right_freq = if let Some(node) = &right {
                node.frequency
            } else { 0 };

            let new = Node::new(None, left_freq + right_freq, left.map(Box::new), right.map(Box::new));

            frequencies.insert(new);
        }

        frequencies.elements()[0].clone()
    }

    fn codes(node: &Node, prefix: &str) -> HashMap<char, String> {
        if let Some(char) = node.char {
            return HashMap::from_iter([(char, prefix.to_string())]);
        }

        let mut codes = HashMap::new();

        if let Some(left) = &node.left {
            let prefix = prefix.to_string() + "0";

            codes.extend(Self::codes(left, &prefix))
        }

        if let Some(right) = &node.right {
            let prefix = prefix.to_string() + "1";

            codes.extend(Self::codes(right, &prefix))
        }

        codes
    }

    fn get_frequencies(text: &str) -> HashMap<char, usize> {
        let mut frequencies = HashMap::new();

        for char in text.chars() {
            if frequencies.contains_key(&char) {
                frequencies.insert(char, frequencies.get(&char).unwrap() + 1);
            } else {
                frequencies.insert(char, 1);
            }
        }

        frequencies
    }

    pub fn get_root(&self) -> &Node {
        &self.root
    }

    pub fn get_codes(&self) -> &HashMap<char, String> {
        &self.codes
    }

    pub fn get_code(&self, char: &char) -> Option<&str> {
        self.codes.get(char).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build() {
        let tree = HuffmanTree::build("ADBADEDBBDD");
    }

    #[test]
    fn test_codes() {
        let tree = HuffmanTree::build("ADBADEDBBDD");

        let codes = HuffmanTree::codes(&tree, "");

        assert_eq!(codes, HashMap::from_iter([
            ('D', "0".to_string()),
            ('B', "10".to_string()),
            ('E', "110".to_string()),
            ('A', "111".to_string()),
        ]));
    }
}
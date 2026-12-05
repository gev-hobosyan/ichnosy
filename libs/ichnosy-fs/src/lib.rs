pub mod node;
pub mod error;
pub mod diff;

#[cfg(test)]
mod tests {
    use crate::diff::Diff;
    use crate::node::{FSNode};

    #[test]
    fn test_node() {
        let root = FSNode::root("/Users/gevorghobosyan/ichnosy-tests").unwrap();

        let test_file = root.find("/Users/gevorghobosyan/ichnosy-tests/test.txt");
        let test_file1 = root.find("/Users/gevorghobosyan/ichnosy-tests/test/test/hello/hello_there/how/ts.ts");
        let test_file2 = root.find("/Users/gevorghobosyan/ichnosy-tests/test1.txt");

        println!("{:?}", test_file);
        println!("{:?}", test_file1);
        println!("{:?}", test_file2);
    }

    #[test]
    fn test_diff() {
        let before = "fn foo() {}\nfn hello() {}";
        let after = "fn foo() {}\nfn how() {}\nfn you() {}";

        let diff = Diff::scan(before, after);

        println!("{:?}", diff);
    }
}
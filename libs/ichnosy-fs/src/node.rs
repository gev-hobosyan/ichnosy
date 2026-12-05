use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use crate::error::Error;

#[derive(Debug, Clone)]
pub struct Root {
    name: String,
    path: String,
    pub children: HashMap<String, FSNode>
}

impl Root {
    pub fn new(path: &str) -> Result<Self, Error> {
        let _path = PathBuf::from(path);
        let path = path.to_string();
        let sliced: Vec<&str> = path.split("/").collect();

        if !_path.is_dir() {
            return Err(Error::DirectoryRequired)
        }

        let name = sliced.last().unwrap().to_string();
        let children = scan_dir(_path)?;

        Ok(Self {
            name,
            path,
            children
        })
    }
}

#[derive(Debug, Clone)]
pub enum FSNode {
    Root(Root),
    File(String),
    Dir(HashMap<String, FSNode>)
}

impl FSNode {
     pub fn file(path: &str) -> Result<Self, Error> {
        let contents = fs::read_to_string(path)?;

        Ok(Self::File(contents))
    }

    pub fn dir(path: &str) -> Result<Self, Error> {
        let dir = PathBuf::from(path);

        let children = scan_dir(dir)?;

        Ok(Self::Dir(children))
    }

    pub fn root(path: &str) -> Result<Self, Error> {
        let root = Root::new("/Users/gevorghobosyan/ichnosy-tests")?;

        Ok(Self::Root(root))
    }

    pub fn find(&self, path: &str) -> Result<Self, Error> {
        let Self::Root(root) = &self else {
            return Err(Error::RootRequired);
        };

        let _path = path.replace(&root.path, "");
        println!("{}", _path);

        let sliced: Vec<&str> = _path.split("/").collect();
        let mut current_index = 0;
        let mut current_node = self;

        while current_index < sliced.len() {
            let entry = sliced[current_index];
            current_index += 1;

            if entry == "" {
                continue;
            }

            match current_node {
                FSNode::Root(root) => {
                    let Some(node) = root.children.get(entry) else {
                        return Err(Error::NotFound)
                    };

                    current_node = node;
                }
                FSNode::Dir(entries) => {
                    let Some(node) = entries.get(entry) else {
                        return Err(Error::NotFound)
                    };

                    current_node = node;
                }
                FSNode::File(_) => {
                    return Err(Error::NotFound)
                }
            }
        }

        Ok(current_node.clone())
    }
}

fn scan_dir(path: PathBuf) -> Result<HashMap<String, FSNode>, Error> {
    if !path.is_dir() {
        return Err(Error::DirectoryRequired);
    }

    let mut children: HashMap<String, FSNode> = HashMap::new();

    for entry in fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        let _path = entry.path();
        let Some(path_str) = _path.to_str() else {
            return Err(Error::UnexpectedError);
        };
        let Some(name) = _path.file_name() else {
            return Err(Error::UnexpectedError)
        };

        children.insert(name.to_string_lossy().to_string(), if _path.is_dir() {
            FSNode::dir(path_str)?
        } else {
            FSNode::file(path_str)?
        });
    }

    Ok(children)
}

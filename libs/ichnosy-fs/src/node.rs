use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use crate::error::Error;

/// The root directory
#[derive(Debug, Clone)]
#[allow(unused)]
pub struct Root {
    ignore_list: Vec<String>,
    name: String,
    path: String,
    pub children: HashMap<String, FSNode>
}

impl Root {
    /// Creates a new root from the path
    /// It will scan the directory with the provided path, ignoring any items that are in the ignore list
    pub fn new(path: &str, ignore_list: Vec<String>) -> Result<Self, Error> {
        if path.len() == 0 {
            return Err(Error::NoSuchDirectory)
        }

        let _path = PathBuf::from(path);
        let mut path = path.to_string();
        if path.ends_with("/") {
            path.pop();
        }

        let sliced: Vec<&str> = path.split("/").collect();

        if !_path.is_dir() {
            return Err(Error::DirectoryRequired)
        }

        let name = sliced[sliced.len() - 1].to_string();
        let children = scan_dir(_path, &ignore_list)?;

        Ok(Self {
            ignore_list,
            name,
            path,
            children
        })
    }
}

/// An enum for all the node types
/// Root - is the root directory of the project, all the operations are performed on the root
/// Dir - a folder
/// File - a file is the smallest unit, and hold the contents of the file in a string
#[derive(Debug, Clone)]
pub enum FSNode {
    Root(Root),
    File(String),
    Dir(HashMap<String, FSNode>)
}

impl FSNode {
    /// Get the root's path from a node
    /// Checks if the node is a root
    pub fn root_path(&self) -> Result<String, Error> {
        let FSNode::Root(root) = self else {
            return Err(Error::RootRequired)
        };

        Ok(root.path.clone())
    }

    /// Reads a file
     pub fn file(path: &str) -> Result<Self, Error> {
        let contents = fs::read_to_string(path)?;

        Ok(Self::File(contents))
    }

    /// Returns the directory, with all its children, ignores all the items in the ignore_list
    pub fn dir(path: &str, ignore_list: &[String]) -> Result<Self, Error> {
        let dir = PathBuf::from(path);

        let children = scan_dir(dir, ignore_list)?;

        Ok(Self::Dir(children))
    }

    /// Returns the root, with all its children, ignores all the items in the ignore_list
    pub fn root(path: &str, ignore_list: Vec<String>) -> Result<Self, Error> {
        let root = Root::new(path, ignore_list)?;

        Ok(Self::Root(root))
    }

    /// Returns a reference to the node
    pub fn find(&self, path: &str) -> Result<&Self, Error> {
        let Self::Root(root) = &self else {
            return Err(Error::RootRequired);
        };

        let path = path.replace(&root.path, "");

        let sliced: Vec<&str> = path.split("/").collect();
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
                        return Err(Error::NoSuchDirectory)
                    };

                    current_node = node;
                }
                FSNode::Dir(entries) => {
                    let Some(node) = entries.get(entry) else {
                        return Err(Error::NoSuchDirectory)
                    };

                    current_node = node;
                }
                FSNode::File(_) => {
                    return Err(Error::NotFound)
                }
            }
        }

        Ok(current_node)
    }

    /// Returns a clone of the node
    pub fn find_clone(&self, path: &str) -> Result<Self, Error> {
        let node = self.find(path)?;

        Ok(node.clone())
    }

    /// Returns a mutable reference to the node
    pub fn find_mut(&mut self, path: &str) -> Result<&mut Self, Error> {
        let Self::Root(_) = &self else {
            return Err(Error::RootRequired);
        };

        let sliced: Vec<&str> = path.split("/").collect();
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
                    let Some(node) = root.children.get_mut(entry) else {
                        return Err(Error::NoSuchDirectory)
                    };

                    current_node = node;
                }
                FSNode::Dir(entries) => {
                    let Some(node) = entries.get_mut(entry) else {
                        return Err(Error::NoSuchDirectory)
                    };

                    current_node = node;
                }
                FSNode::File(_) => {
                    return Err(Error::NotFound)
                }
            }
        }

        Ok(current_node)
    }

    /// Adds a new file to the node
    /// Returns an error if the node is a file
    pub fn add_file(&mut self, path: &str) -> Result<&FSNode, Error> {
        if path == "" {
            return Err(Error::InvalidPath);
        }

        let (folder_path, file_name) = split_path(path);

        let folder = self.find_mut(&folder_path)?;

        match folder {
            FSNode::File(_) => {
                return Err(Error::DirectoryRequired)
            }
            FSNode::Root(root) => {
                root.children.insert(file_name, Self::file(path)?);
            }
            FSNode::Dir(children) => {
                children.insert(file_name, Self::file(path)?);
            }
        }

        Ok(self.find(path)?)
    }

    /// Adds a new directory to the node
    /// Returns an error if the node is a file
    pub fn add_dir(&mut self, path: &str, ignore_list: &[String]) -> Result<(), Error> {
        if path == "" {
            return Err(Error::InvalidPath);
        }

        let (folder_path, dir_name) = split_path(path);

        let folder = self.find_mut(&folder_path)?;

        match folder {
            FSNode::File(_) => {
                return Err(Error::DirectoryRequired)
            }
            FSNode::Root(root) => {
                root.children.insert(dir_name, Self::dir(path, ignore_list)?);
            }
            FSNode::Dir(children) => {
                children.insert(dir_name, Self::dir(path, ignore_list)?);
            }
        }

        Ok(())
    }

    /// Updates a file at the path
    pub fn update(&mut self, path: &str) -> Result<(), Error> {
        let FSNode::Root(root) = self else {
            return Err(Error::RootRequired);
        };

        let _path = path.replace(&root.path, "");

        let file = self.find_mut(&_path)?;

        *file = Self::file(path)?;

        Ok(())
    }
}

/// Finds a Node at the specific path
fn scan_dir(path: PathBuf, ignore_list: &[String]) -> Result<HashMap<String, FSNode>, Error> {
    if !path.is_dir() {
        return Err(Error::DirectoryRequired);
    }

    let mut children: HashMap<String, FSNode> = HashMap::new();

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let _path = entry.path();
        let Some(path_str) = _path.to_str() else {
            return Err(Error::UnexpectedError);
        };
        let Some(name) = _path.file_name() else {
            return Err(Error::UnexpectedError)
        };

        if ignore_list.contains(&path_str.to_string()) || ignore_list.contains(&name.to_string_lossy().to_string()) {
            continue;
        }

        children.insert(name.to_string_lossy().to_string(), if _path.is_dir() {
            FSNode::dir(path_str, ignore_list)?
        } else {
            FSNode::file(path_str)?
        });
    }

    Ok(children)
}

impl Into<HashMap<String, String>> for &FSNode {
    fn into(self) -> HashMap<String, String> {
        match self {
            FSNode::Root(_) => {
                get_files("".to_string(), self)
            }
            _ => HashMap::new()
        }
    }
}

/// Returns a map of all the files in the path
pub(crate) fn get_files(path: String, node: &FSNode) -> HashMap<String, String> {
    let mut files = HashMap::new();

    match node {
        FSNode::Root(root) => {
            for (filename, node) in &root.children {
                files.extend(get_files(path.clone() + "/" + filename.as_str(), node));
            }
        }
        FSNode::Dir(children) => {
            for (filename, node) in children {
                files.extend(get_files(path.clone() + "/" + filename.as_str(), node));
            }
        }

        FSNode::File(contents) => {
            files.insert(path, contents.clone());
        }
    }

    files
}

/// Splits the path into the folder path and the file name
fn split_path(path: &str) -> (String, String) {
    let mut path = path.to_string();

    if path.starts_with("/") {
        path = path[1..path.len() - 1].to_string();
    }

    let sliced: Vec<&str> = path.split("/").collect();
    let folder_path = sliced[0..sliced.len() - 2].join("/");
    let file_name = sliced[sliced.len() - 1];

    (folder_path.trim().to_string(), file_name.trim().to_string())
}